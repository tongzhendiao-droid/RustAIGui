//! On-demand structural inspection for development tools. No values are exported.
use crate::{Bindings, Document, Kind, Node, Value};
use serde::Serialize;

/// A declaration-tree entry, not a measured native widget or accessibility node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NodeInfo {
    pub id: String,
    pub kind: &'static str,
    /// JSON Pointer into the canonical document, not a source line number.
    pub pointer: String,
    pub parent_id: Option<String>,
    pub visible: bool,
    /// Local disabled flag; this does not imply recursive disabling.
    pub disabled: bool,
    pub binding: Option<String>,
    pub action: Option<String>,
}

impl Document {
    /// Export preorder metadata after validating bindings. Hidden nodes are included.
    ///
    /// Values, labels, placeholders and user input are deliberately excluded.
    /// This allocates O(nodes) metadata on demand, never during rendering.
    /// ```
    /// use luma_native::{Bindings, Document};
    /// let doc = Document::parse(r#"{"version":1,"title":"App",
    /// "root":{"id":"title","type":"text","value":"Private text"}}"#)?;
    /// let nodes = doc.inspect_nodes(&Bindings::default())?;
    /// assert_eq!(nodes[0].pointer, "/root");
    /// assert_eq!(nodes[0].kind, "text");
    /// # Ok::<(), String>(())
    /// ```
    pub fn inspect_nodes(&self, bindings: &Bindings) -> Result<Vec<NodeInfo>, String> {
        self.validate_bindings(bindings)?;
        let mut nodes = Vec::new();
        visit(&self.root, None, "/root".into(), true, bindings, &mut nodes);
        Ok(nodes)
    }
}

fn visit(
    node: &Node,
    parent: Option<&str>,
    pointer: String,
    visible: bool,
    state: &Bindings,
    output: &mut Vec<NodeInfo>,
) {
    let (kind, binding, action, disabled, children): (_, _, _, _, &[Node]) = match &node.kind {
        Kind::Image { .. } => ("image", None, None, false, &[]),
        Kind::Svg { .. } => ("svg", None, None, false, &[]),
        Kind::TextArea {
            binding, disabled, ..
        } => ("text_area", Some(binding), None, *disabled, &[]),
        Kind::RadioGroup {
            binding, disabled, ..
        } => ("radio_group", Some(binding), None, *disabled, &[]),
        Kind::Menu { disabled, .. } => ("menu", None, None, *disabled, &[]),
        Kind::Toast { binding, .. } => ("toast", Some(binding), None, false, &[]),
        Kind::Modal {
            binding, children, ..
        } => ("modal", Some(binding), None, false, children),
        Kind::Column { children } => ("column", None, None, false, children),
        Kind::Row { children } => ("row", None, None, false, children),
        Kind::Panel { children } => ("panel", None, None, false, children),
        Kind::Tooltip { children, .. } => ("tooltip", None, None, false, children),
        Kind::Tabs {
            binding,
            disabled,
            children,
            ..
        } => ("tabs", Some(binding), None, *disabled, children),
        Kind::Disclosure {
            binding,
            disabled,
            children,
            ..
        } => ("disclosure", Some(binding), None, *disabled, children),
        Kind::Input {
            binding, disabled, ..
        } => ("input", Some(binding), None, *disabled, &[]),
        Kind::Checkbox {
            binding, disabled, ..
        } => ("checkbox", Some(binding), None, *disabled, &[]),
        Kind::Select {
            binding, disabled, ..
        } => ("select", Some(binding), None, *disabled, &[]),
        Kind::Toggle {
            binding, disabled, ..
        } => ("toggle", Some(binding), None, *disabled, &[]),
        Kind::Slider {
            binding, disabled, ..
        } => ("slider", Some(binding), None, *disabled, &[]),
        Kind::BoundText { binding } => ("bound_text", Some(binding), None, false, &[]),
        Kind::FieldError { binding } => ("field_error", Some(binding), None, false, &[]),
        Kind::Button {
            action, disabled, ..
        } => ("button", None, Some(action), *disabled, &[]),
        Kind::Text { .. } => ("text", None, None, false, &[]),
        Kind::Notice { .. } => ("notice", None, None, false, &[]),
        Kind::Badge { .. } => ("badge", None, None, false, &[]),
        Kind::Divider => ("divider", None, None, false, &[]),
    };
    let visible = visible
        && match &node.kind {
            Kind::Toast { binding, .. } | Kind::Modal { binding, .. } => {
                state.get(binding) == Some(&Value::Bool(true))
            }
            _ => true,
        };
    output.push(NodeInfo {
        id: node.id.clone(),
        kind,
        pointer: pointer.clone(),
        parent_id: parent.map(str::to_owned),
        visible,
        disabled,
        binding: binding.cloned(),
        action: action.cloned(),
    });
    for (index, child) in children.iter().enumerate() {
        let child_visible = visible
            && match &node.kind {
                Kind::Tabs { binding, .. } => {
                    state.get(binding) == Some(&Value::Text(child.id.clone()))
                }
                Kind::Modal { binding, .. } | Kind::Disclosure { binding, .. } => {
                    state.get(binding) == Some(&Value::Bool(true))
                }
                _ => true,
            };
        visit(
            child,
            Some(&node.id),
            format!("{pointer}/children/{index}"),
            child_visible,
            state,
            output,
        );
    }
}
