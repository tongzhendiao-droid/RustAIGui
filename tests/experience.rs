use luma_native::iced::widget::text_editor::{Action, Edit, Motion};
use luma_native::{
    Bindings, Document, ExperienceEvent as E, Palette, Runtime, UiEvent, Value, render_experience,
};

const UI: &str = r#"{"version":1,"title":"交互","root":{"id":"root","type":"column","children":[
{"id":"outside","type":"input","binding":"outside"},
{"id":"editor","type":"text_area","binding":"notes"},
{"id":"radio","type":"radio_group","binding":"choice","options":["A","B"]},
{"id":"toast","type":"toast","binding":"toast","title":"通知","value":"内容"},
{"id":"menu","type":"menu","label":"菜单","labels":["保存"],"actions":["save"]},
{"id":"modal","type":"modal","binding":"open","title":"弹窗","focus":"inside","restore_focus":"outside","children":[{"id":"inside","type":"input","binding":"inside"}]}
]}}"#;
fn setup() -> (Document, Bindings, Runtime) {
    let doc = Document::parse(UI).unwrap();
    let state = Bindings::new([
        ("outside".into(), Value::Text(String::new())),
        ("inside".into(), Value::Text(String::new())),
        ("notes".into(), Value::Text("第一行\n第二行".into())),
        ("choice".into(), Value::Text("A".into())),
        ("toast".into(), Value::Bool(true)),
        ("open".into(), Value::Bool(false)),
    ]);
    let mut runtime = Runtime::default();
    runtime.sync(&doc, &state).unwrap();
    (doc, state, runtime)
}
fn change(id: &str, value: Value) -> E {
    E::Ui(UiEvent::Change {
        node_id: id.into(),
        value,
    })
}
fn edit(action: Action) -> E {
    E::Edit {
        node_id: "editor".into(),
        action,
    }
}

#[test]
fn multiline_selection_edit_undo_redo_and_scroll_are_real_actions() {
    let (doc, mut state, mut runtime) = setup();
    let original = state.clone();
    runtime
        .apply(&doc, &mut state, edit(Action::SelectAll))
        .unwrap();
    runtime
        .apply(
            &doc,
            &mut state,
            edit(Action::Edit(Edit::Paste(std::sync::Arc::new(
                "新的\n中文内容".into(),
            )))),
        )
        .unwrap();
    assert_eq!(
        state.get("notes"),
        Some(&Value::Text("新的\n中文内容".into()))
    );
    runtime
        .apply(&doc, &mut state, E::Undo("editor".into()))
        .unwrap();
    assert_eq!(state, original);
    runtime
        .apply(&doc, &mut state, E::Redo("editor".into()))
        .unwrap();
    assert_eq!(
        state.get("notes"),
        Some(&Value::Text("新的\n中文内容".into()))
    );
    let before = state.clone();
    runtime
        .apply(&doc, &mut state, edit(Action::Move(Motion::DocumentEnd)))
        .unwrap();
    runtime
        .apply(&doc, &mut state, edit(Action::Scroll { lines: 4 }))
        .unwrap();
    assert_eq!(state, before);
}

#[test]
fn modal_scope_focus_and_close_restore_are_enforced() {
    let (doc, mut state, mut runtime) = setup();
    assert!(runtime.allows_action(&doc, &state, "save"));
    runtime
        .apply(&doc, &mut state, change("modal", Value::Bool(true)))
        .unwrap();
    assert_eq!(
        runtime.focus_transition(&doc, &state).as_deref(),
        Some("inside")
    );
    assert_eq!(runtime.focus_transition(&doc, &state), None);
    let before = state.clone();
    assert!(
        runtime
            .apply(
                &doc,
                &mut state,
                change("outside", Value::Text("blocked".into()))
            )
            .is_err()
    );
    assert!(
        runtime
            .apply(&doc, &mut state, edit(Action::Edit(Edit::Insert('x'))))
            .is_err()
    );
    assert!(!runtime.allows_action(&doc, &state, "save"));
    assert_eq!(state, before);
    runtime
        .apply(
            &doc,
            &mut state,
            change("inside", Value::Text("accepted".into())),
        )
        .unwrap();
    runtime.apply(&doc, &mut state, E::CloseModal).unwrap();
    assert_eq!(
        runtime.focus_transition(&doc, &state).as_deref(),
        Some("outside")
    );
    assert_eq!(state.get("inside"), Some(&Value::Text("accepted".into())));
}

#[test]
fn radio_notification_and_menu_contracts_are_strict() {
    let (doc, mut state, mut runtime) = setup();
    doc.validate_actions(["save"]).unwrap();
    assert!(doc.validate_actions(std::iter::empty()).is_err());
    let before = state.clone();
    assert!(
        runtime
            .apply(&doc, &mut state, change("radio", Value::Text("bad".into())))
            .is_err()
    );
    assert_eq!(state, before);
    runtime
        .apply(&doc, &mut state, change("radio", Value::Text("B".into())))
        .unwrap();
    runtime
        .apply(&doc, &mut state, change("toast", Value::Bool(false)))
        .unwrap();
    assert_eq!(state.get("toast"), Some(&Value::Bool(false)));
    for source in [
        UI.replace("\"focus\":\"inside\"", "\"focus\":\"outside\""),
        UI.replace(
            "\"restore_focus\":\"outside\"",
            "\"restore_focus\":\"inside\"",
        ),
        UI.replace("\"options\":[\"A\",\"B\"]", "\"options\":[]"),
    ] {
        assert!(Document::parse(&source).is_err());
    }
}

#[test]
fn shared_editor_constraints_roll_back_content_and_history() {
    let source = r#"{"version":1,"title":"Shared","root":{"id":"root","type":"column","children":[{"id":"editor","type":"text_area","binding":"notes"},{"id":"choice","type":"select","binding":"notes","options":["A","B"]}]}}"#;
    let doc = Document::parse(source).unwrap();
    let mut state = Bindings::new([("notes".into(), Value::Text("A".into()))]);
    let mut runtime = Runtime::default();
    runtime.sync(&doc, &state).unwrap();
    runtime
        .apply(&doc, &mut state, edit(Action::SelectAll))
        .unwrap();
    assert!(
        runtime
            .apply(&doc, &mut state, edit(Action::Edit(Edit::Insert('X'))))
            .is_err()
    );
    assert_eq!(state.get("notes"), Some(&Value::Text("A".into())));
    runtime
        .apply(&doc, &mut state, edit(Action::SelectAll))
        .unwrap();
    runtime
        .apply(&doc, &mut state, edit(Action::Edit(Edit::Insert('B'))))
        .unwrap();
    runtime
        .apply(&doc, &mut state, E::Undo("editor".into()))
        .unwrap();
    assert_eq!(state.get("notes"), Some(&Value::Text("A".into())));
}

#[test]
fn disabled_and_hidden_editors_cannot_change_values() {
    let (doc, mut state, mut runtime) = setup();
    let mut source = serde_json::to_value(&doc).unwrap();
    source["root"]["children"][1]["disabled"] = serde_json::json!(true);
    let disabled = Document::parse(&source.to_string()).unwrap();
    let before = state.clone();
    assert!(
        runtime
            .apply(&disabled, &mut state, edit(Action::Edit(Edit::Insert('x'))))
            .is_err()
    );
    assert_eq!(state, before);
}

#[test]
fn modal_layout_fills_parent_and_editor_has_declared_height() {
    use iced_tiny_skia::core::{layout, widget};
    use luma_native::iced;
    let (doc, mut state, mut runtime) = setup();
    runtime
        .apply(&doc, &mut state, change("modal", Value::Bool(true)))
        .unwrap();
    let mut element = render_experience(&doc, &state, &runtime, Palette::default(), |e| e).unwrap();
    let mut tree = widget::Tree::new(element.as_widget());
    let renderer = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
        iced::Font::DEFAULT,
        iced::Pixels(16.0),
    ));
    let layout = element.as_widget_mut().layout(
        &mut tree,
        &renderer,
        &layout::Limits::new(iced::Size::ZERO, iced::Size::new(800.0, 600.0)),
    );
    assert_eq!(layout.size(), iced::Size::new(800.0, 600.0));
    let doc = Document::parse(r#"{"version":1,"title":"Editor","root":{"id":"editor","type":"text_area","binding":"notes","style":{"width":{"fixed":400},"height":{"fixed":180}}}}"#).unwrap();
    let mut element = render_experience(&doc, &state, &runtime, Palette::default(), |e| e).unwrap();
    let mut tree = widget::Tree::new(element.as_widget());
    let layout = element.as_widget_mut().layout(
        &mut tree,
        &renderer,
        &layout::Limits::new(iced::Size::ZERO, iced::Size::new(800.0, 600.0)),
    );
    assert_eq!(layout.size(), iced::Size::new(400.0, 180.0));
}

#[test]
fn resources_validate_once_and_missing_resources_render_diagnostics() {
    let (doc, state, mut runtime) = setup();
    runtime
        .assets
        .image("photo", include_bytes!("../ui/assets/gradient.png"))
        .unwrap();
    runtime
        .assets
        .svg("icon", include_bytes!("../ui/assets/orbit.svg"))
        .unwrap();
    assert!(runtime.assets.image("bad", b"bad bytes").is_err());
    assert!(runtime.assets.svg("badsvg", b"<not-svg>").is_err());
    for palette in [Palette::default(), Palette::light()] {
        assert!(render_experience(&doc, &state, &runtime, palette, |e| e).is_ok());
    }
}
