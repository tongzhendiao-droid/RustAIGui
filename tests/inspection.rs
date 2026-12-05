use luma_native::{Bindings, Document, Value};

const UI: &str = r#"{"version":1,"title":"secret title","root":{"id":"tabs","type":"tabs","binding":"tab","labels":["A","B"],"children":[
{"id":"a","type":"disclosure","label":"secret label","binding":"open","disabled":true,"children":[{"id":"field","type":"input","binding":"name","placeholder":"secret placeholder"}]},
{"id":"b","type":"button","label":"secret button","action":"save","disabled":true}
]}}"#;
fn state() -> Bindings {
    Bindings::new([
        ("tab".into(), Value::Text("a".into())),
        ("open".into(), Value::Bool(false)),
        ("name".into(), Value::Text("secret input".into())),
    ])
}

#[test]
fn pointers_and_visibility_follow_nested_branches() {
    let doc = Document::parse(UI).unwrap();
    let mut state = state();
    let nodes = doc.inspect_nodes(&state).unwrap();
    assert_eq!(
        nodes.iter().map(|n| n.visible).collect::<Vec<_>>(),
        [true, true, false, false]
    );
    assert_eq!(nodes[2].pointer, "/root/children/0/children/0");
    assert_eq!(nodes[2].parent_id.as_deref(), Some("a"));
    assert!(nodes[1].disabled);
    state.set("open", Value::Bool(true)).unwrap();
    assert!(doc.inspect_nodes(&state).unwrap()[2].visible);
    assert!(!doc.inspect_nodes(&state).unwrap()[2].disabled);
    state.set("tab", Value::Text("b".into())).unwrap();
    assert_eq!(
        doc.inspect_nodes(&state)
            .unwrap()
            .iter()
            .map(|n| n.visible)
            .collect::<Vec<_>>(),
        [true, false, false, true]
    );
}

#[test]
fn inspection_omits_content_and_does_not_modify_state() {
    let doc = Document::parse(UI).unwrap();
    let state = state();
    let before = state.clone();
    let nodes = doc.inspect_nodes(&state).unwrap();
    let json = serde_json::to_string(&nodes).unwrap();
    assert!(!json.contains("secret"));
    assert_eq!(nodes[3].action.as_deref(), Some("save"));
    assert_eq!(nodes[2].binding.as_deref(), Some("name"));
    assert_eq!(state, before);
}

#[test]
fn invalid_bindings_are_reported_instead_of_guessed_visibility() {
    let doc = Document::parse(UI).unwrap();
    assert!(doc.inspect_nodes(&Bindings::default()).is_err());
    let mut state = state();
    state.set("tab", Value::Text("missing".into())).unwrap();
    assert!(doc.inspect_nodes(&state).is_err());
}
