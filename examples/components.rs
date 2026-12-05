//! Live style catalogue built entirely from public library components.
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Color, Element, Fill};
use luma_native::{Bindings, Document, Palette, UiEvent, Value, iced, render_bound};

const SOURCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/ui/components.json");
const ACTIONS: [&str; 6] = [
    "create",
    "details",
    "learn",
    "delete",
    "disabled",
    "form.submit",
];

struct Catalogue {
    document: Document,
    bindings: Bindings,
    light: bool,
    violet: bool,
    rounded: bool,
    status: String,
}

#[derive(Debug, Clone)]
enum Message {
    Theme,
    Accent,
    Radius,
    Reload,
    Ui(UiEvent),
}

fn parse(source: &str) -> Result<Document, String> {
    let document = Document::parse(source)?;
    document.validate_actions(ACTIONS)?;
    Ok(document)
}

fn boot() -> Catalogue {
    let document =
        parse(include_str!("../ui/components.json")).expect("valid component collection");
    let bindings = Bindings::new([
        ("name".into(), Value::Text(String::new())),
        ("consent".into(), Value::Bool(false)),
        ("region".into(), Value::Text("Europe".into())),
        ("sync".into(), Value::Bool(true)),
        ("locked".into(), Value::Text("Read only".into())),
        (
            "result".into(),
            Value::Text("Complete the required fields to try submission.".into()),
        ),
    ]);
    document
        .validate_bindings(&bindings)
        .expect("valid catalogue bindings");
    Catalogue {
        document,
        bindings,
        light: false,
        violet: false,
        rounded: true,
        status: "Style controls affect the actual native components.".into(),
    }
}

fn replace_document(state: &mut Catalogue, source: &str) -> Result<(), String> {
    let document = parse(source)?;
    document.validate_bindings(&state.bindings)?;
    state.document = document;
    Ok(())
}

fn update(state: &mut Catalogue, message: Message) {
    match message {
        Message::Theme => state.light = !state.light,
        Message::Accent => state.violet = !state.violet,
        Message::Radius => state.rounded = !state.rounded,
        Message::Ui(event) => {
            if let Err(error) = handle_event(state, event) {
                state.status = format!("Event rejected: {error}");
            }
        }
        Message::Reload => match std::fs::read_to_string(SOURCE)
            .map_err(|e| e.to_string())
            .and_then(|source| replace_document(state, &source))
        {
            Ok(()) => {
                state.status = "Styles reloaded; theme controls preserved.".into();
            }
            Err(error) => state.status = format!("Reload rejected: {error}"),
        },
    }
}

fn handle_event(state: &mut Catalogue, event: UiEvent) -> Result<(), String> {
    match event {
        UiEvent::Change { .. } => {
            state.bindings.apply(&state.document, &event)?;
            state.status = "Binding updated · changes stay in this window".into();
        }
        UiEvent::Action(action) => {
            if !ACTIONS.contains(&action.as_str()) {
                return Err(format!("unknown action {action:?}"));
            }
            if action == "form.submit" {
                let errors = state.document.field_errors(&state.bindings)?;
                let result = if errors.is_empty() {
                    "Form accepted · memory only, nothing sent or saved."
                } else {
                    "Please complete the required fields."
                };
                state.bindings.set("result", Value::Text(result.into()))?;
            }
            state.status = format!("Received: {action} · preview only, no files modified");
        }
    }
    Ok(())
}

fn palette(state: &Catalogue) -> Palette {
    let mut palette = if state.light {
        Palette::light()
    } else {
        Palette::default()
    };
    if state.violet {
        palette.accent = if state.light {
            Color::from_rgb8(96, 65, 190)
        } else {
            Color::from_rgb8(193, 175, 255)
        };
    }
    palette.radius = if state.rounded { 16.0 } else { 4.0 };
    palette
}

fn view(state: &Catalogue) -> Element<'_, Message> {
    let controls = row![
        text("LUMA / Collection").size(22),
        iced::widget::space().width(Fill),
        button(if state.light {
            "Dark theme"
        } else {
            "Light theme"
        })
        .on_press(Message::Theme),
        button("Accent").on_press(Message::Accent),
        button("Corners").on_press(Message::Radius),
        button("Reload JSON").on_press(Message::Reload),
    ]
    .spacing(12)
    .align_y(iced::Alignment::Center);
    let content = match render_bound(
        &state.document,
        &state.bindings,
        palette(state),
        Message::Ui,
    ) {
        Ok(content) => content,
        Err(error) => text(error).color(palette(state).danger).into(),
    };
    container(
        column![
            controls,
            scrollable(column![container(content).padding(16),].spacing(24)).height(Fill),
            text(&state.status).size(13),
        ]
        .spacing(16),
    )
    .padding(28)
    .width(Fill)
    .height(Fill)
    .into()
}

fn main() -> iced::Result {
    iced::application(boot, update, view)
        .title("Luma — Component Collection")
        .theme(|state: &Catalogue| palette(state).theme())
        .window_size((1200.0, 850.0))
        .run()
}

#[test]
fn invalid_reload_preserves_document_and_controls() {
    let mut state = boot();
    state.light = true;
    let previous = state.document.clone();
    assert!(replace_document(&mut state, "not JSON").is_err());
    assert_eq!(state.document, previous);
    let unknown = include_str!("../ui/components.json").replace("\"create\"", "\"unregistered\"");
    assert!(replace_document(&mut state, &unknown).is_err());
    assert_eq!(state.document, previous);
    assert!(state.light);
}

#[test]
fn form_events_and_reload_preserve_real_state() {
    let mut state = boot();
    handle_event(&mut state, UiEvent::Action("form.submit".into())).unwrap();
    assert_eq!(
        state.bindings.get("result"),
        Some(&Value::Text("Please complete the required fields.".into()))
    );
    for (id, value) in [
        ("name.input", Value::Text("Native workspace".into())),
        ("consent.checkbox", Value::Bool(true)),
        ("region.select", Value::Text("Asia Pacific".into())),
        ("sync.toggle", Value::Bool(false)),
    ] {
        handle_event(
            &mut state,
            UiEvent::Change {
                node_id: id.into(),
                value,
            },
        )
        .unwrap();
    }
    handle_event(&mut state, UiEvent::Action("form.submit".into())).unwrap();
    assert_eq!(
        state.bindings.get("result"),
        Some(&Value::Text(
            "Form accepted · memory only, nothing sent or saved.".into()
        ))
    );
    let before = state.bindings.clone();
    for id in [
        "locked.input",
        "locked.select",
        "locked.checkbox",
        "locked.toggle",
    ] {
        assert!(
            handle_event(
                &mut state,
                UiEvent::Change {
                    node_id: id.into(),
                    value: Value::Text("forbidden".into())
                }
            )
            .is_err()
        );
        assert_eq!(state.bindings, before);
    }
    let source = include_str!("../ui/components.json");
    let old_document = state.document.clone();
    for invalid in [
        source.replace("\"binding\":\"name\"", "\"binding\":\"missing\""),
        source.replace("\"binding\":\"consent\"", "\"binding\":\"name\""),
        source.replace("\"Asia Pacific\"", "\"Elsewhere\""),
    ] {
        assert!(replace_document(&mut state, &invalid).is_err());
        assert_eq!(state.document, old_document);
        assert_eq!(state.bindings, before);
    }
    state.light = true;
    replace_document(&mut state, &source.replace("Less noise.", "Fresh look.")).unwrap();
    assert_eq!(state.bindings, before);
    assert!(state.light);
    assert!(handle_event(&mut state, UiEvent::Action("unknown".into())).is_err());
}

#[test]
fn collection_and_live_controls_use_public_api() {
    let mut state = boot();
    assert!(state.document.inspect().contains("disabled"));
    update(&mut state, Message::Theme);
    update(&mut state, Message::Accent);
    update(&mut state, Message::Radius);
    assert!(state.light && state.violet && !state.rounded);
    assert_eq!(palette(&state).radius, 4.0);
    update(&mut state, Message::Ui(UiEvent::Action("create".into())));
    assert!(state.status.contains("create"));
}
