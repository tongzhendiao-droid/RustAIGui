//! Persistent editor state and modal event routing. Host-owned, no global cache.
use crate::{Assets, Bindings, Document, Kind, Node, UiEvent, Value};
use iced::widget::text_editor;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum ExperienceEvent {
    Ui(UiEvent),
    Edit {
        node_id: String,
        action: text_editor::Action,
    },
    Undo(String),
    Redo(String),
    CloseModal,
}
#[derive(Default)]
pub struct Runtime {
    pub assets: Assets,
    pub(crate) editors: BTreeMap<String, Editor>,
    modal: Option<String>,
    restore_focus: Option<String>,
}
pub(crate) struct Editor {
    pub content: text_editor::Content,
    binding: String,
    text: String,
    undo: Vec<String>,
    redo: Vec<String>,
}
impl Runtime {
    /// Reconcile after accepted document/state replacement, not from view.
    pub fn sync(&mut self, document: &Document, state: &Bindings) -> Result<(), String> {
        document.validate_bindings(state)?;
        let mut live = std::collections::BTreeSet::new();
        for node in all_nodes(&document.root) {
            if let Kind::TextArea { binding, .. } = &node.kind {
                let Some(Value::Text(text)) = state.get(binding) else {
                    return Err("editor requires Text".into());
                };
                live.insert(node.id.clone());
                let entry = self
                    .editors
                    .entry(node.id.clone())
                    .or_insert_with(|| Editor {
                        content: text_editor::Content::with_text(text),
                        binding: binding.clone(),
                        text: text.clone(),
                        undo: Vec::new(),
                        redo: Vec::new(),
                    });
                if entry.text != *text || entry.binding != *binding {
                    entry.content = text_editor::Content::with_text(text);
                    entry.binding = binding.clone();
                    entry.text = text.clone();
                    entry.undo.clear();
                    entry.redo.clear();
                }
            }
        }
        self.editors.retain(|id, _| live.contains(id));
        Ok(())
    }
    pub fn active_modal<'a>(&self, document: &'a Document, state: &Bindings) -> Option<&'a Node> {
        all_nodes(&document.root).into_iter().find(|node| matches!(&node.kind, Kind::Modal { binding, .. } if state.get(binding) == Some(&Value::Bool(true))) && crate::state::find_visible(&document.root, &node.id, state).is_some())
    }
    /// Return a focus ID when entering/leaving a modal; host executes widget::operation::focus.
    pub fn focus_transition(&mut self, document: &Document, state: &Bindings) -> Option<String> {
        let active = self.active_modal(document, state);
        let next = active.map(|node| node.id.clone());
        if next == self.modal {
            return None;
        }
        self.modal = next;
        if let Some(Node {
            kind:
                Kind::Modal {
                    focus,
                    restore_focus,
                    ..
                },
            ..
        }) = active
        {
            self.restore_focus = Some(restore_focus.clone());
            return Some(focus.clone());
        }
        self.restore_focus.take()
    }
    /// Check that an action is emitted by a visible enabled control in the active scope.
    pub fn allows_action(&self, document: &Document, state: &Bindings, action: &str) -> bool {
        let root = self.active_modal(document, state).unwrap_or(&document.root);
        all_nodes(root).into_iter().any(|node| {
            crate::state::find_visible(root, &node.id, state).is_some()
                && match &node.kind {
                    Kind::Button {
                        action: name,
                        disabled: false,
                        ..
                    } => name == action,
                    Kind::Menu {
                        actions,
                        disabled: false,
                        ..
                    } => actions.iter().any(|name| name == action),
                    _ => false,
                }
        })
    }
    /// Apply editor/control events. Action execution remains explicitly owned by the host.
    pub fn apply(
        &mut self,
        document: &Document,
        state: &mut Bindings,
        event: ExperienceEvent,
    ) -> Result<(), String> {
        self.sync(document, state)?;
        let active = self.active_modal(document, state);
        let root = active.unwrap_or(&document.root);
        match event {
            ExperienceEvent::CloseModal => {
                if let Some(Node {
                    id,
                    kind: Kind::Modal { .. },
                    ..
                }) = active
                {
                    return state.apply(
                        document,
                        &UiEvent::Change {
                            node_id: id.clone(),
                            value: Value::Bool(false),
                        },
                    );
                }
                Ok(())
            }
            ExperienceEvent::Ui(event) => {
                match &event {
                    UiEvent::Change { node_id, .. }
                        if crate::state::find_visible(root, node_id, state).is_none() =>
                    {
                        return Err("event is outside active modal".into());
                    }
                    UiEvent::Action(_) => return Err("actions must be handled by host".into()),
                    _ => {}
                }
                state.apply(document, &event)?;
                self.sync(document, state)
            }
            edit => {
                let id = match &edit {
                    ExperienceEvent::Edit { node_id, .. }
                    | ExperienceEvent::Undo(node_id)
                    | ExperienceEvent::Redo(node_id) => node_id,
                    _ => unreachable!(),
                };
                let node = crate::state::find_visible(root, id, state)
                    .ok_or("hidden or unknown editor")?;
                let Kind::TextArea {
                    binding,
                    disabled: false,
                    ..
                } = &node.kind
                else {
                    return Err("not an enabled editor".into());
                };
                let editor = self.editors.get_mut(id).ok_or("missing editor state")?;
                if let ExperienceEvent::Edit { action, .. } = &edit
                    && !action.is_edit()
                {
                    editor.content.perform(action.clone());
                    return Ok(());
                }
                let old_text = editor.text.clone();
                let old_cursor = editor.content.cursor();
                let (new_text, history) = match edit {
                    ExperienceEvent::Edit { action, .. } => {
                        let is_edit = action.is_edit();
                        editor.content.perform(action);
                        if !is_edit {
                            return Ok(());
                        }
                        (editor.content.text(), 0)
                    }
                    ExperienceEvent::Undo(_) => {
                        let Some(text) = editor.undo.last() else {
                            return Ok(());
                        };
                        (text.clone(), 1)
                    }
                    ExperienceEvent::Redo(_) => {
                        let Some(text) = editor.redo.last() else {
                            return Ok(());
                        };
                        (text.clone(), 2)
                    }
                    _ => unreachable!(),
                };
                state.set(binding, Value::Text(new_text.clone()))?;
                if let Err(error) = document.validate_bindings(state) {
                    state.set(binding, Value::Text(old_text.clone()))?;
                    editor.content = text_editor::Content::with_text(&old_text);
                    editor.content.move_to(old_cursor);
                    return Err(error);
                }
                if new_text != old_text {
                    match history {
                        1 => {
                            editor.undo.pop();
                            editor.redo.push(old_text);
                        }
                        2 => {
                            editor.redo.pop();
                            editor.undo.push(old_text);
                        }
                        _ => {
                            editor.undo.push(old_text);
                            editor.redo.clear();
                        }
                    }
                    // Bounded history: at most 64 edits and 4 MiB of text snapshots.
                    for history in [&mut editor.undo, &mut editor.redo] {
                        while history.len() > 64
                            || history.iter().map(String::len).sum::<usize>() > 4 * 1024 * 1024
                        {
                            history.remove(0);
                        }
                    }
                    if history != 0 {
                        editor.content = text_editor::Content::with_text(&new_text);
                    }
                    editor.text = new_text;
                }
                self.sync(document, state)?;
                Ok(())
            }
        }
    }
}
pub(crate) fn all_nodes(root: &Node) -> Vec<&Node> {
    fn visit<'a>(node: &'a Node, nodes: &mut Vec<&'a Node>) {
        nodes.push(node);
        match &node.kind {
            Kind::Column { children }
            | Kind::Row { children }
            | Kind::Panel { children }
            | Kind::Tabs { children, .. }
            | Kind::Disclosure { children, .. }
            | Kind::Tooltip { children, .. }
            | Kind::Modal { children, .. } => {
                for child in children {
                    visit(child, nodes);
                }
            }
            _ => {}
        }
    }
    let mut nodes = Vec::new();
    visit(root, &mut nodes);
    nodes
}
