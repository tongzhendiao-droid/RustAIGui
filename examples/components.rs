//! Live style catalogue built entirely from public library components.
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Color, Element, Fill};
use luma_native::{
    Bindings, ExperienceEvent, Palette, ReloadFile, ReloadStatus, Runtime, UiEvent, Value, iced,
    render_experience,
};

const SOURCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/ui/components.json");
const ACTIONS: [&str; 8] = [
    "create",
    "details",
    "learn",
    "delete",
    "disabled",
    "form.submit",
    "modal.open",
    "toast.show",
];

struct Catalogue {
    source: ReloadFile,
    runtime: Runtime,
    reload_error: Option<String>,
    bindings: Bindings,
    light: bool,
    violet: bool,
    rounded: bool,
    status: String,
    inspection: Option<String>,
    contract: Option<String>,
    show_contract: bool,
    edit_id: String,
    edit_text: String,
    data_table: luma_native::DataView,
    data_list: luma_native::DataView,
    data_filter: String,
    data_descending: bool,
    data_target: String,
}

#[derive(Debug, Clone)]
enum Message {
    Theme,
    Accent,
    Radius,
    Reload,
    Poll,
    Inspect,
    Contract,
    PreviewEdit,
    EditId(String),
    EditText(String),
    ResetPreview,
    Experience(ExperienceEvent),
    Escape,
    Tab(bool),
    Table(luma_native::DataEvent),
    List(luma_native::DataEvent),
    ReplaceData,
    FilterData(String),
    ApplyFilter,
    SortData,
    DataTarget(String),
    JumpData,
}

fn boot() -> Catalogue {
    open_catalogue(SOURCE).unwrap_or_else(|error| {
        eprintln!("组件目录初始化失败：{error}");
        std::process::exit(1);
    })
}

fn open_catalogue(
    path: impl AsRef<std::path::Path>,
) -> Result<Catalogue, luma_native::ReloadError> {
    let bindings = Bindings::new([
        (
            "notes".into(),
            Value::Text("这是一个真正的多行编辑器。\n支持选择、滚动和撤销/重做。".into()),
        ),
        ("density".into(), Value::Text("舒适".into())),
        ("toast_open".into(), Value::Bool(true)),
        ("modal_open".into(), Value::Bool(false)),
        ("modal_name".into(), Value::Text(String::new())),
        ("name".into(), Value::Text(String::new())),
        ("consent".into(), Value::Bool(false)),
        ("region".into(), Value::Text("欧洲".into())),
        ("sync".into(), Value::Bool(true)),
        ("active_tab".into(), Value::Text("app.overview".into())),
        ("details_open".into(), Value::Bool(false)),
        ("details_name".into(), Value::Text(String::new())),
        ("volume".into(), Value::Number(50)),
        ("locked".into(), Value::Text("只读内容".into())),
        (
            "result".into(),
            Value::Text("填写必填项后试试提交。".into()),
        ),
    ]);
    let source = ReloadFile::open(path, ACTIONS, &bindings)?;
    let mut runtime = Runtime::default();
    runtime
        .sync(source.document(), &bindings)
        .expect("validated runtime");
    runtime
        .assets
        .svg("orbit", include_bytes!("../ui/assets/orbit.svg"))
        .expect("valid bundled SVG");
    runtime
        .assets
        .image("gradient", include_bytes!("../ui/assets/gradient.png"))
        .expect("valid bundled PNG");
    let _ = runtime.assets.image("broken", b"invalid image");
    Ok(Catalogue {
        source,
        data_filter: String::new(),
        data_descending: false,
        data_target: "project-5000".into(),
        data_table: luma_native::DataView::with_ids(
            vec![
                luma_native::DataColumn {
                    label: "编号".into(),
                    width: 100,
                },
                luma_native::DataColumn {
                    label: "项目".into(),
                    width: 420,
                },
                luma_native::DataColumn {
                    label: "状态".into(),
                    width: 220,
                },
            ],
            identified_table_rows(10_000),
            36,
            288,
            3,
        )
        .expect("valid table"),
        data_list: luma_native::DataView::new(
            vec![luma_native::DataColumn {
                label: "虚拟列表 / 一万条记录".into(),
                width: 380,
            }],
            (0..10_000)
                .map(|index| vec![format!("任务 {:05} · 仅构建可见行", index + 1)])
                .collect(),
            36,
            216,
            3,
        )
        .expect("valid list"),
        runtime,
        inspection: None,
        contract: None,
        show_contract: false,
        edit_id: "title".into(),
        edit_text: "局部修改。\n即刻呈现。".into(),
        reload_error: None,
        bindings,
        light: false,
        violet: false,
        rounded: true,
        status: "每秒检查界面文件 · 输入保留在当前窗口".into(),
    })
}

fn reload(state: &mut Catalogue, manual: bool) {
    match state.source.poll(ACTIONS, &state.bindings) {
        Ok(result) => {
            let recovered = state.reload_error.take().is_some();
            if result == ReloadStatus::Reloaded {
                state.status = "界面已重载，主题和输入保持不变。".into();
                if let Err(error) = state.runtime.sync(state.source.document(), &state.bindings) {
                    state.status = error;
                }
                refresh_inspection(state);
            } else if recovered {
                state.status = "重载已恢复，当前界面与输入保持不变。".into();
            } else if manual {
                state.status = "界面文件未变化，检查通过。".into();
            }
        }
        Err(error) => {
            let error = error.to_string();
            if state.reload_error.as_ref() != Some(&error) {
                eprintln!("界面重载失败：{error}");
            }
            state.reload_error = Some(error);
        }
    }
}

fn refresh_inspection(state: &mut Catalogue) {
    if state.inspection.is_some() {
        state.inspection = Some(
            match state
                .source
                .document()
                .inspect_nodes(&state.bindings)
                .and_then(|nodes| {
                    let resource_errors = state
                        .runtime
                        .assets
                        .validate(state.source.document())
                        .err()
                        .unwrap_or_default();
                    serde_json::to_string_pretty(&serde_json::json!({
                        "nodes": nodes,
                        "resource_errors": resource_errors,
                    }))
                    .map_err(|error| error.to_string())
                }) {
                Ok(json) => json,
                Err(error) => format!("检查失败：{error}"),
            },
        );
    }
}

fn table_rows(count: usize) -> Vec<Vec<String>> {
    (0..count)
        .map(|index| {
            vec![
                format!("{:05}", index + 1),
                format!("原生项目 {}", index + 1),
                if index % 2 == 0 {
                    "就绪".into()
                } else {
                    "处理中".into()
                },
            ]
        })
        .collect()
}

fn identified_table_rows(count: usize) -> Vec<luma_native::DataRow> {
    table_rows(count)
        .into_iter()
        .enumerate()
        .map(|(index, cells)| luma_native::DataRow {
            id: format!("project-{}", index + 1),
            cells,
        })
        .collect()
}

fn update(state: &mut Catalogue, message: Message) -> iced::Task<Message> {
    match message {
        Message::Table(event) | Message::List(event)
            if state
                .runtime
                .active_modal(state.source.document(), &state.bindings)
                .is_some() =>
        {
            let _ = event;
            return iced::Task::none();
        }
        Message::Table(event) => {
            return state.data_table.apply_task(event).unwrap_or_else(|error| {
                state.status = error;
                iced::Task::none()
            });
        }
        Message::List(event) => {
            return state.data_list.apply_task(event).unwrap_or_else(|error| {
                state.status = error;
                iced::Task::none()
            });
        }
        Message::FilterData(value) => {
            state.data_filter = value;
            return iced::Task::none();
        }
        Message::DataTarget(value) => {
            state.data_target = value;
            return iced::Task::none();
        }
        Message::ApplyFilter | Message::SortData | Message::JumpData
            if state
                .runtime
                .active_modal(state.source.document(), &state.bindings)
                .is_some() =>
        {
            return iced::Task::none();
        }
        Message::ApplyFilter | Message::SortData => {
            if matches!(message, Message::SortData) {
                state.data_descending = !state.data_descending;
            }
            if let Err(error) = state
                .data_table
                .set_query(&state.data_filter, Some((0, state.data_descending)))
            {
                state.status = error;
            }
            return iced::Task::none();
        }
        Message::JumpData => {
            return state
                .data_table
                .scroll_to_id(&state.data_target)
                .unwrap_or_else(|error| {
                    state.status = error;
                    iced::Task::none()
                });
        }
        Message::ReplaceData => {
            if state
                .runtime
                .active_modal(state.source.document(), &state.bindings)
                .is_none()
            {
                let count = if state.data_table.total_len() == 10_000 {
                    100
                } else {
                    10_000
                };
                state
                    .data_table
                    .replace_with_ids(identified_table_rows(count))
                    .expect("valid replacement");
            }
            return iced::Task::none();
        }
        Message::Experience(ExperienceEvent::Ui(UiEvent::Action(action))) => {
            if !state
                .runtime
                .allows_action(state.source.document(), &state.bindings, &action)
            {
                state.status = "已拒绝非活动区域操作".into();
                return iced::Task::none();
            }
            if let Err(error) = handle_event(state, UiEvent::Action(action)) {
                state.status = error;
            }
        }
        Message::Experience(event) => {
            if let Err(error) =
                state
                    .runtime
                    .apply(state.source.document(), &mut state.bindings, event)
            {
                state.status = error;
            }
        }
        Message::Escape => {
            if let Err(error) = state.runtime.apply(
                state.source.document(),
                &mut state.bindings,
                ExperienceEvent::CloseModal,
            ) {
                state.status = error;
            }
        }
        Message::Tab(backward) => {
            return if backward {
                iced::widget::operation::focus_previous()
            } else {
                iced::widget::operation::focus_next()
            };
        }
        Message::Theme => state.light = !state.light,
        Message::Accent => state.violet = !state.violet,
        Message::Radius => state.rounded = !state.rounded,
        Message::Reload => reload(state, true),
        Message::Poll => {
            reload(state, false);
            return if let Some(id) = state
                .runtime
                .focus_transition(state.source.document(), &state.bindings)
            {
                iced::widget::operation::focus(id)
            } else {
                iced::Task::none()
            };
        }
        Message::EditId(value) => {
            state.edit_id = value;
            return iced::Task::none();
        }
        Message::EditText(value) => {
            state.edit_text = value;
            return iced::Task::none();
        }
        Message::PreviewEdit => {
            let result = state
                .source
                .document()
                .find_node(&state.edit_id)
                .cloned()
                .ok_or_else(|| format!("找不到节点：{}", state.edit_id))
                .and_then(|mut node| {
                    let luma_native::Kind::Text { value } = &mut node.kind else {
                        return Err("此编辑器仅支持静态 text 节点，其他组件保持不变".into());
                    };
                    *value = state.edit_text.clone();
                    state
                        .source
                        .replace_node(&state.edit_id, node, ACTIONS, &state.bindings)
                        .map_err(|error| error.to_string())
                });
            state.status = match result {
                Ok(()) => "已按 ID 修改文本预览 · 未写入文件，文件变化将覆盖预览".into(),
                Err(error) => format!("预览失败：{error}"),
            };
        }
        Message::ResetPreview => {
            state.status = match state.source.reset_preview(ACTIONS, &state.bindings) {
                Ok(()) => {
                    state.reload_error = None;
                    "已恢复磁盘界面 · 输入保持不变".into()
                }
                Err(error) => format!("恢复失败，保留预览：{error}"),
            };
        }
        Message::Contract => {
            state.show_contract = !state.show_contract;
            if state.show_contract {
                state.inspection = None;
                state.contract.get_or_insert_with(|| {
                    serde_json::to_string_pretty(luma_native::component_contract())
                        .expect("serializable contract")
                });
            }
            return iced::Task::none();
        }
        Message::Inspect => {
            state.show_contract = false;
            state.inspection = if state.inspection.is_some() {
                None
            } else {
                Some(String::new())
            };
        }
    }
    if let Err(error) = state.runtime.sync(state.source.document(), &state.bindings) {
        state.status = error;
    }
    refresh_inspection(state);
    if let Some(id) = state
        .runtime
        .focus_transition(state.source.document(), &state.bindings)
    {
        iced::widget::operation::focus(id)
    } else {
        iced::Task::none()
    }
}

fn handle_event(state: &mut Catalogue, event: UiEvent) -> Result<(), String> {
    match event {
        UiEvent::Change { .. } => {
            state.bindings.apply(state.source.document(), &event)?;
            state.status = "内容已更新 · 所有修改仅保留在当前窗口".into();
        }
        UiEvent::Action(action) => {
            if !ACTIONS.contains(&action.as_str()) {
                return Err(format!("未知操作：{action:?}"));
            }
            if action == "form.submit" {
                let errors = state.source.document().field_errors(&state.bindings)?;
                let result = if errors.is_empty() {
                    "表单校验通过 · 仅更新内存，未发送或保存。"
                } else {
                    "请完成必填项。"
                };
                state.bindings.set("result", Value::Text(result.into()))?;
            }
            if action == "modal.open" {
                state.bindings.set("modal_open", Value::Bool(true))?;
            }
            if action == "toast.show" {
                state.bindings.set("toast_open", Value::Bool(true))?;
            }
            let label = match action.as_str() {
                "modal.open" => "打开弹窗",
                "toast.show" => "显示通知",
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
    palette.caption_size = 14;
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
        button(if state.inspection.is_some() {
            "关闭检查"
        } else {
            "节点检查"
        })
        .on_press(Message::Inspect),
        button(if state.show_contract {
            "关闭契约"
        } else {
            "组件契约"
        })
        .on_press(Message::Contract),
    ]
    .spacing(12)
    .align_y(iced::Alignment::Center);
    let content = match render_experience(
        state.source.document(),
        &state.bindings,
        &state.runtime,
        palette(state),
        Message::Experience,
    ) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("界面渲染失败：{error}");
            text("界面无法显示，请检查绑定配置；详细诊断见终端。")
                .color(palette(state).danger)
                .into()
        }
    };
    if state
        .runtime
        .active_modal(state.source.document(), &state.bindings)
        .is_some()
    {
        return content;
    }
    let data_section = column![
        text("数据视图 / 固定行高虚拟化").size(24),
        text("下方表格刻意限制为 560px，内容宽 740px：拖动底部横向滚动条或 Shift+滚轮查看右侧状态列。").size(14),
        row![
            iced::widget::text_input("筛选单元格（点击应用）", &state.data_filter)
                .on_input(Message::FilterData),
            button("应用筛选").on_press(Message::ApplyFilter),
            button(if state.data_descending {
                "改为升序"
            } else {
                "改为降序"
            })
            .on_press(Message::SortData),
        ]
        .spacing(8),
        row![
            iced::widget::text_input("稳定行 ID，例如 project-5000", &state.data_target)
                .on_input(Message::DataTarget),
            button("选择并定位").on_press(Message::JumpData),
        ]
        .spacing(8),
        button("切换表格数据：100 / 10,000 行").on_press(Message::ReplaceData),
        text(format!(
            "表格筛选后 {} 行 · 当前构建 {} 行 · 选中稳定 ID {}",
            state.data_table.len(),
            state.data_table.visible_range().len(),
            state.data_table.selected_id().unwrap_or("无")
        )),
        container(state.data_table.view(palette(state), Message::Table))
            .width(Fill)
            .max_width(560),
        text(format!(
            "列表 10,000 行 · 当前构建 {} 行 · 选中 {}",
            state.data_list.visible_range().len(),
            state
                .data_list
                .selected()
                .map_or("无".into(), |i| (i + 1).to_string())
        )),
        state.data_list.view(palette(state), Message::List),
    ]
    .spacing(12);
    let preview = scrollable(container(column![content, data_section].spacing(28)).padding(16))
        .height(Fill)
        .width(Fill);
    let workspace: Element<'_, Message> = if state.show_contract {
        row![
            preview,
            container(
                column![
                    text("AI 组件契约").size(20),
                    text("结构由源码生成 · 语义以解析器为准").size(13),
                    scrollable(text(state.contract.as_deref().unwrap_or("")).size(13)).height(Fill),
                ]
                .spacing(12)
            )
            .padding(16)
            .width(440)
            .height(Fill),
        ]
        .spacing(12)
        .height(Fill)
        .into()
    } else if let Some(json) = &state.inspection {
        row![
            preview,
            container(
                column![
                    text("AI 节点检查").size(20),
                    text("声明结构 · 不含输入值 · 非屏幕坐标").size(13),
                    iced::widget::text_input("目标 text 节点 ID", &state.edit_id)
                        .on_input(Message::EditId)
                        .padding(10),
                    iced::widget::text_input("替换文案", &state.edit_text)
                        .on_input(Message::EditText)
                        .padding(10),
                    row![
                        button("应用文本修改").on_press(Message::PreviewEdit),
                        button("恢复磁盘版本").on_press(Message::ResetPreview),
                    ]
                    .spacing(8),
                    text("按 ID 修改静态文本，仅预览、不写文件").size(13),
                    scrollable(text(json).size(13)).height(Fill),
                ]
                .spacing(12)
            )
            .padding(16)
            .width(380)
            .height(Fill),
        ]
        .spacing(12)
        .height(Fill)
        .into()
    } else {
        preview.into()
    };
    container(
        column![
            controls,
            workspace,
            text(if state.reload_error.is_some() {
                "重载失败，原界面和输入已保留；修正文件后自动恢复，详细诊断见终端。"
            } else {
                &state.status
            })
            .size(14),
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
        .title("Luma Component Gallery")
        .subscription(|_| {
            iced::Subscription::batch([
                iced::time::every(std::time::Duration::from_secs(1)).map(|_| Message::Poll),
                iced::event::listen_with(|event, _, _| match event {
                    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                        key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                        ..
                    }) => Some(Message::Escape),
                    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                        key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab),
                        modifiers,
                        ..
                    }) => Some(Message::Tab(modifiers.shift())),
                    _ => None,
                }),
            ])
        })
        .theme(|state: &Catalogue| palette(state).theme())
        .window_size((1200.0, 850.0))
        .run()
}

#[test]
fn text_editor_targets_only_requested_text_and_rejects_other_kinds() {
    let fixture = Fixture::new();
    let mut state = open_catalogue(&fixture.0).unwrap();
    let _ = update(&mut state, Message::EditId("subtitle".into()));
    let _ = update(&mut state, Message::EditText("自定义中文文案".into()));
    let _ = update(&mut state, Message::PreviewEdit);
    assert!(
        matches!(&state.source.document().find_node("subtitle").unwrap().kind,
        luma_native::Kind::Text { value } if value == "自定义中文文案")
    );
    let before = state.source.document().clone();
    for id in ["missing", "collection"] {
        let _ = update(&mut state, Message::EditId(id.into()));
        let _ = update(&mut state, Message::PreviewEdit);
        assert_eq!(state.source.document(), &before);
        assert!(state.status.starts_with("预览失败"));
    }
}

#[test]
fn data_views_select_replace_and_respect_modal_scope() {
    use luma_native::DataEvent;
    let fixture = Fixture::new();
    let mut state = open_catalogue(&fixture.0).unwrap();
    let revision = state.data_table.revision();
    let _ = update(
        &mut state,
        Message::Table(DataEvent::Select { revision, index: 2 }),
    );
    assert_eq!(state.data_table.selected(), Some(2));
    let _ = update(&mut state, Message::ReplaceData);
    assert_eq!(state.data_table.len(), 100);
    assert_eq!(state.data_table.selected_id(), Some("project-3"));
    let _ = update(
        &mut state,
        Message::Table(DataEvent::Select { revision, index: 1 }),
    );
    assert_eq!(state.data_table.selected_id(), Some("project-3"));
    let _ = update(&mut state, Message::FilterData("not found".into()));
    assert_eq!(state.data_table.len(), 100);
    let _ = update(&mut state, Message::ApplyFilter);
    assert!(state.data_table.is_empty());
    let _ = update(&mut state, Message::FilterData(String::new()));
    let _ = update(&mut state, Message::SortData);
    assert_eq!(state.data_table.selected_id(), Some("project-3"));
    let _ = update(&mut state, Message::DataTarget("project-99".into()));
    let _ = update(&mut state, Message::JumpData);
    assert_eq!(state.data_table.selected_id(), Some("project-99"));
    state.bindings.set("modal_open", Value::Bool(true)).unwrap();
    let _ = update(
        &mut state,
        Message::List(DataEvent::Select {
            revision: 0,
            index: 1,
        }),
    );
    assert_eq!(state.data_list.selected(), None);
}

#[test]
fn local_preview_survives_poll_and_resets_without_changing_bindings() {
    let fixture = Fixture::new();
    let mut state = open_catalogue(&fixture.0).unwrap();
    let original = state.source.document().clone();
    let bindings = state.bindings.clone();
    let disk = std::fs::read(&fixture.0).unwrap();
    let _ = update(&mut state, Message::PreviewEdit);
    assert_ne!(state.source.document(), &original);
    let _ = update(&mut state, Message::Poll);
    assert_ne!(state.source.document(), &original);
    assert_eq!(std::fs::read(&fixture.0).unwrap(), disk);
    fixture.write("invalid JSON");
    let _ = update(&mut state, Message::ResetPreview);
    assert_ne!(state.source.document(), &original);
    fixture.write(std::str::from_utf8(&disk).unwrap());
    let _ = update(&mut state, Message::ResetPreview);
    assert_eq!(state.source.document(), &original);
    assert_eq!(state.bindings, bindings);
}

#[test]
fn contract_panel_is_opt_in_cached_and_does_not_touch_bindings() {
    let fixture = Fixture::new();
    let mut state = open_catalogue(&fixture.0).unwrap();
    let before = state.bindings.clone();
    assert!(state.contract.is_none());
    let _ = update(&mut state, Message::Contract);
    assert!(state.show_contract);
    let pointer = state.contract.as_ref().unwrap().as_ptr();
    assert!(
        state
            .contract
            .as_ref()
            .unwrap()
            .contains("x-component-kinds")
    );
    let _ = update(&mut state, Message::Contract);
    assert!(!state.show_contract);
    let _ = update(&mut state, Message::Contract);
    assert_eq!(state.contract.as_ref().unwrap().as_ptr(), pointer);
    let _ = update(&mut state, Message::Inspect);
    assert!(!state.show_contract);
    assert_eq!(state.bindings, before);
}

#[test]
fn inspector_is_opt_in_and_updates_without_exposing_input() {
    let fixture = Fixture::new();
    let mut state = open_catalogue(&fixture.0).unwrap();
    assert!(state.inspection.is_none());
    let _ = update(&mut state, Message::Inspect);
    assert!(state.inspection.as_ref().unwrap().contains("/root"));
    state
        .bindings
        .set("name", Value::Text("private-input-sentinel".into()))
        .unwrap();
    refresh_inspection(&mut state);
    assert!(
        !state
            .inspection
            .as_ref()
            .unwrap()
            .contains("private-input-sentinel")
    );
    let snapshot = state.inspection.clone();
    let _ = update(&mut state, Message::Poll);
    assert_eq!(state.inspection, snapshot);
    let _ = update(&mut state, Message::Inspect);
    assert!(state.inspection.is_none());
}

#[cfg(test)]
struct Fixture(std::path::PathBuf);

#[cfg(test)]
impl Fixture {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let directory =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/catalogue-tests");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join(format!(
            "{}-{}.json",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::write(&path, include_str!("../ui/components.json")).unwrap();
        Self(path)
    }
    fn write(&self, source: &str) {
        std::fs::write(&self.0, source).unwrap();
    }
}

#[cfg(test)]
impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_file(&self.0).expect("remove test fixture");
    }
}

#[test]
fn invalid_reload_preserves_document_and_controls() {
    let fixture = Fixture::new();
    let mut state = open_catalogue(&fixture.0).unwrap();
    state.light = true;
    let previous = state.source.document().clone();
    fixture.write("not JSON");
    let _ = update(&mut state, Message::Poll);
    assert!(state.reload_error.is_some());
    let error = state.reload_error.clone();
    let _ = update(&mut state, Message::Poll);
    assert_eq!(state.reload_error, error);
    assert_eq!(state.source.document(), &previous);
    let unknown = include_str!("../ui/components.json").replace("\"create\"", "\"unregistered\"");
    fixture.write(&unknown);
    let _ = update(&mut state, Message::Poll);
    assert!(state.reload_error.is_some());
    assert_eq!(state.source.document(), &previous);
    assert!(state.light);
    fixture.write(include_str!("../ui/components.json"));
    let _ = update(&mut state, Message::Poll);
    assert!(state.reload_error.is_none());
    assert!(state.status.contains("恢复"));
}

#[test]
fn form_events_and_reload_preserve_real_state() {
    let fixture = Fixture::new();
    let mut state = open_catalogue(&fixture.0).unwrap();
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
    let old_document = state.source.document().clone();
    for invalid in [
        source.replace("\"binding\":\"name\"", "\"binding\":\"missing\""),
        source.replace("\"binding\":\"consent\"", "\"binding\":\"name\""),
        source.replace("\"亚太\"", "\"Elsewhere\""),
        source.replace("\"step\":5", "\"step\":10"),
    ] {
        fixture.write(&invalid);
        let _ = update(&mut state, Message::Poll);
        assert!(state.reload_error.is_some());
        assert_eq!(state.source.document(), &old_document);
        assert_eq!(state.bindings, before);
    }
    state.light = true;
    fixture.write(&source.replace("少一点喧嚣。", "焕然一新。"));
    let _ = update(&mut state, Message::Poll);
    assert!(state.reload_error.is_none());
    assert!(
        serde_json::to_string(state.source.document())
            .unwrap()
            .contains("焕然一新")
    );
    assert_eq!(state.bindings, before);
    assert!(state.light);
    assert!(handle_event(&mut state, UiEvent::Action("unknown".into())).is_err());
}

#[test]
fn tabs_and_disclosure_preserve_values_and_scope_required_rules() {
    let fixture = Fixture::new();
    let mut state = open_catalogue(&fixture.0).unwrap();
    let change = |state: &mut Catalogue, id: &str, value| {
        handle_event(
            state,
            UiEvent::Change {
                node_id: id.into(),
                value,
            },
        )
    };
    assert!(
        change(
            &mut state,
            "app.details.input",
            Value::Text("隐藏输入".into())
        )
        .is_err()
    );
    change(&mut state, "app.tabs", Value::Text("app.advanced".into())).unwrap();
    change(&mut state, "app.disclosure", Value::Bool(true)).unwrap();
    assert!(
        state
            .source
            .document()
            .field_errors(&state.bindings)
            .unwrap()
            .contains_key("details_name")
    );
    change(
        &mut state,
        "app.details.input",
        Value::Text("保留内容".into()),
    )
    .unwrap();
    change(&mut state, "app.disclosure", Value::Bool(false)).unwrap();
    assert!(
        !state
            .source
            .document()
            .field_errors(&state.bindings)
            .unwrap()
            .contains_key("details_name")
    );
    change(&mut state, "app.tabs", Value::Text("app.overview".into())).unwrap();
    let before = state.bindings.clone();
    assert!(change(&mut state, "app.tabs", Value::Text("missing".into())).is_err());
    assert_eq!(state.bindings, before);
    let _ = update(&mut state, Message::Reload);
    assert_eq!(
        state.bindings.get("details_name"),
        Some(&Value::Text("保留内容".into()))
    );
}

#[test]
fn initial_load_failure_is_reported() {
    let fixture = Fixture::new();
    fixture.write("invalid");
    assert!(matches!(
        open_catalogue(&fixture.0),
        Err(luma_native::ReloadError::Invalid { .. })
    ));
}

#[test]
fn collection_and_live_controls_use_public_api() {
    let fixture = Fixture::new();
    let mut state = open_catalogue(&fixture.0).unwrap();
    assert!(state.source.document().inspect().contains("disabled"));
    let _ = update(&mut state, Message::Theme);
    let _ = update(&mut state, Message::Accent);
    let _ = update(&mut state, Message::Radius);
    assert!(state.light && state.violet && !state.rounded);
    assert_eq!(palette(&state).radius, 4.0);
    let _ = update(
        &mut state,
        Message::Experience(ExperienceEvent::Ui(UiEvent::Action("create".into()))),
    );
    assert!(state.status.contains("创建项目"));
}
