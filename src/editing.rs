use crate::{Bindings, Document, Kind, Node};

impl Document {
    /// Find a node by its exact, case-sensitive ID, including hidden branches.
    /// This is a linear tree lookup, not a runtime layout or visibility query.
    pub fn find_node(&self, id: &str) -> Option<&Node> {
        find(&self.root, id)
    }

    /// Atomically replace a subtree while preserving the target node's ID.
    ///
    /// The entire candidate is structurally validated, then checked against the
    /// host's explicit allowed actions and current bindings. Hidden branches are
    /// checked too. No state is cloned or changed, no action is executed, and no
    /// missing binding or capability is created implicitly. Required-field rules
    /// do not block edits: they remain user-facing validation, not schema errors.
    ///
    /// This developer editing operation clones and serializes the document to
    /// reuse the strict parser. It is not intended for per-frame/input updates.
    /// Direct mutations through public fields should not replace this validation.
    ///
    /// ```
    /// use luma_native::{Bindings, Document, Kind};
    /// let mut document = Document::parse(r#"{
    ///   "version":1,"title":"Editor",
    ///   "root":{"id":"heading","type":"text","value":"Before"}
    /// }"#)?;
    /// let mut replacement = document.find_node("heading").unwrap().clone();
    /// replacement.kind = Kind::Text { value: "After".into() };
    /// let state = Bindings::default();
    /// document.replace_node("heading", replacement, std::iter::empty(), &state)?;
    /// assert!(matches!(&document.root.kind, Kind::Text { value } if value == "After"));
    /// # Ok::<(), String>(())
    /// ```
    pub fn replace_node<'a>(
        &mut self,
        id: &str,
        replacement: Node,
        actions: impl IntoIterator<Item = &'a str>,
        bindings: &Bindings,
    ) -> Result<(), String> {
        if replacement.id != id {
            return Err(format!(
                "replacement ID {:?} must match target {id:?}",
                replacement.id
            ));
        }
        if self.find_node(id).is_none() {
            return Err(format!("unknown node {id:?}"));
        }
        let mut candidate = self.clone();
        *find_mut(&mut candidate.root, id).expect("target exists in cloned document") = replacement;
        let source = serde_json::to_string(&candidate).map_err(|error| error.to_string())?;
        let candidate = Self::parse(&source)?;
        candidate.validate_actions(actions)?;
        candidate.validate_bindings(bindings)?;
        *self = candidate;
        Ok(())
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

fn find<'a>(node: &'a Node, id: &str) -> Option<&'a Node> {
    if node.id == id {
        Some(node)
    } else {
        children(node).iter().find_map(|child| find(child, id))
    }
}

fn find_mut<'a>(node: &'a mut Node, id: &str) -> Option<&'a mut Node> {
    if node.id == id {
        return Some(node);
    }
    match &mut node.kind {
        Kind::Column { children }
        | Kind::Row { children }
        | Kind::Panel { children }
        | Kind::Tabs { children, .. }
        | Kind::Disclosure { children, .. }
        | Kind::Modal { children, .. }
        | Kind::Tooltip { children, .. } => {
            children.iter_mut().find_map(|child| find_mut(child, id))
        }
        _ => None,
    }
}
