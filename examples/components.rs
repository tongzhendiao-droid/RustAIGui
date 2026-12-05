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
        ("region".into(), Value::Text("欧洲".into())),
        ("sync".into(), Value::Bool(true)),
        ("volume".into(), Value::Number(50)),
        ("locked".into(), Value::Text("只读内容".into())),
        (
            "result".into(),
            Value::Text("填写必填项后试试提交。".into()),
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
        status: "样式调整会作用于真实原生组件。".into(),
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
                eprintln!("组件操作失败：{error}");
                state.status =
                    "操作未生效，请检查字段类型、范围或禁用状态；详细诊断见终端。".into();
            }
        }
        Message::Reload => match std::fs::read_to_string(SOURCE)
            .map_err(|e| e.to_string())
            .and_then(|source| replace_document(state, &source))
        {
            Ok(()) => {
                state.status = "界面已重载，主题和输入保持不变。".into();
            }
            Err(error) => {
                eprintln!("界面重载失败：{error}");
                state.status = "重载失败，原界面和输入已保留；请在终端查看详细诊断。".into();
            }
        },
    }
}

fn handle_event(state: &mut Catalogue, event: UiEvent) -> Result<(), String> {
    match event {
        UiEvent::Change { .. } => {
            state.bindings.apply(&state.document, &event)?;
            state.status = "内容已更新 · 所有修改仅保留在当前窗口".into();
        }
        UiEvent::Action(action) => {
            if !ACTIONS.contains(&action.as_str()) {
                return Err(format!("未知操作：{action:?}"));
            }
            if action == "form.submit" {
                let errors = state.document.field_errors(&state.bindings)?;
                let result = if errors.is_empty() {
                    "表单校验通过 · 仅更新内存，未发送或保存。"
                } else {
                    "请完成必填项。"
                };
                state.bindings.set("result", Value::Text(result.into()))?;
            }
            let label = match action.as_str() {
                "create" => "创建项目",
                "details" => "查看详情",
                "learn" => "了解更多",
                "delete" => "删除草稿",
                "disabled" => "禁用操作",
                "form.submit" => "校验表单",
                _ => unreachable!(),
            };
            state.status = format!("操作：{label} · 仅演示，未修改文件");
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
        text("LUMA / 组件展示").size(22),
        iced::widget::space().width(Fill),
        button(if state.light {
            "深色主题"
        } else {
            "浅色主题"
        })
        .on_press(Message::Theme),
        button("强调色").on_press(Message::Accent),
        button("圆角").on_press(Message::Radius),
        button("重载界面").on_press(Message::Reload),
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
        Err(error) => {
            eprintln!("界面渲染失败：{error}");
            text("界面无法显示，请检查绑定配置；详细诊断见终端。")
                .color(palette(state).danger)
                .into()
        }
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
        .default_font(iced::Font::with_name("Noto Sans CJK SC"))
        .title("Luma — 原生组件展示")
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
        Some(&Value::Text("请完成必填项。".into()))
    );
    for (id, value) in [
        ("name.input", Value::Text("原生工作空间".into())),
        ("consent.checkbox", Value::Bool(true)),
        ("region.select", Value::Text("亚太".into())),
        ("sync.toggle", Value::Bool(false)),
        ("volume.slider", Value::Number(75)),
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
            "表单校验通过 · 仅更新内存，未发送或保存。".into()
        ))
    );
    let before = state.bindings.clone();
    for id in [
        "locked.input",
        "locked.select",
        "locked.checkbox",
        "locked.toggle",
        "locked.slider",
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
        source.replace("\"亚太\"", "\"Elsewhere\""),
        source.replace("\"step\":5", "\"step\":10"),
    ] {
        assert!(replace_document(&mut state, &invalid).is_err());
        assert_eq!(state.document, old_document);
        assert_eq!(state.bindings, before);
    }
    state.light = true;
    replace_document(&mut state, &source.replace("少一点喧嚣。", "焕然一新。")).unwrap();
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
    assert!(state.status.contains("创建项目"));
}
