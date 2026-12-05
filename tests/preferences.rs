use luma_native::{
    Align, Bindings, Document, Palette, UiEvent, Value, Width, render, render_bound,
};
const UI: &str = include_str!("../ui/preferences.json");
fn state() -> Bindings {
    Bindings::new([
        ("region".into(), Value::Text(String::new())),
        ("sync".into(), Value::Bool(true)),
        ("plan".into(), Value::Text("Team".into())),
        ("status".into(), Value::Text(String::new())),
    ])
}
fn change(id: &str, value: Value) -> UiEvent {
    UiEvent::Change {
        node_id: id.into(),
        value,
    }
}

#[test]
fn new_protocol_roundtrips_and_renders() {
    let doc = Document::parse(UI).unwrap();
    assert_eq!(
        doc,
        Document::parse(&serde_json::to_string(&doc).unwrap()).unwrap()
    );
    assert!(doc.inspect().contains("select"));
    assert!(doc.inspect().contains("toggle"));
    assert_eq!(
        serde_json::to_string(&Width::Fixed(240)).unwrap(),
        r#"{"fixed":240}"#
    );
    assert_eq!(serde_json::to_string(&Align::Center).unwrap(), "\"center\"");
    for palette in [Palette::default(), Palette::light()] {
        assert!(render_bound(&doc, &state(), palette, |e| e).is_ok());
        let _ = render(&doc.root, palette, |action| action);
    }
}

#[test]
fn invalid_protocol_is_rejected() {
    for source in [
        UI.replace("[\"Asia Pacific\",\"Europe\",\"Americas\"]", "[]"),
        UI.replace("\"Europe\"", "\"Asia Pacific\""),
        UI.replace("\"Europe\"", "\" \""),
        UI.replace("\"binding\":\"sync\"", "\"binding\":\" \""),
        UI.replace("Choose your region.", " "),
        UI.replace("\"fixed\":64", "\"fixed\":-1"),
        UI.replace("\"fixed\":64", "\"fixed\":1.5"),
        UI.replace("\"fixed\":64", "\"fixed\":65536"),
        UI.replace("\"align\":\"center\"", "\"align\":\"middle\""),
        UI.replace("\"options\":", "\"typo\":true,\"options\":"),
    ] {
        assert!(Document::parse(&source).is_err(), "{source}");
    }
}

#[test]
fn selected_values_and_disabled_events_are_strict_and_atomic() {
    let doc = Document::parse(UI).unwrap();
    let mut state = state();
    let before = state.clone();
    for event in [
        change("region.select", Value::Text("unknown".into())),
        change("region.select", Value::Bool(false)),
        change("sync.toggle", Value::Text("false".into())),
        change("locked.select", Value::Text("Team".into())),
    ] {
        assert!(state.apply(&doc, &event).is_err());
        assert_eq!(state, before);
    }
    state
        .apply(&doc, &change("region.select", Value::Text("Europe".into())))
        .unwrap();
    assert!(doc.field_errors(&state).unwrap().is_empty());
    state
        .apply(&doc, &change("region.select", Value::Text(String::new())))
        .unwrap();
    assert!(doc.field_errors(&state).unwrap().contains_key("region"));
    let disabled = Document::parse(&UI.replace(
        "\"type\":\"toggle\"",
        "\"type\":\"toggle\",\"disabled\":true",
    ))
    .unwrap();
    assert!(
        state
            .apply(&disabled, &change("sync.toggle", Value::Bool(false)))
            .is_err()
    );
}

#[test]
fn shared_bindings_cannot_bypass_option_validation() {
    let doc = Document::parse(
        r#"{"version":1,"title":"Shared","root":{"id":"root","type":"column","children":[
        {"id":"select","type":"select","binding":"value","options":["A","B"]},
        {"id":"input","type":"input","binding":"value"}
    ]}}"#,
    )
    .unwrap();
    let mut state = Bindings::new([("value".into(), Value::Text("A".into()))]);
    let before = state.clone();
    assert!(
        state
            .apply(&doc, &change("input", Value::Text("C".into())))
            .is_err()
    );
    assert_eq!(state, before);
    state.set("value", Value::Text("C".into())).unwrap();
    assert!(
        doc.validate_bindings(&state)
            .unwrap_err()
            .contains("select")
    );
    assert!(render_bound(&doc, &state, Palette::default(), |e| e).is_err());
}

#[test]
fn toggle_required_and_disabled_selection_still_validate_types() {
    let doc = Document::parse(&UI.replace(
        "\"label\":\"Enable background sync\"",
        "\"label\":\"Enable background sync\",\"required\":\"Enable sync\"",
    ))
    .unwrap();
    let mut state = state();
    state
        .apply(&doc, &change("sync.toggle", Value::Bool(false)))
        .unwrap();
    assert_eq!(
        doc.field_errors(&state).unwrap().get("sync").unwrap(),
        "Enable sync"
    );
    state.set("plan", Value::Text("Other".into())).unwrap();
    assert!(
        doc.validate_bindings(&state)
            .unwrap_err()
            .contains("locked.select")
    );
}
