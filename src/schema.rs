use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub version: u32,
    pub title: String,
    pub root: Node,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    #[serde(default)]
    pub style: Style,
    #[serde(flatten)]
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Style {
    pub spacing: u16,
    /// Native row wrapping; ignored by other node kinds.
    pub wrap: bool,
    pub padding: u16,
    pub role: Role,
    pub variant: Variant,
    pub width: Width,
    pub height: Width,
    /// Optional outer bounds in logical pixels; parent limits take precedence.
    pub min_width: Option<u16>,
    pub max_width: Option<u16>,
    pub min_height: Option<u16>,
    pub max_height: Option<u16>,
    pub align: Align,
    pub surface: Surface,
    pub radius: Option<u16>,
    pub shadow: Elevation,
    pub inset: u16,
}

// A derived Default would give spacing 0 rather than the protocol's 16.
impl Default for Style {
    fn default() -> Self {
        Self {
            spacing: 16,
            wrap: false,
            padding: 0,
            role: Role::Body,
            variant: Variant::Primary,
            width: Width::Shrink,
            height: Width::Shrink,
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            align: Align::Start,
            surface: Surface::Flat,
            radius: None,
            shadow: Elevation::Auto,
            inset: 16,
        }
    }
}

impl Style {
    fn validate_dimensions(&self) -> Result<(), String> {
        for (axis, length, min, max) in [
            ("width", self.width, self.min_width, self.max_width),
            ("height", self.height, self.min_height, self.max_height),
        ] {
            if matches!(length, Width::FillPortion(0)) {
                return Err(format!("{axis} fill_portion must be positive"));
            }
            if let (Some(min), Some(max)) = (min, max)
                && min > max
            {
                return Err(format!("min_{axis} must not exceed max_{axis}"));
            }
            if let Width::Fixed(value) = length
                && (min.is_some_and(|min| value < min) || max.is_some_and(|max| value > max))
            {
                return Err(format!("fixed {axis} must be within its min/max bounds"));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    #[default]
    Flat,
    Raised,
    Accent,
}

/// Panel shadow preset; Auto follows the surface treatment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Elevation {
    #[default]
    Auto,
    None,
    Soft,
    Strong,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    #[default]
    Body,
    Heading,
    Caption,
    Accent,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Variant {
    #[default]
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Width {
    #[default]
    Shrink,
    Fill,
    Fixed(u16),
    /// Positive relative share of remaining space along the parent axis.
    FillPortion(u16),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    Image {
        asset: String,
        alt: String,
    },
    Svg {
        asset: String,
        alt: String,
    },
    TextArea {
        binding: String,
        #[serde(default)]
        placeholder: String,
        #[serde(default)]
        disabled: bool,
    },
    RadioGroup {
        binding: String,
        options: Vec<String>,
        #[serde(default)]
        disabled: bool,
    },
    Menu {
        label: String,
        labels: Vec<String>,
        actions: Vec<String>,
        #[serde(default)]
        disabled: bool,
    },
    Toast {
        binding: String,
        title: String,
        value: String,
    },
    Modal {
        binding: String,
        title: String,
        focus: String,
        restore_focus: String,
        children: Vec<Node>,
    },
    /// Text binding selects a child ID; labels follow children order.
    Tabs {
        binding: String,
        labels: Vec<String>,
        children: Vec<Node>,
        #[serde(default)]
        disabled: bool,
    },
    /// Bool binding controls expansion; hidden children retain their state.
    Disclosure {
        binding: String,
        label: String,
        children: Vec<Node>,
        #[serde(default)]
        disabled: bool,
    },
    /// Exactly one child, with a descriptive hover tooltip above it.
    Tooltip {
        tip: String,
        children: Vec<Node>,
    },
    /// Persistent inline notice, not an operating-system notification.
    Notice {
        title: String,
        value: String,
    },
    Column {
        children: Vec<Node>,
    },
    Row {
        children: Vec<Node>,
    },
    Text {
        value: String,
    },
    Panel {
        children: Vec<Node>,
    },
    Badge {
        label: String,
    },
    Divider,
    Input {
        binding: String,
        #[serde(default)]
        placeholder: String,
        #[serde(default)]
        disabled: bool,
        #[serde(default)]
        required: Option<String>,
    },
    Checkbox {
        binding: String,
        label: String,
        #[serde(default)]
        disabled: bool,
        #[serde(default)]
        required: Option<String>,
    },
    Select {
        binding: String,
        options: Vec<String>,
        #[serde(default)]
        placeholder: String,
        #[serde(default)]
        disabled: bool,
        #[serde(default)]
        required: Option<String>,
    },
    Toggle {
        binding: String,
        label: String,
        #[serde(default)]
        disabled: bool,
        #[serde(default)]
        required: Option<String>,
    },
    Slider {
        binding: String,
        min: i32,
        max: i32,
        step: i32,
        #[serde(default)]
        disabled: bool,
    },
    BoundText {
        binding: String,
    },
    FieldError {
        binding: String,
    },
    Button {
        label: String,
        action: String,
        #[serde(default)]
        disabled: bool,
    },
}

pub(crate) fn validate_slider_range(min: i32, max: i32, step: i32) -> Result<(), String> {
    let span = i64::from(max) - i64::from(min);
    if span <= 0 || step <= 0 || span % i64::from(step) != 0 {
        return Err("slider requires min < max, positive step and aligned endpoints".into());
    }
    Ok(())
}

impl Document {
    /// Parse and validate a GUI document. IDs are case-sensitive and global.
    pub fn parse(source: &str) -> Result<Self, String> {
        // Keep the original objects to reject extra fields reliably: serde's
        // deny_unknown_fields is not supported together with flatten.
        let value: serde_json::Value =
            serde_json::from_str(source).map_err(|error| error.to_string())?;
        let document: Self =
            serde_json::from_value(value.clone()).map_err(|error| error.to_string())?;
        if document.version != 1 {
            return Err(format!(
                "unsupported document version {} (expected 1)",
                document.version
            ));
        }
        document
            .root
            .validate(&value["root"], &mut HashSet::new())?;
        for node in crate::runtime::all_nodes(&document.root) {
            if let Kind::Modal {
                focus,
                restore_focus,
                children,
                ..
            } = &node.kind
            {
                let focusable = |node: &&Node| {
                    matches!(
                        node.kind,
                        Kind::Input {
                            disabled: false,
                            ..
                        } | Kind::TextArea {
                            disabled: false,
                            ..
                        }
                    )
                };
                let inside: Vec<_> = children
                    .iter()
                    .flat_map(crate::runtime::all_nodes)
                    .collect();
                if !inside
                    .iter()
                    .any(|node| node.id == *focus && focusable(node))
                {
                    return Err(format!(
                        "modal {} focus must target an enabled input inside dialog",
                        node.id
                    ));
                }
                if inside
                    .iter()
                    .any(|node| matches!(node.kind, Kind::Modal { .. }))
                {
                    return Err("nested modals are not supported".into());
                }
                let outside = crate::runtime::all_nodes(&document.root);
                if !outside.iter().any(|node| {
                    node.id == *restore_focus
                        && focusable(node)
                        && !inside.iter().any(|child| child.id == node.id)
                }) {
                    return Err(format!(
                        "modal {} restore_focus must target an enabled input outside dialog",
                        node.id
                    ));
                }
            }
        }
        Ok(document)
    }

    /// Check that every button action is registered (exact, case-sensitive names).
    pub fn validate_actions<'a>(
        &self,
        actions: impl IntoIterator<Item = &'a str>,
    ) -> Result<(), String> {
        self.root.validate_actions(&actions.into_iter().collect())
    }

    /// Produce a deterministic, two-space-indented tree, including every ID.
    pub fn inspect(&self) -> String {
        let mut output = format!("Document {:?}\n", self.title);
        self.root.inspect_into(0, &mut output);
        output
    }
}

impl Node {
    fn validate(
        &self,
        source: &serde_json::Value,
        ids: &mut HashSet<String>,
    ) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("node ID must not be empty or whitespace-only".into());
        }
        if !ids.insert(self.id.clone()) {
            return Err(format!("duplicate node ID {:?}", self.id));
        }
        self.style
            .validate_dimensions()
            .map_err(|error| format!("{error} on node {:?}", self.id))?;
        let fields: &[&str] = match &self.kind {
            Kind::Image { .. } | Kind::Svg { .. } => &["id", "type", "style", "asset", "alt"],
            Kind::TextArea { .. } => &["id", "type", "style", "binding", "placeholder", "disabled"],
            Kind::RadioGroup { .. } => &["id", "type", "style", "binding", "options", "disabled"],
            Kind::Menu { .. } => &[
                "id", "type", "style", "label", "labels", "actions", "disabled",
            ],
            Kind::Toast { .. } => &["id", "type", "style", "binding", "title", "value"],
            Kind::Modal { .. } => &[
                "id",
                "type",
                "style",
                "binding",
                "title",
                "focus",
                "restore_focus",
                "children",
            ],
            Kind::Column { .. } | Kind::Row { .. } | Kind::Panel { .. } => {
                &["id", "type", "style", "children"]
            }
            Kind::Tabs { .. } => &[
                "id", "type", "style", "binding", "labels", "children", "disabled",
            ],
            Kind::Disclosure { .. } => &[
                "id", "type", "style", "binding", "label", "children", "disabled",
            ],
            Kind::Tooltip { .. } => &["id", "type", "style", "tip", "children"],
            Kind::Notice { .. } => &["id", "type", "style", "title", "value"],
            Kind::Text { .. } => &["id", "type", "style", "value"],
            Kind::Button { .. } => &["id", "type", "style", "label", "action", "disabled"],
            Kind::Badge { .. } => &["id", "type", "style", "label"],
            Kind::Divider => &["id", "type", "style"],
            Kind::Slider { .. } => &[
                "id", "type", "style", "binding", "min", "max", "step", "disabled",
            ],
            Kind::Input { .. } => &[
                "id",
                "type",
                "style",
                "binding",
                "placeholder",
                "disabled",
                "required",
            ],
            Kind::Select { .. } => &[
                "id",
                "type",
                "style",
                "binding",
                "options",
                "placeholder",
                "disabled",
                "required",
            ],
            Kind::Checkbox { .. } | Kind::Toggle { .. } => &[
                "id", "type", "style", "binding", "label", "disabled", "required",
            ],
            Kind::BoundText { .. } | Kind::FieldError { .. } => &["id", "type", "style", "binding"],
        };
        // Successful typed deserialization guarantees this is an object.
        if let Some(object) = source.as_object() {
            for key in object.keys() {
                if !fields.contains(&key.as_str()) {
                    return Err(format!("unknown field {key:?} on node {:?}", self.id));
                }
            }
        }
        match &self.kind {
            Kind::TextArea { binding, .. }
            | Kind::RadioGroup { binding, .. }
            | Kind::Toast { binding, .. }
            | Kind::Modal { binding, .. }
            | Kind::Tabs { binding, .. }
            | Kind::Disclosure { binding, .. }
            | Kind::Input { binding, .. }
            | Kind::Checkbox { binding, .. }
            | Kind::Select { binding, .. }
            | Kind::Toggle { binding, .. }
            | Kind::Slider { binding, .. }
            | Kind::BoundText { binding }
            | Kind::FieldError { binding }
                if binding.trim().is_empty() =>
            {
                return Err(format!("empty binding on node {:?}", self.id));
            }
            Kind::Input {
                required: Some(message),
                ..
            }
            | Kind::Checkbox {
                required: Some(message),
                ..
            }
            | Kind::Select {
                required: Some(message),
                ..
            }
            | Kind::Toggle {
                required: Some(message),
                ..
            } if message.trim().is_empty() => {
                return Err(format!("empty required message on node {:?}", self.id));
            }
            Kind::Column { children }
            | Kind::Row { children }
            | Kind::Panel { children }
            | Kind::Tabs { children, .. }
            | Kind::Disclosure { children, .. }
            | Kind::Modal { children, .. }
            | Kind::Tooltip { children, .. } => {
                for (index, child) in children.iter().enumerate() {
                    child.validate(&source["children"][index], ids)?;
                }
            }
            Kind::Button { action, .. } if action.trim().is_empty() => {
                return Err(format!("invalid action {action:?} on node {:?}", self.id));
            }
            _ => {}
        }
        match &self.kind {
            Kind::Tabs {
                labels, children, ..
            } if children.is_empty()
                || labels.len() != children.len()
                || labels.iter().any(|label| label.trim().is_empty()) =>
            {
                return Err(format!(
                    "tabs require nonempty children and one nonempty label per child on node {:?}",
                    self.id
                ));
            }
            Kind::Tooltip { tip, children } if tip.trim().is_empty() || children.len() != 1 => {
                return Err(format!(
                    "tooltip requires a nonempty tip and exactly one child on node {:?}",
                    self.id
                ));
            }
            Kind::Disclosure { label, .. } if label.trim().is_empty() => {
                return Err(format!("empty disclosure label on node {:?}", self.id));
            }
            Kind::Notice { title, value } if title.trim().is_empty() || value.trim().is_empty() => {
                return Err(format!(
                    "notice requires title and value on node {:?}",
                    self.id
                ));
            }
            _ => {}
        }
        if let Kind::Slider { min, max, step, .. } = &self.kind {
            validate_slider_range(*min, *max, *step)
                .map_err(|error| format!("{error} on node {:?}", self.id))?;
        }
        if let Kind::Select { options, .. } | Kind::RadioGroup { options, .. } = &self.kind {
            let mut unique = HashSet::new();
            if options.is_empty()
                || options
                    .iter()
                    .any(|option| option.trim().is_empty() || !unique.insert(option))
            {
                return Err(format!(
                    "select options must be nonempty and unique on node {:?}",
                    self.id
                ));
            }
        }
        match &self.kind {
            Kind::Image { asset, alt } | Kind::Svg { asset, alt }
                if asset.trim().is_empty() || alt.trim().is_empty() =>
            {
                return Err(format!("asset and alt required on {}", self.id));
            }
            Kind::Menu {
                label,
                labels,
                actions,
                ..
            } if label.trim().is_empty()
                || labels.is_empty()
                || labels.len() != actions.len()
                || labels.iter().collect::<HashSet<_>>().len() != labels.len()
                || labels.iter().chain(actions).any(|s| s.trim().is_empty()) =>
            {
                return Err(format!("invalid menu on {}", self.id));
            }
            Kind::Toast { title, value, .. }
                if title.trim().is_empty() || value.trim().is_empty() =>
            {
                return Err(format!("invalid toast on {}", self.id));
            }
            Kind::Modal {
                title,
                focus,
                restore_focus,
                children,
                ..
            } if title.trim().is_empty()
                || focus.trim().is_empty()
                || restore_focus.trim().is_empty()
                || children.is_empty() =>
            {
                return Err(format!("invalid modal on {}", self.id));
            }
            _ => {}
        }
        Ok(())
    }

    fn validate_actions(&self, actions: &HashSet<&str>) -> Result<(), String> {
        match &self.kind {
            Kind::Menu {
                actions: requested, ..
            } => {
                for action in requested {
                    if !actions.contains(action.as_str()) {
                        return Err(format!("unregistered action {action:?} on {}", self.id));
                    }
                }
            }
            Kind::Column { children }
            | Kind::Row { children }
            | Kind::Panel { children }
            | Kind::Tabs { children, .. }
            | Kind::Disclosure { children, .. }
            | Kind::Modal { children, .. }
            | Kind::Tooltip { children, .. } => {
                for child in children {
                    child.validate_actions(actions)?;
                }
            }
            Kind::Button { action, .. } if !actions.contains(action.as_str()) => {
                return Err(format!(
                    "unregistered action {action:?} on node {:?}",
                    self.id
                ));
            }
            _ => {}
        }
        Ok(())
    }

    fn inspect_into(&self, depth: usize, output: &mut String) {
        let name = match &self.kind {
            Kind::Image { .. } => "image",
            Kind::Svg { .. } => "svg",
            Kind::TextArea { .. } => "text_area",
            Kind::RadioGroup { .. } => "radio_group",
            Kind::Menu { .. } => "menu",
            Kind::Toast { .. } => "toast",
            Kind::Modal { .. } => "modal",
            Kind::Tabs { .. } => "tabs",
            Kind::Disclosure { .. } => "disclosure",
            Kind::Tooltip { .. } => "tooltip",
            Kind::Notice { .. } => "notice",
            Kind::Column { .. } => "column",
            Kind::Row { .. } => "row",
            Kind::Text { .. } => "text",
            Kind::Button { .. } => "button",
            Kind::Panel { .. } => "panel",
            Kind::Badge { .. } => "badge",
            Kind::Divider => "divider",
            Kind::Input { .. } => "input",
            Kind::Checkbox { .. } => "checkbox",
            Kind::Select { .. } => "select",
            Kind::Toggle { .. } => "toggle",
            Kind::Slider { .. } => "slider",
            Kind::BoundText { .. } => "bound_text",
            Kind::FieldError { .. } => "field_error",
        };
        // Debug formatting keeps IDs containing newlines on a single tree line.
        let _ = writeln!(output, "{}{} id={:?}", "  ".repeat(depth), name, self.id);
        if let Kind::Column { children }
        | Kind::Row { children }
        | Kind::Panel { children }
        | Kind::Tabs { children, .. }
        | Kind::Disclosure { children, .. }
        | Kind::Modal { children, .. }
        | Kind::Tooltip { children, .. } = &self.kind
        {
            for child in children {
                child.inspect_into(depth + 1, output);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"{
        "version": 1,
        "title": "Counter",
        "root": {"id": "root", "type": "column", "children": [
            {"id": "count", "type": "text", "value": "0"},
            {"id": "controls", "type": "row", "children": [
                {"id": "add", "type": "button", "label": "+", "action": "increment"},
                {"id": "clear", "type": "button", "label": "Reset", "action": "reset"}
            ]}
        ]}
    }"#;

    #[test]
    fn parses_valid_document_and_inspects_tree() {
        let document = Document::parse(VALID).unwrap();
        assert_eq!(document.title, "Counter");
        assert_eq!(
            document.inspect(),
            concat!(
                "Document \"Counter\"\n",
                "column id=\"root\"\n",
                "  text id=\"count\"\n",
                "  row id=\"controls\"\n",
                "    button id=\"add\"\n",
                "    button id=\"clear\"\n",
            )
        );
        let serialized = serde_json::to_string(&document).unwrap();
        assert_eq!(Document::parse(&serialized).unwrap(), document);
    }

    #[test]
    fn rejects_duplicate_ids_across_levels() {
        let error = Document::parse(&VALID.replace("\"add\"", "\"root\"")).unwrap_err();
        assert!(error.contains("duplicate node ID"));
    }

    #[test]
    fn rejects_invalid_action() {
        for action in ["", "   ", "\\t\\n", "\u{2003}"] {
            let error = Document::parse(&VALID.replace("increment", action)).unwrap_err();
            assert!(error.contains("invalid action"));
            assert!(error.contains("add"));
        }
    }

    #[test]
    fn requires_supported_version() {
        assert_eq!(Document::parse(VALID).unwrap().version, 1);
        assert!(
            Document::parse(&VALID.replace("\"version\": 1,", ""))
                .unwrap_err()
                .contains("version")
        );
        for version in ["0", "2", "-1", "1.5", "4294967296", "null", "\"1\""] {
            assert!(
                Document::parse(
                    &VALID.replace("\"version\": 1", &format!("\"version\": {version}"))
                )
                .is_err()
            );
        }
    }

    #[test]
    fn style_defaults_and_partial_overrides() {
        let default = Style {
            spacing: 16,
            wrap: false,
            padding: 0,
            role: Role::Body,
            variant: Variant::Primary,
            width: Width::Shrink,
            height: Width::Shrink,
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            align: Align::Start,
            surface: Surface::Flat,
            radius: None,
            shadow: Elevation::Auto,
            inset: 16,
        };
        assert_eq!(Style::default(), default);
        assert_eq!(Document::parse(VALID).unwrap().root.style, default);
        for (style, expected) in [
            ("{}", default.clone()),
            (
                r#"{"padding":7}"#,
                Style {
                    padding: 7,
                    ..default.clone()
                },
            ),
            (
                r#"{"spacing":0,"padding":65535,"role":"heading"}"#,
                Style {
                    spacing: 0,
                    padding: 65535,
                    role: Role::Heading,
                    ..default.clone()
                },
            ),
            (
                r#"{"role":"caption"}"#,
                Style {
                    role: Role::Caption,
                    ..default.clone()
                },
            ),
            (
                r#"{"role":"accent"}"#,
                Style {
                    role: Role::Accent,
                    ..default.clone()
                },
            ),
            (r#"{"role":"body"}"#, default),
        ] {
            // Exercise style on every node kind, including nested nodes.
            let source = VALID.replace("\"id\":", &format!("\"style\": {style}, \"id\":"));
            let document = Document::parse(&source).unwrap();
            assert_eq!(document.root.style, expected);
            assert_eq!(
                Document::parse(&serde_json::to_string(&document).unwrap()).unwrap(),
                document
            );
        }
    }

    #[test]
    fn rejects_invalid_styles() {
        for style in [
            r#"{"extra":1}"#,
            r#"{"spacing":-1}"#,
            r#"{"padding":-1}"#,
            r#"{"spacing":65536}"#,
            r#"{"padding":65536}"#,
            r#"{"spacing":1.5}"#,
            r#"{"padding":"2"}"#,
            r#"{"role":"Heading"}"#,
            r#"{"role":"unknown"}"#,
            "null",
        ] {
            let source = VALID.replace("\"id\":", &format!("\"style\": {style}, \"id\":"));
            assert!(Document::parse(&source).is_err(), "accepted {style}");
        }
    }

    #[test]
    fn parses_arbitrary_actions_and_validates_registration() {
        for action in [
            "delete",
            "save_document",
            "custom.action/42",
            " with spaces ",
            "保存",
        ] {
            let document = Document::parse(&VALID.replace("increment", action)).unwrap();
            assert_eq!(document.validate_actions([action, "reset"]), Ok(()));
            let error = document.validate_actions(["reset"]).unwrap_err();
            assert!(error.contains("unregistered action"));
            assert!(error.contains("add"));
            let error = document.validate_actions([action]).unwrap_err();
            assert!(error.contains("clear"));
        }
        let document = Document::parse(VALID).unwrap();
        assert!(document.validate_actions(["Increment", "reset"]).is_err());
        assert!(document.validate_actions(std::iter::empty()).is_err());
        assert_eq!(
            document.validate_actions(["increment", "reset", "unused", "reset"]),
            Ok(())
        );
        let document = Document::parse(
            r#"{"version":1,"title":"Empty","root":{"id":"root","type":"text","value":""}}"#,
        )
        .unwrap();
        assert_eq!(document.validate_actions(std::iter::empty()), Ok(()));
    }

    #[test]
    fn component_tree_validation_and_roundtrip() {
        let source = r#"{"version":1,"title":"Components","root":{"id":"panel","type":"panel","children":[
            {"id":"badge","type":"badge","label":"Ready"},
            {"id":"divider","type":"divider"},
            {"id":"button","type":"button","label":"Save","action":"save","disabled":true}
        ]}}"#;
        let document = Document::parse(source).unwrap();
        assert_eq!(
            document.inspect(),
            "Document \"Components\"\npanel id=\"panel\"\n  badge id=\"badge\"\n  divider id=\"divider\"\n  button id=\"button\"\n"
        );
        assert_eq!(document.validate_actions(["save"]), Ok(()));
        assert!(document.validate_actions([]).is_err());
        assert_eq!(
            Document::parse(&serde_json::to_string(&document).unwrap()).unwrap(),
            document
        );
        for invalid in [
            source.replace("\"id\":\"badge\"", "\"id\":\"panel\""),
            source.replace("\"save\"", "\" \""),
            source.replace("\"disabled\":true", "\"disabled\":1"),
            source.replace("\"label\":\"Ready\"", "\"label\":\"Ready\",\"extra\":0"),
            source.replace(
                "\"type\":\"divider\"",
                "\"type\":\"divider\",\"children\":[]",
            ),
            source.replace("\"type\":\"panel\"", "\"type\":\"panel\",\"label\":\"x\""),
        ] {
            assert!(Document::parse(&invalid).is_err(), "accepted {invalid}");
        }
    }

    #[test]
    fn variant_width_and_disabled_defaults() {
        let document = Document::parse(VALID).unwrap();
        let Kind::Column { children } = &document.root.kind else {
            panic!()
        };
        let Kind::Row { children } = &children[1].kind else {
            panic!()
        };
        assert!(matches!(
            children[0].kind,
            Kind::Button {
                disabled: false,
                ..
            }
        ));
        for variant in ["primary", "secondary", "ghost", "danger"] {
            for width in ["shrink", "fill"] {
                let style = format!(r#"{{"variant":"{variant}","width":"{width}"}}"#);
                let source = VALID.replace("\"id\":", &format!("\"style\":{style},\"id\":"));
                let document = Document::parse(&source).unwrap();
                assert_eq!(
                    serde_json::to_value(&document.root.style).unwrap()["variant"],
                    variant
                );
                assert_eq!(
                    serde_json::to_value(&document.root.style).unwrap()["width"],
                    width
                );
                assert_eq!(
                    Document::parse(&serde_json::to_string(&document).unwrap()).unwrap(),
                    document
                );
            }
        }
        for style in [
            r#"{"variant":"Primary"}"#,
            r#"{"variant":"other"}"#,
            r#"{"width":"Fill"}"#,
            r#"{"width":"other"}"#,
            r#"{"width":null}"#,
        ] {
            assert!(
                Document::parse(&VALID.replace("\"id\":", &format!("\"style\":{style},\"id\":")))
                    .is_err()
            );
        }
    }

    #[test]
    fn rejects_unknown_type() {
        let error = Document::parse(&VALID.replace("column", "grid")).unwrap_err();
        assert!(error.contains("unknown variant"));
    }

    #[test]
    fn rejects_empty_ids() {
        for id in ["", "   "] {
            let source = VALID.replace("\"count\"", &format!("{id:?}"));
            assert!(
                Document::parse(&source)
                    .unwrap_err()
                    .contains("must not be empty")
            );
        }
    }

    #[test]
    fn rejects_unknown_fields_at_every_level() {
        for source in [
            VALID.replacen("\"title\":", "\"extra\": true, \"title\":", 1),
            VALID.replacen("\"children\":", "\"extra\": true, \"children\":", 1),
            VALID.replace("\"value\":", "\"extra\": true, \"value\":"),
            VALID.replace("\"action\":", "\"extra\": true, \"action\":"),
        ] {
            assert!(
                Document::parse(&source)
                    .unwrap_err()
                    .contains("unknown field")
            );
        }
    }
}
