use luma_native::{Bindings, Document, UiEvent, Value};

fn change(id: &str, value: Value) -> UiEvent {
    UiEvent::Change {
        node_id: id.into(),
        value,
    }
}

fn text_pointer(state: &Bindings, key: &str) -> *const u8 {
    match state.get(key).unwrap() {
        Value::Text(text) => text.as_ptr(),
        _ => panic!("expected text"),
    }
}

#[test]
fn successful_updates_do_not_copy_unrelated_large_strings() {
    let document = Document::parse(r#"{"version":1,"title":"State","root":{"id":"toggle","type":"toggle","label":"Enabled","binding":"enabled"}}"#).unwrap();
    let mut state = Bindings::new([
        ("enabled".into(), Value::Bool(false)),
        ("payload".into(), Value::Text("x".repeat(4 * 1024 * 1024))),
    ]);
    let pointer = text_pointer(&state, "payload");
    for enabled in [true, false, true] {
        state
            .apply(&document, &change("toggle", Value::Bool(enabled)))
            .unwrap();
        assert_eq!(text_pointer(&state, "payload"), pointer);
        assert_eq!(state.get("enabled"), Some(&Value::Bool(enabled)));
    }
}

#[test]
fn rejected_shared_values_restore_original_allocation_and_all_state() {
    let document = Document::parse(
        r#"{"version":1,"title":"Shared","root":{"id":"root","type":"column","children":[
        {"id":"input","type":"input","binding":"selected"},
        {"id":"select","type":"select","binding":"selected","options":["original","other"]}
    ]}}"#,
    )
    .unwrap();
    let mut state = Bindings::new([
        ("selected".into(), Value::Text("original".into())),
        ("payload".into(), Value::Text("x".repeat(1024 * 1024))),
    ]);
    let before = state.clone();
    let selected = text_pointer(&state, "selected");
    let payload = text_pointer(&state, "payload");
    for value in [Value::Text("invalid".into()), Value::Bool(true)] {
        assert!(state.apply(&document, &change("input", value)).is_err());
        assert_eq!(state, before);
        assert_eq!(text_pointer(&state, "selected"), selected);
        assert_eq!(text_pointer(&state, "payload"), payload);
    }
    state
        .set("selected", Value::Text("already invalid".into()))
        .unwrap();
    let invalid = state.clone();
    assert!(
        state
            .apply(&document, &change("input", Value::Text("other".into())))
            .is_err()
    );
    assert_eq!(state, invalid);
}

#[test]
fn tabs_and_hidden_constraints_keep_their_existing_semantics() {
    let document = Document::parse(r#"{"version":1,"title":"Tabs","root":{"id":"tabs","type":"tabs","binding":"tab","labels":["One","Two"],"children":[
        {"id":"one","type":"input","binding":"value"},
        {"id":"two","type":"select","binding":"value","options":["A","B"],"disabled":true}
    ]}}"#).unwrap();
    let mut state = Bindings::new([
        ("tab".into(), Value::Text("one".into())),
        ("value".into(), Value::Text("A".into())),
    ]);
    let before = state.clone();
    assert!(
        state
            .apply(&document, &change("one", Value::Text("C".into())))
            .is_err()
    );
    assert_eq!(state, before);
    assert!(
        state
            .apply(&document, &change("tabs", Value::Text("missing".into())))
            .is_err()
    );
    assert_eq!(state, before);
    state
        .apply(&document, &change("tabs", Value::Text("two".into())))
        .unwrap();
    let selected = state.clone();
    assert!(
        state
            .apply(&document, &change("one", Value::Text("B".into())))
            .is_err()
    );
    assert!(
        state
            .apply(&document, &change("two", Value::Text("B".into())))
            .is_err()
    );
    assert_eq!(state, selected);
    state
        .apply(&document, &change("tabs", Value::Text("one".into())))
        .unwrap();
    state
        .apply(&document, &change("one", Value::Text("B".into())))
        .unwrap();
    assert_eq!(state.get("value"), Some(&Value::Text("B".into())));
}
