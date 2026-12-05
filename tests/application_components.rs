use luma_native::{Bindings, Document, Palette, UiEvent, Value, render_bound};

const UI: &str = r#"{"version":1,"title":"应用组件","root":{"id":"tabs","type":"tabs","binding":"tab","labels":["概览","设置"],"children":[
{"id":"overview","type":"tooltip","tip":"帮助说明","children":[{"id":"notice","type":"notice","title":"欢迎","value":"这是通知内容"}]},
{"id":"settings","type":"disclosure","label":"高级设置","binding":"open","children":[{"id":"name","type":"input","binding":"name","required":"请输入名称"},{"id":"save","type":"button","label":"保存","action":"save"}]}
]}}"#;
fn state() -> Bindings {
    Bindings::new([
        ("tab".into(), Value::Text("overview".into())),
        ("open".into(), Value::Bool(false)),
        ("name".into(), Value::Text(String::new())),
    ])
}
fn change(id: &str, value: Value) -> UiEvent {
    UiEvent::Change {
        node_id: id.into(),
        value,
    }
}

#[test]
fn roundtrip_and_hidden_branches_are_checked() {
    let doc = Document::parse(UI).unwrap();
    assert_eq!(
        Document::parse(&serde_json::to_string(&doc).unwrap()).unwrap(),
        doc
    );
    assert!(doc.inspect().contains("notice"));
    assert!(doc.validate_actions([]).is_err());
    doc.validate_actions(["save"]).unwrap();
    let missing = Bindings::new([("tab".into(), Value::Text("overview".into()))]);
    assert!(doc.validate_bindings(&missing).is_err());
    for palette in [Palette::default(), Palette::light()] {
        assert!(render_bound(&doc, &state(), palette, |event| event).is_ok());
    }
}

#[test]
fn switching_and_folding_keep_state_and_limit_visible_validation() {
    let doc = Document::parse(UI).unwrap();
    let mut state = state();
    assert!(doc.field_errors(&state).unwrap().is_empty());
    assert!(
        state
            .apply(&doc, &change("name", Value::Text("hidden".into())))
            .is_err()
    );
    state
        .apply(&doc, &change("tabs", Value::Text("settings".into())))
        .unwrap();
    assert!(doc.field_errors(&state).unwrap().is_empty());
    state
        .apply(&doc, &change("settings", Value::Bool(true)))
        .unwrap();
    assert!(doc.field_errors(&state).unwrap().contains_key("name"));
    state
        .apply(&doc, &change("name", Value::Text("保留内容".into())))
        .unwrap();
    state
        .apply(&doc, &change("settings", Value::Bool(false)))
        .unwrap();
    assert_eq!(state.get("name"), Some(&Value::Text("保留内容".into())));
    let before = state.clone();
    for event in [
        change("tabs", Value::Text("missing".into())),
        change("tabs", Value::Bool(true)),
        change("name", Value::Text("stale".into())),
    ] {
        assert!(state.apply(&doc, &event).is_err());
        assert_eq!(state, before);
    }
}

#[test]
fn strict_fields_children_and_disabled_events() {
    for source in [
        UI.replace("\"概览\",\"设置\"", "\"概览\""),
        UI.replace("\"概览\"", "\" \""),
        UI.replace("帮助说明", " "),
        UI.replace("\"tip\":", "\"typo\":true,\"tip\":"),
        UI.replace("\"id\":\"name\"", "\"id\":\"notice\""),
    ] {
        assert!(Document::parse(&source).is_err());
    }
    let doc = Document::parse(&UI.replace("\"id\":\"tabs\"", "\"id\":\"tabs\",\"disabled\":true"))
        .unwrap();
    let mut state = state();
    let before = state.clone();
    assert!(
        state
            .apply(&doc, &change("tabs", Value::Text("settings".into())))
            .is_err()
    );
    assert_eq!(state, before);
}

#[test]
fn hidden_branches_validate_and_shared_tab_updates_are_atomic() {
    let doc = Document::parse(r#"{"version":1,"title":"共享","root":{"id":"root","type":"column","children":[
        {"id":"editor","type":"input","binding":"tab"},
        {"id":"tabs","type":"tabs","binding":"tab","labels":["一"],"children":[{"id":"page","type":"text","value":"内容"}]}
    ]}}"#).unwrap();
    let mut state = Bindings::new([("tab".into(), Value::Text("page".into()))]);
    let before = state.clone();
    assert!(
        state
            .apply(&doc, &change("editor", Value::Text("bad".into())))
            .is_err()
    );
    assert_eq!(state, before);
    let disabled = Document::parse(&UI.replace(
        "\"id\":\"settings\"",
        "\"id\":\"settings\",\"disabled\":true",
    ))
    .unwrap();
    let mut state = Bindings::new([
        ("tab".into(), Value::Text("settings".into())),
        ("open".into(), Value::Bool(false)),
        ("name".into(), Value::Text(String::new())),
    ]);
    assert!(
        state
            .apply(&disabled, &change("settings", Value::Bool(true)))
            .is_err()
    );
    for children in [
        "[]",
        r#"[{"id":"a","type":"text","value":"a"},{"id":"b","type":"text","value":"b"}]"#,
    ] {
        assert!(Document::parse(&format!(r#"{{"version":1,"title":"提示","root":{{"id":"t","type":"tooltip","tip":"提示","children":{children}}}}}"#)).is_err());
    }
}
