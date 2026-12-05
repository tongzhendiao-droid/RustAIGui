use crate::{Document, Kind, Node};
use std::collections::BTreeMap;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_preserves_type_and_value_on_failure() {
        let mut state = Bindings::new([("enabled".into(), Value::Bool(false))]);
        assert!(state.set("enabled", Value::Text("true".into())).is_err());
        assert_eq!(state.get("enabled"), Some(&Value::Bool(false)));
        state.set("enabled", Value::Bool(true)).unwrap();
        assert_eq!(state.get("enabled"), Some(&Value::Bool(true)));
        assert!(state.set("unknown", Value::Bool(false)).is_err());
    }
}

/// Typed host-owned values. No implicit string/bool coercion is performed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Bool(bool),
    Number(i32),
}

/// Events describe intent; the host decides when to apply them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiEvent {
    Action(String),
    Change { node_id: String, value: Value },
}

/// State is independent of the document and survives document replacement.
/// ```
/// use luma_native::{Bindings, Value};
/// let mut state = Bindings::new([("name".into(), Value::Text(String::new()))]);
/// state.set("name", Value::Text("Ada".into()))?;
/// assert!(state.set("name", Value::Bool(true)).is_err());
/// # Ok::<(), String>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bindings {
    values: BTreeMap<String, Value>,
}

impl Bindings {
    pub fn new(values: impl IntoIterator<Item = (String, Value)>) -> Self {
        Self {
            values: values.into_iter().collect(),
        }
    }
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.values.get(key)
    }
    /// Update an existing key without changing its type.
    pub fn set(&mut self, key: &str, value: Value) -> Result<(), String> {
        let previous = self
            .values
            .get_mut(key)
            .ok_or_else(|| format!("missing binding {key:?}"))?;
        if std::mem::discriminant(previous) != std::mem::discriminant(&value) {
            return Err(format!("type mismatch for binding {key:?}"));
        }
        *previous = value;
        Ok(())
    }
    /// Validate the whole document before mutating. Reject stale, disabled or non-input nodes.
    /// Only the changed value is cloned; failed validation restores its original allocation.
    /// Validation still traverses the complete document before and after each change.
    pub fn apply(&mut self, document: &Document, event: &UiEvent) -> Result<(), String> {
        document.validate_bindings(self)?;
        let UiEvent::Change { node_id, value } = event else {
            return Err("action events must be handled by the host".into());
        };
        let node = find_visible(&document.root, node_id, self)
            .ok_or_else(|| format!("unknown node {node_id:?}"))?;
        match &node.kind {
            Kind::RadioGroup {
                binding,
                disabled: false,
                ..
            }
            | Kind::Toast { binding, .. }
            | Kind::Modal { binding, .. }
            | Kind::Tabs {
                binding,
                disabled: false,
                ..
            }
            | Kind::Disclosure {
                binding,
                disabled: false,
                ..
            }
            | Kind::Input {
                binding,
                disabled: false,
                ..
            }
            | Kind::Checkbox {
                binding,
                disabled: false,
                ..
            }
            | Kind::Toggle {
                binding,
                disabled: false,
                ..
            }
            | Kind::Select {
                binding,
                disabled: false,
                ..
            }
            | Kind::Slider {
                binding,
                disabled: false,
                ..
            } => {
                let slot = self.values.get_mut(binding).expect("validated binding");
                if std::mem::discriminant(slot) != std::mem::discriminant(value) {
                    return Err(format!("type mismatch for binding {binding:?}"));
                }
                let previous = std::mem::replace(slot, value.clone());
                if let Err(error) = document.validate_bindings(self) {
                    *self
                        .values
                        .get_mut(binding)
                        .expect("binding remains present") = previous;
                    return Err(error);
                }
                Ok(())
            }
            _ => Err(format!("node {node_id:?} is not an enabled input")),
        }
    }
}

fn children(node: &Node) -> &[Node] {
    match &node.kind {
        Kind::Column { children }
        | Kind::Row { children }
        | Kind::Panel { children }
        | Kind::Tabs { children, .. }
        | Kind::Disclosure { children, .. }
        | Kind::Modal { children, .. }
        | Kind::Tooltip { children, .. } => children,
        _ => &[],
    }
}
fn visible_children<'a>(node: &'a Node, state: &Bindings) -> &'a [Node] {
    match &node.kind {
        Kind::Modal { binding, .. } | Kind::Disclosure { binding, .. }
            if state.get(binding) != Some(&Value::Bool(true)) =>
        {
            &[]
        }
        Kind::Tabs {
            binding, children, ..
        } => {
            if let Some(Value::Text(selected)) = state.get(binding) {
                children
                    .iter()
                    .find(|child| child.id == *selected)
                    .map(std::slice::from_ref)
                    .unwrap_or(&[])
            } else {
                &[]
            }
        }
        _ => children(node),
    }
}

pub(crate) fn find_visible<'a>(node: &'a Node, id: &str, state: &Bindings) -> Option<&'a Node> {
    if node.id == id {
        Some(node)
    } else {
        visible_children(node, state)
            .iter()
            .find_map(|child| find_visible(child, id, state))
    }
}

impl Document {
    /// Check every reference, including disabled fields. Errors identify node and binding.
    pub fn validate_bindings(&self, state: &Bindings) -> Result<(), String> {
        fn visit(node: &Node, state: &Bindings) -> Result<(), String> {
            let reference = match &node.kind {
                Kind::TextArea { binding, .. }
                | Kind::RadioGroup { binding, .. }
                | Kind::Input { binding, .. }
                | Kind::Select { binding, .. }
                | Kind::Tabs { binding, .. } => Some((binding, 0)),
                Kind::Toast { binding, .. }
                | Kind::Modal { binding, .. }
                | Kind::Checkbox { binding, .. }
                | Kind::Toggle { binding, .. }
                | Kind::Disclosure { binding, .. } => Some((binding, 1)),
                Kind::Slider { binding, .. } => Some((binding, 2)),
                Kind::BoundText { binding } => Some((binding, 3)),
                Kind::FieldError { binding } => Some((binding, 4)),
                _ => None,
            };
            if let Some((binding, expected)) = reference {
                let value = state
                    .get(binding)
                    .ok_or_else(|| format!("missing binding {binding:?} on node {:?}", node.id))?;
                let valid = match expected {
                    0 => matches!(value, Value::Text(_)),
                    1 => matches!(value, Value::Bool(_)),
                    2 => matches!(value, Value::Number(_)),
                    3 => matches!(value, Value::Text(_) | Value::Number(_)),
                    _ => true,
                };
                if !valid {
                    return Err(format!(
                        "type mismatch for binding {binding:?} on node {:?}",
                        node.id
                    ));
                }
            }
            if let Kind::Tabs {
                binding, children, ..
            } = &node.kind
                && let Some(Value::Text(selected)) = state.get(binding)
                && !children.iter().any(|child| child.id == *selected)
            {
                return Err(format!(
                    "invalid tab selection for binding {binding:?} on node {:?}",
                    node.id
                ));
            }
            if let Kind::Slider {
                binding,
                min,
                max,
                step,
                ..
            } = &node.kind
            {
                crate::schema::validate_slider_range(*min, *max, *step)
                    .map_err(|error| format!("{error} on node {:?}", node.id))?;
                if let Some(Value::Number(value)) = state.get(binding)
                    && (*value < *min
                        || *value > *max
                        || (i64::from(*value) - i64::from(*min)) % i64::from(*step) != 0)
                {
                    return Err(format!(
                        "invalid slider value for binding {binding:?} on node {:?}",
                        node.id
                    ));
                }
            }
            if let Kind::Select {
                binding, options, ..
            }
            | Kind::RadioGroup {
                binding, options, ..
            } = &node.kind
                && let Some(Value::Text(value)) = state.get(binding)
                && !value.is_empty()
                && !options.contains(value)
            {
                return Err(format!(
                    "invalid selection for binding {binding:?} on node {:?}",
                    node.id
                ));
            }
            for child in children(node) {
                visit(child, state)?;
            }
            Ok(())
        }
        visit(&self.root, state)?;
        let mut active = 0;
        for node in crate::runtime::all_nodes(&self.root) {
            if let Kind::Modal {
                binding,
                focus,
                restore_focus,
                ..
            } = &node.kind
                && state.get(binding) == Some(&Value::Bool(true))
                && find_visible(&self.root, &node.id, state).is_some()
            {
                active += 1;
                if find_visible(node, focus, state).is_none()
                    || find_visible(&self.root, restore_focus, state).is_none()
                {
                    return Err(format!("modal {} focus targets must be visible", node.id));
                }
            }
        }
        if active > 1 {
            return Err("only one visible modal may be open".into());
        }
        Ok(())
    }

    /// Required rules are declarative and non-mutating. Disabled and hidden fields skip rules.
    /// All branches still require valid binding types and registered actions; hidden values persist.
    /// The first failing rule for each binding wins, in document order.
    pub fn field_errors(&self, state: &Bindings) -> Result<BTreeMap<String, String>, String> {
        self.validate_bindings(state)?;
        fn visit(node: &Node, state: &Bindings, errors: &mut BTreeMap<String, String>) {
            let rule = match &node.kind {
                Kind::Input {
                    binding,
                    required: Some(message),
                    disabled: false,
                    ..
                }
                | Kind::Checkbox {
                    binding,
                    required: Some(message),
                    disabled: false,
                    ..
                }
                | Kind::Select {
                    binding,
                    required: Some(message),
                    disabled: false,
                    ..
                }
                | Kind::Toggle {
                    binding,
                    required: Some(message),
                    disabled: false,
                    ..
                } => Some((binding, message)),
                _ => None,
            };
            if let Some((binding, message)) = rule {
                let invalid = match state.get(binding) {
                    Some(Value::Text(value)) => value.trim().is_empty(),
                    Some(Value::Bool(value)) => !value,
                    Some(Value::Number(_)) | None => false, // references were checked above
                };
                if invalid {
                    errors
                        .entry(binding.clone())
                        .or_insert_with(|| message.clone());
                }
            }
            for child in visible_children(node, state) {
                visit(child, state, errors);
            }
        }
        let mut errors = BTreeMap::new();
        visit(&self.root, state, &mut errors);
        Ok(errors)
    }
}
