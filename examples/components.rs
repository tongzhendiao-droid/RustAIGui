//! Live style catalogue built entirely from public library components.
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Color, Element, Fill, Theme};
use luma_native::{Document, Palette, iced, render};

const SOURCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/ui/components.json");
const ACTIONS: [&str; 5] = ["create", "details", "learn", "delete", "disabled"];

struct Catalogue {
    document: Document,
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
    Action(String),
}

fn parse(source: &str) -> Result<Document, String> {
    let document = Document::parse(source)?;
    document.validate_actions(ACTIONS)?;
    Ok(document)
}

fn boot() -> Catalogue {
    Catalogue {
        document: parse(include_str!("../ui/components.json")).expect("valid component collection"),
        light: false,
        violet: false,
        rounded: true,
        status: "Style controls affect the actual native components.".into(),
    }
}

fn replace_document(state: &mut Catalogue, source: &str) -> Result<(), String> {
    let document = parse(source)?;
    state.document = document;
    Ok(())
}

fn update(state: &mut Catalogue, message: Message) {
    match message {
        Message::Theme => state.light = !state.light,
        Message::Accent => state.violet = !state.violet,
        Message::Radius => state.rounded = !state.rounded,
        Message::Action(action) => {
            state.status = format!("Received: {action} · preview only, no files modified")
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
    container(scrollable(
        column![
            controls,
            render(&state.document.root, palette(state), Message::Action),
            text(&state.status).size(13),
        ]
        .spacing(24),
    ))
    .padding(28)
    .width(Fill)
    .height(Fill)
    .into()
}

fn main() -> iced::Result {
    iced::application(boot, update, view)
        .title("Luma — Component Collection")
        .theme(|state: &Catalogue| {
            if state.light {
                Theme::Light
            } else {
                Theme::Dark
            }
        })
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
fn collection_and_live_controls_use_public_api() {
    let mut state = boot();
    assert!(state.document.inspect().contains("disabled"));
    update(&mut state, Message::Theme);
    update(&mut state, Message::Accent);
    update(&mut state, Message::Radius);
    assert!(state.light && state.violet && !state.rounded);
    assert_eq!(palette(&state).radius, 4.0);
    update(&mut state, Message::Action("create".into()));
    assert!(state.status.contains("create"));
}
