//! Independent consumer of the library; no imports from the studio binary.
use iced::widget::{column, container, text};
use iced::{Element, Theme};
use luma_native::{Actions, Document, Palette, iced, render};

const UI: &str = r#"{
  "version": 1,
  "title": "Reusable counter",
  "root": {"id":"counter","type":"column","style":{"spacing":20},"children":[
    {"id":"title","type":"text","value":"Your own native application","style":{"role":"heading"}},
    {"id":"add","type":"button","label":"Add one","action":"counter.add"},
    {"id":"clear","type":"button","label":"Clear","action":"counter.clear"}
  ]}
}"#;

struct App {
    document: Document,
    actions: Actions<u64>,
    count: u64,
    error: String,
}

#[derive(Clone, Debug)]
enum Message {
    Action(String),
}

fn boot() -> App {
    let document = Document::parse(UI).expect("valid embedded UI");
    let mut actions = Actions::new();
    actions
        .register("counter.add", |count: &mut u64| *count += 1)
        .unwrap();
    actions
        .register("counter.clear", |count| *count = 0)
        .unwrap();
    actions.validate(&document).expect("all actions registered");
    App {
        document,
        actions,
        count: 0,
        error: String::new(),
    }
}

fn update(app: &mut App, message: Message) {
    let Message::Action(name) = message;
    app.error = app
        .actions
        .dispatch(&name, &mut app.count)
        .err()
        .unwrap_or_default();
}

fn view(app: &App) -> Element<'_, Message> {
    container(
        column![
            render(&app.document.root, Palette::default(), Message::Action),
            text(format!("Count: {}", app.count)),
            text(&app.error),
        ]
        .spacing(20),
    )
    .padding(32)
    .into()
}

fn main() -> iced::Result {
    iced::application(boot, update, view)
        .theme(Theme::Dark)
        .run()
}

#[test]
fn independent_host_dispatches_namespaced_actions() {
    let mut app = boot();
    update(&mut app, Message::Action("counter.add".into()));
    assert_eq!(app.count, 1);
    update(&mut app, Message::Action("counter.clear".into()));
    assert_eq!(app.count, 0);
    update(&mut app, Message::Action("unknown".into()));
    assert!(!app.error.is_empty());
}
