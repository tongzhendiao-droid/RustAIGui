use luma_native::{Bindings, Document, Kind, Palette, UiEvent, Value, render_bound};

fn document(min: i32, max: i32, step: i32) -> Document {
    Document::parse(&format!(r#"{{"version":1,"title":"整数滑块","root":{{"id":"slider","type":"slider","binding":"level","min":{min},"max":{max},"step":{step}}}}}"#)).unwrap()
}
fn change(value: Value) -> UiEvent {
    UiEvent::Change {
        node_id: "slider".into(),
        value,
    }
}

#[test]
fn integer_protocol_roundtrip_and_display() {
    let doc = document(-11, 13, 3);
    assert_eq!(
        Document::parse(&serde_json::to_string(&doc).unwrap()).unwrap(),
        doc
    );
    let mut state = Bindings::new([("level".into(), Value::Number(-11))]);
    for value in [-11, -8, 1, 13] {
        state.apply(&doc, &change(Value::Number(value))).unwrap();
        for palette in [Palette::default(), Palette::light()] {
            assert!(render_bound(&doc, &state, palette, |event| event).is_ok());
        }
    }
    let text = Document::parse(r#"{"version":1,"title":"数值","root":{"id":"text","type":"bound_text","binding":"level"}}"#).unwrap();
    assert!(render_bound(&text, &state, Palette::default(), |event| event).is_ok());
    assert!(state.set("level", Value::Text("13".into())).is_err());
}

#[test]
fn malformed_ranges_and_fields_are_rejected() {
    let base = serde_json::to_value(document(0, 100, 5)).unwrap();
    for (field, value) in [
        ("min", serde_json::json!(100)),
        ("min", serde_json::json!(101)),
        ("step", serde_json::json!(0)),
        ("step", serde_json::json!(-5)),
        ("step", serde_json::json!(3)),
        ("step", serde_json::json!(101)),
        ("max", serde_json::json!(1.5)),
        ("max", serde_json::json!(2147483648_i64)),
        ("binding", serde_json::json!(" ")),
        ("unknown", serde_json::json!(true)),
    ] {
        let mut source = base.clone();
        source["root"][field] = value;
        assert!(Document::parse(&source.to_string()).is_err(), "{source}");
    }
}

#[test]
fn invalid_disabled_and_shared_changes_are_atomic() {
    let doc = Document::parse(
        r#"{"version":1,"title":"共享","root":{"id":"root","type":"column","children":[
      {"id":"slider","type":"slider","binding":"level","min":0,"max":100,"step":5},
      {"id":"locked","type":"slider","binding":"level","min":0,"max":80,"step":10,"disabled":true}
    ]}}"#,
    )
    .unwrap();
    let mut state = Bindings::new([("level".into(), Value::Number(20))]);
    let before = state.clone();
    for event in [
        change(Value::Number(-5)),
        change(Value::Number(105)),
        change(Value::Number(23)),
        change(Value::Number(25)),
        change(Value::Number(90)),
        change(Value::Bool(true)),
        UiEvent::Change {
            node_id: "locked".into(),
            value: Value::Number(30),
        },
        UiEvent::Change {
            node_id: "missing".into(),
            value: Value::Number(30),
        },
    ] {
        assert!(state.apply(&doc, &event).is_err());
        assert_eq!(state, before);
    }
    state.apply(&doc, &change(Value::Number(30))).unwrap();
    state.set("level", Value::Number(35)).unwrap();
    assert!(render_bound(&doc, &state, Palette::default(), |event| event).is_err());
}

#[test]
fn extreme_i32_ranges_and_manual_invalid_ranges_do_not_overflow() {
    let mut doc = document(i32::MIN, i32::MAX, 1);
    let mut state = Bindings::new([("level".into(), Value::Number(i32::MIN))]);
    for value in [i32::MIN, 0, i32::MAX] {
        state.apply(&doc, &change(Value::Number(value))).unwrap();
        assert!(render_bound(&doc, &state, Palette::default(), |event| event).is_ok());
    }
    if let Kind::Slider { step, .. } = &mut doc.root.kind {
        *step = 0;
    }
    assert!(doc.validate_bindings(&state).is_err());
    assert!(render_bound(&doc, &state, Palette::default(), |event| event).is_err());
}

#[test]
fn disabled_slider_emits_no_event_and_number_requires_explicit_binding() {
    let mut doc = document(0, 100, 5);
    if let Kind::Slider { disabled, .. } = &mut doc.root.kind {
        *disabled = true;
    }
    let state = Bindings::new([("level".into(), Value::Number(50))]);
    let calls = std::cell::Cell::new(0);
    let _element = render_bound(&doc, &state, Palette::default(), |event| {
        calls.set(calls.get() + 1);
        event
    })
    .unwrap();
    assert_eq!(calls.get(), 0);
    for state in [
        Bindings::default(),
        Bindings::new([("level".into(), Value::Text("50".into()))]),
    ] {
        assert!(doc.validate_bindings(&state).is_err());
    }
}
