use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Background, Border, Color, Element, Fill, Theme};
use luma_native::{Actions, Document, Palette, render};

const SOURCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/ui/showcase.json");

struct Studio {
    document: Document,
    count: u64,
    actions: Actions<u64>,
    status: String,
    inspect: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Action(String),
    Reload,
    Inspect,
}

impl Default for Studio {
    fn default() -> Self {
        let mut actions = Actions::new();
        actions
            .register("increment", |count: &mut u64| *count += 1)
            .expect("unique action");
        actions
            .register("reset", |count| *count = 0)
            .expect("unique action");
        let document = Document::parse(include_str!("../ui/showcase.json"))
            .expect("bundled showcase must be valid");
        actions
            .validate(&document)
            .expect("bundled actions must be registered");
        Self {
            document,
            actions,
            count: 0,
            status: "Ready · native renderer".into(),
            inspect: false,
        }
    }
}

fn update(state: &mut Studio, message: Message) {
    match message {
        Message::Action(action) => {
            state.status = match state.actions.dispatch(&action, &mut state.count) {
                Ok(()) => format!("Action dispatched · {} creations", state.count),
                Err(error) => error,
            };
        }
        Message::Reload => {
            let result = std::fs::read_to_string(SOURCE)
                .map_err(|error| error.to_string())
                .and_then(|source| Document::parse(&source))
                .and_then(|document| {
                    state.actions.validate(&document)?;
                    Ok(document)
                });
            match result {
                Ok(document) => {
                    state.document = document;
                    state.status = "Interface reloaded · state preserved".into();
                }
                Err(error) => state.status = format!("Reload rejected: {error}"),
            }
        }
        Message::Inspect => state.inspect = !state.inspect,
    }
}

fn panel(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(27, 31, 29))),
        border: Border {
            color: Color::from_rgb8(51, 58, 51),
            width: 1.0,
            radius: 20.0.into(),
        },
        ..Default::default()
    }
}

fn view(state: &Studio) -> Element<'_, Message> {
    let header = row![
        text("LUMA / native").size(24),
        iced::widget::space().width(Fill),
        button("Reload UI")
            .on_press(Message::Reload)
            .padding([10, 18]),
        button(if state.inspect {
            "Hide structure"
        } else {
            "Inspect structure"
        })
        .on_press(Message::Inspect)
        .padding([10, 18]),
    ]
    .spacing(12)
    .align_y(iced::Alignment::Center);

    let hero = container(render(
        &state.document.root,
        Palette::default(),
        Message::Action,
    ))
    .padding(40)
    .width(Fill)
    .style(panel);
    let detail: Element<'_, Message> = if state.inspect {
        container(text(state.document.inspect()).size(14))
            .padding(24)
            .width(Fill)
            .style(panel)
            .into()
    } else {
        row![
            card(
                "01 / COMPOSE",
                "Structure, not guesswork.",
                "Stable node identities and explicit actions."
            ),
            card(
                "02 / REFINE",
                "Change without rebuilding.",
                "Reload the interface. Keep your state."
            ),
            card(
                "03 / OBSERVE",
                "Nothing hidden.",
                "Inspect the same tree that renders the UI."
            ),
        ]
        .spacing(16)
        .into()
    };
    let footer = row![
        text(&state.status).size(13),
        iced::widget::space().width(Fill),
        text(format!("{:02} creations / Rust + iced", state.count)).size(13),
    ];
    container(scrollable(
        column![
            header,
            text(&state.document.title).size(15),
            hero,
            detail,
            footer
        ]
        .spacing(24),
    ))
    .padding(32)
    .width(Fill)
    .height(Fill)
    .into()
}

fn card<'a>(eyebrow: &'a str, title: &'a str, description: &'a str) -> Element<'a, Message> {
    container(
        column![
            text(eyebrow)
                .size(12)
                .color(Color::from_rgb8(175, 211, 121)),
            text(title).size(21),
            text(description).size(14),
        ]
        .spacing(16),
    )
    .padding(24)
    .width(Fill)
    .style(panel)
    .into()
}

fn main() -> iced::Result {
    if std::env::args().any(|argument| argument == "--inspect") {
        match std::fs::read_to_string(SOURCE)
            .map_err(|e| e.to_string())
            .and_then(|source| Document::parse(&source))
        {
            Ok(document) => println!("{}", document.inspect()),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    iced::application(Studio::default, update, view)
        .title("Luma — Native UI Studio")
        .theme(Theme::Dark)
        .window_size((1180.0, 820.0))
        .run()
}
