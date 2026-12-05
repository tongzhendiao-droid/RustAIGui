//! Select, toggle, fixed dimensions and cross-axis alignment via public APIs.
use iced::Element;
use iced::widget::{column, container, scrollable, text};
use luma_native::{Bindings, Document, Palette, UiEvent, Value, iced, render_bound};

struct App {
    document: Document,
    state: Bindings,
    error: String,
}
#[derive(Clone, Debug)]
enum Message {
    Ui(UiEvent),
}
fn boot() -> App {
    let document = Document::parse(include_str!("../ui/preferences.json")).unwrap();
    document.validate_actions(["preferences.save"]).unwrap();
    let state = Bindings::new([
        ("region".into(), Value::Text(String::new())),
        ("sync".into(), Value::Bool(true)),
        ("plan".into(), Value::Text("Team".into())),
        (
            "status".into(),
            Value::Text("No external services are called.".into()),
        ),
    ]);
    document.validate_bindings(&state).unwrap();
    App {
        document,
        state,
        error: String::new(),
    }
}
fn handle(app: &mut App, event: UiEvent) -> Result<(), String> {
    match event {
        UiEvent::Change { .. } => app.state.apply(&app.document, &event),
        UiEvent::Action(action) if action == "preferences.save" => {
            let message = if app.document.field_errors(&app.state)?.is_empty() {
                "Preferences accepted in memory."
            } else {
                "Please select a region."
            };
            app.state.set("status", Value::Text(message.into()))
        }
        UiEvent::Action(action) => Err(format!("unknown action {action:?}")),
    }
}
fn update(app: &mut App, Message::Ui(event): Message) {
    app.error = handle(app, event).err().unwrap_or_default();
}
fn view(app: &App) -> Element<'_, Message> {
    let form = match render_bound(&app.document, &app.state, Palette::default(), Message::Ui) {
        Ok(element) => element,
        Err(error) => text(error).into(),
    };
    container(scrollable(column![form, text(&app.error)].spacing(12)))
        .padding(28)
        .into()
}
fn main() -> iced::Result {
    iced::application(boot, update, view)
        .title("Luma — Preferences")
        .theme(Palette::default().theme())
        .window_size((820.0, 760.0))
        .run()
}
#[test]
fn preferences_updates_and_validates_before_save() {
    let mut app = boot();
    for (node_id, value) in [
        ("region.select", Value::Text("Europe".into())),
        ("sync.toggle", Value::Bool(false)),
    ] {
        handle(
            &mut app,
            UiEvent::Change {
                node_id: node_id.into(),
                value,
            },
        )
        .unwrap();
    }
    handle(&mut app, UiEvent::Action("preferences.save".into())).unwrap();
    assert_eq!(
        app.state.get("status"),
        Some(&Value::Text("Preferences accepted in memory.".into()))
    );
    assert_eq!(app.state.get("sync"), Some(&Value::Bool(false)));
}
