//! Host-owned form state with declarative validation, independent of Studio.
use iced::widget::{container, text};
use iced::{Element, Theme};
use luma_native::{Bindings, Document, Palette, UiEvent, Value, iced, render_bound};

struct App {
    document: Document,
    state: Bindings,
    error: String,
}

#[derive(Debug, Clone)]
enum Message {
    Ui(UiEvent),
}

fn boot() -> App {
    let document = Document::parse(include_str!("../ui/form.json")).expect("valid embedded form");
    document
        .validate_actions(["settings.save"])
        .expect("registered form action");
    let state = Bindings::new([
        ("name".into(), Value::Text(String::new())),
        ("consent".into(), Value::Bool(false)),
        (
            "status".into(),
            Value::Text("Changes are local to this window.".into()),
        ),
    ]);
    document
        .validate_bindings(&state)
        .expect("valid form state");
    App {
        document,
        state,
        error: String::new(),
    }
}

fn handle(app: &mut App, event: UiEvent) -> Result<(), String> {
    match event {
        UiEvent::Change { .. } => app.state.apply(&app.document, &event),
        UiEvent::Action(action) if action == "settings.save" => {
            let errors = app.document.field_errors(&app.state)?;
            let status = if errors.is_empty() {
                "Settings accepted (memory only)."
            } else {
                "Please fix the highlighted fields."
            };
            app.state.set("status", Value::Text(status.into()))
        }
        UiEvent::Action(action) => Err(format!("unknown action {action:?}")),
    }
}

fn update(app: &mut App, message: Message) {
    let Message::Ui(event) = message;
    app.error = handle(app, event).err().unwrap_or_default();
}

fn view(app: &App) -> Element<'_, Message> {
    let form = match render_bound(&app.document, &app.state, Palette::default(), Message::Ui) {
        Ok(form) => form,
        Err(error) => text(error).into(),
    };
    container(iced::widget::column![form, text(&app.error)])
        .padding(24)
        .into()
}

fn main() -> iced::Result {
    iced::application(boot, update, view)
        .title("Luma — Bound form")
        .theme(Theme::Dark)
        .window_size((800.0, 750.0))
        .run()
}

#[test]
fn form_submission_checks_rules_and_uses_current_values() {
    let mut app = boot();
    handle(&mut app, UiEvent::Action("settings.save".into())).unwrap();
    assert_eq!(
        app.state.get("status"),
        Some(&Value::Text("Please fix the highlighted fields.".into()))
    );
    for (id, value) in [
        ("name.input", Value::Text("Project".into())),
        ("consent.input", Value::Bool(true)),
    ] {
        handle(
            &mut app,
            UiEvent::Change {
                node_id: id.into(),
                value,
            },
        )
        .unwrap();
    }
    handle(&mut app, UiEvent::Action("settings.save".into())).unwrap();
    assert_eq!(
        app.state.get("status"),
        Some(&Value::Text("Settings accepted (memory only).".into()))
    );
    assert!(handle(&mut app, UiEvent::Action("unknown".into())).is_err());
}
