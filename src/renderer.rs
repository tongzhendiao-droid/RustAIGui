use crate::{
    Align, Bindings, Document, Elevation, Kind, Node, Role, Style, Surface, UiEvent, Value,
    Variant, Width,
};
use iced::widget::{
    Column, Row, button, checkbox, container, pick_list, progress_bar, rule, slider, text,
    text_input, toggler,
};
use iced::{Border, Color, Element, Length};
use std::collections::BTreeMap;

/// Appearance tokens shared by all nodes. IDs never determine appearance.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub body: Color,
    pub muted: Color,
    pub accent: Color,
    pub surface: Color,
    pub border: Color,
    pub danger: Color,
    /// Corner radius in logical pixels.
    pub radius: f32,
    pub body_size: u16,
    pub heading_size: u16,
    pub caption_size: u16,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            body: Color::from_rgb8(230, 233, 225),
            muted: Color::from_rgb8(161, 172, 163),
            accent: Color::from_rgb8(175, 211, 121),
            surface: Color::from_rgb8(35, 43, 39),
            border: Color::from_rgb8(72, 85, 76),
            danger: Color::from_rgb8(232, 115, 115),
            radius: 12.0,
            body_size: 17,
            heading_size: 48,
            caption_size: 13,
        }
    }
}

impl Palette {
    /// Match host widgets and popup menus to the same design tokens.
    pub fn theme(self) -> iced::Theme {
        iced::Theme::custom(
            "Luma",
            iced::theme::Palette {
                background: self.surface,
                text: self.body,
                primary: self.accent,
                success: self.accent,
                warning: self.danger,
                danger: self.danger,
            },
        )
    }

    pub fn light() -> Self {
        Self {
            body: Color::from_rgb8(30, 43, 35),
            muted: Color::from_rgb8(94, 110, 100),
            accent: Color::from_rgb8(55, 111, 63),
            surface: Color::from_rgb8(247, 250, 245),
            border: Color::from_rgb8(201, 214, 202),
            danger: Color::from_rgb8(175, 42, 48),
            ..Self::default()
        }
    }
}

fn panel_style(palette: Palette, style: &Style) -> container::Style {
    let background = match style.surface {
        Surface::Flat => palette.surface.into(),
        Surface::Raised => mix(palette.surface, palette.body, 0.035).into(),
        Surface::Accent => iced::Background::Gradient(
            iced::gradient::Linear::new(iced::Radians(0.65))
                .add_stop(0.0, mix(palette.surface, palette.accent, 0.18))
                .add_stop(0.6, mix(palette.surface, palette.accent, 0.07))
                .add_stop(1.0, palette.surface)
                .into(),
        ),
    };
    let elevation = match (style.shadow, style.surface) {
        (Elevation::Auto, Surface::Flat) => Elevation::None,
        (Elevation::Auto, _) => Elevation::Soft,
        (explicit, _) => explicit,
    };
    let shadow = match elevation {
        Elevation::Soft | Elevation::Strong => {
            let strong = elevation == Elevation::Strong;
            iced::Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, if strong { 0.20 } else { 0.10 }),
                offset: iced::Vector::new(0.0, if strong { 8.0 } else { 3.0 }),
                blur_radius: if strong { 24.0 } else { 12.0 },
            }
        }
        _ => iced::Shadow::default(),
    };
    container::Style {
        background: Some(background),
        text_color: Some(palette.body),
        border: Border {
            color: if style.surface == Surface::Accent {
                mix(palette.border, palette.accent, 0.35)
            } else {
                palette.border
            },
            width: 1.0,
            radius: style.radius.map(f32::from).unwrap_or(palette.radius).into(),
        },
        shadow,
        ..container::Style::default()
    }
}

fn input_style(palette: Palette, status: text_input::Status, invalid: bool) -> text_input::Style {
    let focused = matches!(status, text_input::Status::Focused { .. });
    let disabled = status == text_input::Status::Disabled;
    let color = if disabled {
        palette.border
    } else if invalid {
        palette.danger
    } else if focused {
        palette.accent
    } else if status == text_input::Status::Hovered {
        palette.muted
    } else {
        palette.border
    };
    text_input::Style {
        background: palette.surface.into(),
        border: Border {
            color,
            width: if focused { 2.0 } else { 1.0 },
            radius: palette.radius.into(),
        },
        icon: palette.muted,
        placeholder: palette.muted,
        value: if disabled {
            palette.muted
        } else {
            palette.body
        },
        selection: mix(palette.surface, palette.accent, 0.35),
    }
}

fn mix(color: Color, target: Color, amount: f32) -> Color {
    Color {
        r: color.r + (target.r - color.r) * amount,
        g: color.g + (target.g - color.g) * amount,
        b: color.b + (target.b - color.b) * amount,
        a: color.a + (target.a - color.a) * amount,
    }
}

// Pick a readable foreground for arbitrary host-provided accent/danger tokens.
fn foreground(background: Color) -> Color {
    let linear = |value: f32| {
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = 0.2126 * linear(background.r)
        + 0.7152 * linear(background.g)
        + 0.0722 * linear(background.b);
    if luminance > 0.179 {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

fn button_style(palette: Palette, variant: Variant, status: button::Status) -> button::Style {
    let (background, text_color, border_width) = match variant {
        Variant::Primary => (palette.accent, foreground(palette.accent), 0.0),
        Variant::Secondary => (palette.surface, palette.body, 1.0),
        Variant::Ghost => (Color::TRANSPARENT, palette.body, 0.0),
        Variant::Danger => (palette.danger, foreground(palette.danger), 0.0),
    };
    let mut style = button::Style {
        background: Some(background.into()),
        text_color,
        border: Border {
            color: palette.border,
            width: border_width,
            radius: palette.radius.into(),
        },
        ..button::Style::default()
    };
    match status {
        button::Status::Active => {}
        button::Status::Hovered | button::Status::Pressed => {
            let amount = if status == button::Status::Pressed {
                0.24
            } else {
                0.12
            };
            let base = if variant == Variant::Ghost {
                palette.surface
            } else {
                background
            };
            style.background = Some(mix(base, palette.body, amount).into());
        }
        button::Status::Disabled => {
            style.background = Some(mix(background, palette.surface, 0.75).into());
            style.text_color = palette.muted;
            style.border.color = mix(palette.border, palette.surface, 0.5);
        }
    }
    style
}

/// Render a validated node tree into any host message type.
/// The callback translates an action name into a host message, not execution.
pub fn render<'a, Message: Clone + 'a>(
    node: &'a Node,
    palette: Palette,
    on_action: impl Fn(String) -> Message + Copy + 'a,
) -> Element<'a, Message> {
    render_node(
        node,
        palette,
        None,
        None,
        on_action,
        None::<fn(UiEvent) -> Message>,
    )
}

/// Validate bindings and render interactive controls. Invalid references return an error.
pub fn render_bound<'a, Message: Clone + 'a>(
    document: &'a Document,
    state: &'a Bindings,
    palette: Palette,
    on_event: impl Fn(UiEvent) -> Message + Copy + 'a,
) -> Result<Element<'a, Message>, String> {
    let errors = document.field_errors(state)?;
    Ok(render_node(
        &document.root,
        palette,
        Some(state),
        Some(&errors),
        move |action| on_event(UiEvent::Action(action)),
        Some(on_event),
    ))
}

fn render_node<'a, Message: Clone + 'a>(
    node: &'a Node,
    palette: Palette,
    state: Option<&'a Bindings>,
    errors: Option<&BTreeMap<String, String>>,
    on_action: impl Fn(String) -> Message + Copy + 'a,
    on_event: Option<impl Fn(UiEvent) -> Message + Copy + 'a>,
) -> Element<'a, Message> {
    let length = |size| match size {
        Width::Shrink => Length::Shrink,
        Width::Fill => Length::Fill,
        Width::Fixed(pixels) => Length::Fixed(f32::from(pixels)),
    };
    let width = length(node.style.width);
    let height = length(node.style.height);
    let align = match node.style.align {
        Align::Start => iced::Alignment::Start,
        Align::Center => iced::Alignment::Center,
        Align::End => iced::Alignment::End,
    };
    let element: Element<'a, Message> = match &node.kind {
        Kind::Column { children } | Kind::Panel { children } => {
            let column = Column::with_children(
                children
                    .iter()
                    .map(|child| render_node(child, palette, state, errors, on_action, on_event)),
            )
            .spacing(f32::from(node.style.spacing))
            .align_x(align)
            .height(height)
            .width(width);
            if matches!(&node.kind, Kind::Panel { .. }) {
                container(column)
                    .padding(node.style.inset)
                    .width(width)
                    .style(move |_| panel_style(palette, &node.style))
                    .into()
            } else {
                column.into()
            }
        }
        Kind::Row { children } => Row::with_children(
            children
                .iter()
                .map(|child| render_node(child, palette, state, errors, on_action, on_event)),
        )
        .spacing(f32::from(node.style.spacing))
        .align_y(align)
        .height(height)
        .width(width)
        .into(),
        Kind::Text { value } => {
            let (size, color) = match node.style.role {
                Role::Body => (palette.body_size, palette.body),
                Role::Heading => (palette.heading_size, palette.body),
                Role::Caption => (palette.caption_size, palette.muted),
                Role::Accent => (palette.body_size, palette.accent),
            };
            text(value)
                .size(f32::from(size))
                .color(color)
                .width(width)
                .into()
        }
        Kind::Button {
            label,
            action,
            disabled,
        } => {
            let variant = node.style.variant;
            let widget = button(text(label).size(f32::from(palette.body_size)))
                .padding([14, 22])
                .width(width)
                .style(move |_, status| button_style(palette, variant, status));
            if *disabled {
                widget.into()
            } else {
                widget.on_press(on_action(action.clone())).into()
            }
        }
        Kind::Badge { label } => container(text(label).size(f32::from(palette.caption_size)))
            .padding([4, 10])
            .width(width)
            .style(move |_| container::Style {
                background: Some(
                    match node.style.variant {
                        Variant::Primary => mix(palette.surface, palette.accent, 0.12),
                        Variant::Danger => mix(palette.surface, palette.danger, 0.12),
                        Variant::Secondary => palette.surface,
                        Variant::Ghost => Color::TRANSPARENT,
                    }
                    .into(),
                ),
                text_color: Some(match node.style.variant {
                    Variant::Primary => palette.accent,
                    Variant::Danger => palette.danger,
                    Variant::Secondary | Variant::Ghost => palette.body,
                }),
                border: Border {
                    color: palette.border,
                    width: 1.0,
                    radius: 999.0.into(),
                },
                ..container::Style::default()
            })
            .into(),
        Kind::Input {
            binding,
            placeholder,
            disabled,
            ..
        } => {
            if let (Some(Value::Text(value)), Some(callback)) =
                (state.and_then(|state| state.get(binding)), on_event)
            {
                let invalid = errors.is_some_and(|errors| errors.contains_key(binding));
                let widget = text_input(placeholder, value)
                    .size(f32::from(palette.body_size))
                    .padding([12, 16])
                    .width(width)
                    .style(move |_, status| input_style(palette, status, invalid));
                if *disabled {
                    widget.into()
                } else {
                    widget
                        .on_input(move |value| {
                            callback(UiEvent::Change {
                                node_id: node.id.clone(),
                                value: Value::Text(value),
                            })
                        })
                        .into()
                }
            } else {
                text(format!("{}: input requires render_bound", node.id))
                    .color(palette.danger)
                    .into()
            }
        }
        Kind::Checkbox {
            binding,
            label,
            disabled,
            ..
        } => {
            if let (Some(Value::Bool(value)), Some(callback)) =
                (state.and_then(|state| state.get(binding)), on_event)
            {
                let control_theme = palette.theme();
                let widget = checkbox(*value)
                    .label(label)
                    .width(width)
                    .style(move |_, status| {
                        let mut style = checkbox::primary(&control_theme, status);
                        style.border.radius = 5.0.into();
                        style
                    });
                if *disabled {
                    widget.into()
                } else {
                    widget
                        .on_toggle(move |value| {
                            callback(UiEvent::Change {
                                node_id: node.id.clone(),
                                value: Value::Bool(value),
                            })
                        })
                        .into()
                }
            } else {
                text(format!("{}: checkbox requires render_bound", node.id))
                    .color(palette.danger)
                    .into()
            }
        }
        Kind::Select {
            binding,
            options,
            placeholder,
            disabled,
            ..
        } => {
            if let (Some(Value::Text(value)), Some(callback)) =
                (state.and_then(|state| state.get(binding)), on_event)
            {
                if *disabled {
                    // iced PickList has no disabled API; a non-interactive button
                    // preserves the displayed value without exposing a popup.
                    button(text(if value.is_empty() { placeholder } else { value }))
                        .padding([12, 16])
                        .style(move |_, status| button_style(palette, Variant::Secondary, status))
                        .width(width)
                        .into()
                } else {
                    let control_theme = palette.theme();
                    pick_list(
                        options.as_slice(),
                        (!value.is_empty()).then_some(value),
                        move |value| {
                            callback(UiEvent::Change {
                                node_id: node.id.clone(),
                                value: Value::Text(value),
                            })
                        },
                    )
                    .menu_style(move |_| iced::widget::overlay::menu::default(&palette.theme()))
                    .placeholder(placeholder)
                    .padding([12, 16])
                    .style(move |_, status| {
                        let mut style = pick_list::default(&control_theme, status);
                        style.border.radius = palette.radius.into();
                        style
                    })
                    .width(width)
                    .into()
                }
            } else {
                text(format!("{}: select requires render_bound", node.id))
                    .color(palette.danger)
                    .into()
            }
        }
        Kind::Toggle {
            binding,
            label,
            disabled,
            ..
        } => {
            if let (Some(Value::Bool(value)), Some(callback)) =
                (state.and_then(|state| state.get(binding)), on_event)
            {
                let control_theme = palette.theme();
                let widget = toggler(*value)
                    .label(label)
                    .width(width)
                    .style(move |_, status| toggler::default(&control_theme, status));
                if *disabled {
                    widget.into()
                } else {
                    widget
                        .on_toggle(move |value| {
                            callback(UiEvent::Change {
                                node_id: node.id.clone(),
                                value: Value::Bool(value),
                            })
                        })
                        .into()
                }
            } else {
                text(format!("{}: toggle requires render_bound", node.id))
                    .color(palette.danger)
                    .into()
            }
        }
        Kind::Slider {
            binding,
            min,
            max,
            step,
            disabled,
        } => {
            if let (Some(Value::Number(value)), Some(callback)) =
                (state.and_then(|state| state.get(binding)), on_event)
            {
                // Use zero-based indices so iced's keyboard stepping (anchored at zero)
                // agrees with the protocol's min-anchored integer steps, even for negatives.
                let count = ((i64::from(*max) - i64::from(*min)) / i64::from(*step)) as u32;
                let index = ((i64::from(*value) - i64::from(*min)) / i64::from(*step)) as u32;
                let theme = palette.theme();
                if *disabled {
                    progress_bar(0.0..=count as f32, index as f32)
                        .girth(6)
                        .length(width)
                        .style(move |_| progress_bar::secondary(&theme))
                        .into()
                } else {
                    slider(0..=count, index, move |index: u32| {
                        let value = i64::from(*min) + i64::from(index) * i64::from(*step);
                        callback(UiEvent::Change {
                            node_id: node.id.clone(),
                            value: Value::Number(value as i32),
                        })
                    })
                    .step(1_u32)
                    .width(width)
                    .style(move |_, status| slider::default(&theme, status))
                    .into()
                }
            } else {
                text(format!("{}: slider requires render_bound", node.id))
                    .color(palette.danger)
                    .into()
            }
        }
        Kind::BoundText { binding } => match state.and_then(|state| state.get(binding)) {
            Some(value @ (Value::Text(_) | Value::Number(_))) => {
                let value = match value {
                    Value::Text(value) => value.clone(),
                    Value::Number(value) => value.to_string(),
                    _ => unreachable!(),
                };
                let (size, color) = match node.style.role {
                    Role::Body => (palette.body_size, palette.body),
                    Role::Heading => (palette.heading_size, palette.body),
                    Role::Caption => (palette.caption_size, palette.muted),
                    Role::Accent => (palette.body_size, palette.accent),
                };
                text(value)
                    .size(f32::from(size))
                    .color(color)
                    .width(width)
                    .into()
            }
            _ => text(format!("{}: bound_text requires render_bound", node.id))
                .color(palette.danger)
                .into(),
        },
        Kind::FieldError { binding } => match errors {
            Some(errors) => text(errors.get(binding).cloned().unwrap_or_default())
                .size(f32::from(palette.caption_size))
                .color(palette.danger)
                .into(),
            None => text(format!("{}: field_error requires render_bound", node.id))
                .color(palette.danger)
                .into(),
        },
        Kind::Divider => rule::horizontal(1)
            .style(move |_| rule::Style {
                color: palette.border,
                radius: 0.0.into(),
                fill_mode: rule::FillMode::Full,
                snap: true,
            })
            .into(),
    };
    container(element)
        .padding(node.style.padding)
        .height(height)
        .width(width)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Document;
    use std::cell::Cell;

    #[test]
    fn panel_surfaces_resolve_tokens_and_explicit_overrides() {
        for palette in [Palette::default(), Palette::light()] {
            let mut style = Style::default();
            let flat = panel_style(palette, &style);
            assert_eq!(flat.background, Some(palette.surface.into()));
            assert_eq!(flat.shadow, iced::Shadow::default());
            assert_eq!(flat.border.radius, palette.radius.into());
            style.surface = Surface::Raised;
            let raised = panel_style(palette, &style);
            assert_ne!(raised.background, flat.background);
            assert!(raised.shadow.blur_radius > 0.0);
            style.surface = Surface::Accent;
            let accent = panel_style(palette, &style);
            let Some(iced::Background::Gradient(iced::Gradient::Linear(gradient))) =
                accent.background
            else {
                panic!("accent must use a native gradient")
            };
            assert_eq!(gradient.stops.iter().flatten().count(), 3);
            assert_eq!(
                gradient.stops[0].unwrap().color,
                mix(palette.surface, palette.accent, 0.18)
            );
            style.radius = Some(0);
            style.shadow = Elevation::None;
            assert_eq!(panel_style(palette, &style).border.radius, 0.0.into());
            assert_eq!(panel_style(palette, &style).shadow, iced::Shadow::default());
            style.shadow = Elevation::Strong;
            assert!(panel_style(palette, &style).shadow.blur_radius > raised.shadow.blur_radius);
        }
    }

    #[test]
    fn input_states_follow_tokens_and_preserve_error_priority() {
        for palette in [Palette::default(), Palette::light()] {
            let active = input_style(palette, text_input::Status::Active, false);
            let focus = input_style(
                palette,
                text_input::Status::Focused { is_hovered: false },
                false,
            );
            let error = input_style(
                palette,
                text_input::Status::Focused { is_hovered: true },
                true,
            );
            let disabled = input_style(palette, text_input::Status::Disabled, true);
            assert_eq!(active.border.color, palette.border);
            assert_eq!(focus.border.color, palette.accent);
            assert_eq!(error.border.color, palette.danger);
            assert_eq!(disabled.value, palette.muted);
            assert_eq!(focus.border.width, 2.0);
            assert_eq!(palette.theme().palette().primary, palette.accent);
        }
    }

    #[test]
    fn button_variants_and_states_use_palette() {
        for palette in [Palette::default(), Palette::light()] {
            for variant in [
                Variant::Primary,
                Variant::Secondary,
                Variant::Ghost,
                Variant::Danger,
            ] {
                let active = button_style(palette, variant, button::Status::Active);
                let hovered = button_style(palette, variant, button::Status::Hovered);
                let pressed = button_style(palette, variant, button::Status::Pressed);
                let disabled = button_style(palette, variant, button::Status::Disabled);
                assert_ne!(active, hovered);
                assert_ne!(hovered, pressed);
                assert_ne!(active, disabled);
                assert_eq!(disabled.text_color, palette.muted);
                assert_eq!(active.border.radius, palette.radius.into());
            }
            assert_eq!(
                button_style(palette, Variant::Primary, button::Status::Active).background,
                Some(palette.accent.into())
            );
            assert_eq!(
                button_style(palette, Variant::Danger, button::Status::Active).background,
                Some(palette.danger.into())
            );
        }
    }

    #[test]
    fn renders_new_nodes_without_translating_disabled_actions() {
        let source = r#"{"version":1,"title":"Components","root":{"id":"panel","type":"panel","children":[
            {"id":"badge","type":"badge","label":"Ready"},
            {"id":"divider","type":"divider"},
            {"id":"button","type":"button","label":"Save","action":"save","disabled":true}
        ]}}"#;
        let calls = Cell::new(0);
        for disabled in [true, false] {
            let document = Document::parse(&source.replace("true", &disabled.to_string())).unwrap();
            let _element = render(&document.root, Palette::default(), |_| {
                calls.set(calls.get() + 1)
            });
            assert_eq!(calls.get(), usize::from(!disabled));
        }
    }
}
