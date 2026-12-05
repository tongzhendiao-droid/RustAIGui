use luma_native::{Bindings, Document, Palette, UiEvent, Value, render_bound};

const FORM: &str = include_str!("../ui/form.json");
fn state() -> Bindings {
    Bindings::new([
        ("name".into(), Value::Text(String::new())),
        ("consent".into(), Value::Bool(false)),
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
fn state_updates_and_dynamic_render_share_bindings() {
    let document = Document::parse(FORM).unwrap();
    let mut state = state();
    assert_eq!(document.field_errors(&state).unwrap().len(), 2);
    state
        .apply(
            &document,
            &change("name.input", Value::Text("中文项目".into())),
        )
        .unwrap();
    state
        .apply(&document, &change("consent.input", Value::Bool(true)))
        .unwrap();
    assert!(document.field_errors(&state).unwrap().is_empty());
    assert_eq!(state.get("name"), Some(&Value::Text("中文项目".into())));
    for palette in [Palette::default(), Palette::light()] {
        assert!(render_bound(&document, &state, palette, |event| event).is_ok());
    }
    assert_eq!(
        Document::parse(&serde_json::to_string(&document).unwrap()).unwrap(),
        document
    );
}

#[test]
fn invalid_changes_are_atomic() {
    let document = Document::parse(FORM).unwrap();
    let mut state = state();
    let before = state.clone();
    for event in [
        change("name.input", Value::Bool(true)),
        change("missing", Value::Text("x".into())),
        change("name.preview", Value::Text("x".into())),
        UiEvent::Action("save".into()),
    ] {
        assert!(state.apply(&document, &event).is_err());
        assert_eq!(state, before);
    }
    assert!(state.set("missing", Value::Bool(false)).is_err());
}

#[test]
fn disabled_fields_reject_events_but_still_require_correct_types() {
    let document = Document::parse(
        &FORM.replace("\"type\":\"input\"", "\"type\":\"input\",\"disabled\":true"),
    )
    .unwrap();
    let mut state = state();
    assert!(
        state
            .apply(&document, &change("name.input", Value::Text("x".into())))
            .is_err()
    );
    assert!(!document.field_errors(&state).unwrap().contains_key("name"));
    let invalid = Bindings::new([("name".into(), Value::Bool(false))]);
    let error = document.validate_bindings(&invalid).unwrap_err();
    assert!(error.contains("name.input") && error.contains("type mismatch"));
    assert!(render_bound(&document, &invalid, Palette::default(), |e| e).is_err());
}

#[test]
fn missing_and_conflicting_references_are_reported() {
    let document = Document::parse(FORM).unwrap();
    let error = document
        .validate_bindings(&Bindings::default())
        .unwrap_err();
    assert!(error.contains("name.input") && error.contains("missing binding"));
    let conflict =
        Document::parse(&FORM.replace("\"binding\":\"consent\"", "\"binding\":\"name\"")).unwrap();
    assert!(
        conflict
            .validate_bindings(&state())
            .unwrap_err()
            .contains("consent.input")
    );
}

#[test]
fn rejects_invalid_form_schema_and_empty_rules() {
    for source in [
        FORM.replace("\"binding\":\"name\"", "\"binding\":\" \""),
        FORM.replace("A project name is required.", " "),
        FORM.replace("\"placeholder\":", "\"typo\":true,\"placeholder\":"),
        FORM.replace(
            "\"label\":\"I confirm",
            "\"disabled\":\"true\",\"label\":\"I confirm",
        ),
    ] {
        assert!(Document::parse(&source).is_err());
    }
}

#[test]
fn whitespace_input_is_invalid_and_replacement_preserves_host_state() {
    let document = Document::parse(FORM).unwrap();
    let mut state = state();
    state.set("name", Value::Text("  \n".into())).unwrap();
    assert!(document.field_errors(&state).unwrap().contains_key("name"));
    let replacement =
        Document::parse(&FORM.replace("Project settings", "Updated settings")).unwrap();
    replacement.validate_bindings(&state).unwrap();
    assert_eq!(state.get("name"), Some(&Value::Text("  \n".into())));
}
