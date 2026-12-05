use crate::Document;
use std::collections::BTreeMap;

type Handler<State> = Box<dyn Fn(&mut State)>;

/// Host-owned action registry. Documents cannot create executable capabilities.
pub struct Actions<State> {
    handlers: BTreeMap<String, Handler<State>>,
}

impl<State> Default for Actions<State> {
    fn default() -> Self {
        Self {
            handlers: BTreeMap::new(),
        }
    }
}

impl<State> Actions<State> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a synchronous action; duplicate names are rejected, not replaced.
    pub fn register(
        &mut self,
        name: impl Into<String>,
        handler: impl Fn(&mut State) + 'static,
    ) -> Result<(), String> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err("action name must not be empty".into());
        }
        if self.handlers.contains_key(&name) {
            return Err(format!("action {name:?} already registered"));
        }
        self.handlers.insert(name, Box::new(handler));
        Ok(())
    }

    /// Validate all action references before rendering or accepting a reload.
    pub fn validate(&self, document: &Document) -> Result<(), String> {
        document.validate_actions(self.handlers.keys().map(String::as_str))
    }

    pub fn dispatch(&self, name: &str, state: &mut State) -> Result<(), String> {
        let handler = self
            .handlers
            .get(name)
            .ok_or_else(|| format!("unregistered action {name:?}"))?;
        handler(state);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatches_host_actions_and_rejects_unknown_names() {
        let mut actions = Actions::<usize>::new();
        actions
            .register("project.save", |state| *state += 1)
            .unwrap();
        let mut state = 0;
        actions.dispatch("project.save", &mut state).unwrap();
        assert_eq!(state, 1);
        assert!(actions.dispatch("shell", &mut state).is_err());
        assert_eq!(state, 1);
    }

    #[test]
    fn duplicate_registration_preserves_original_handler() {
        let mut actions = Actions::<usize>::new();
        actions.register("save", |state| *state = 1).unwrap();
        assert!(actions.register("save", |state| *state = 9).is_err());
        assert!(actions.register("  ", |_| {}).is_err());
        let mut state = 0;
        actions.dispatch("save", &mut state).unwrap();
        assert_eq!(state, 1);
    }
}
