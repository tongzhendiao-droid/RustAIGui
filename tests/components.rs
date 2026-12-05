use luma_native::{Bindings, Document, Kind, Node, Palette, Value, iced, render, render_bound};
use std::collections::BTreeSet;

fn bindings() -> Bindings {
    Bindings::new([
        ("notes".into(), Value::Text(String::new())),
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
        ("result".into(), Value::Text(String::new())),
    ])
}

#[test]
fn catalogue_contains_every_public_component_kind() {
    fn visit(node: &Node, kinds: &mut BTreeSet<&'static str>) {
        // Exhaustive matching forces this catalogue contract to be reviewed when Kind grows.
        let name = match &node.kind {
            Kind::Column { children }
            | Kind::Row { children }
            | Kind::Panel { children }
            | Kind::Tabs { children, .. }
            | Kind::Disclosure { children, .. }
            | Kind::Modal { children, .. }
            | Kind::Tooltip { children, .. } => {
                for child in children {
                    visit(child, kinds);
                }
                match &node.kind {
                    Kind::Column { .. } => "column",
                    Kind::Row { .. } => "row",
                    Kind::Tabs { .. } => "tabs",
                    Kind::Modal { .. } => "modal",
                    Kind::Disclosure { .. } => "disclosure",
                    Kind::Tooltip { .. } => "tooltip",
                    _ => "panel",
                }
            }
            Kind::Image { .. } => "image",
            Kind::Svg { .. } => "svg",
            Kind::TextArea { .. } => "text_area",
            Kind::RadioGroup { .. } => "radio_group",
            Kind::Menu { .. } => "menu",
            Kind::Toast { .. } => "toast",
            Kind::Notice { .. } => "notice",
            Kind::Text { .. } => "text",
            Kind::Button { .. } => "button",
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
        kinds.insert(name);
    }
    let document = Document::parse(include_str!("../ui/components.json")).unwrap();
    let mut kinds = BTreeSet::new();
    visit(&document.root, &mut kinds);
    assert_eq!(
        kinds,
        BTreeSet::from([
            "image",
            "svg",
            "text_area",
            "radio_group",
            "menu",
            "toast",
            "modal",
            "tabs",
            "disclosure",
            "tooltip",
            "notice",
            "column",
            "row",
            "panel",
            "text",
            "button",
            "badge",
            "divider",
            "input",
            "checkbox",
            "select",
            "toggle",
            "slider",
            "bound_text",
            "field_error",
        ])
    );
}

#[test]
fn catalogue_renders_with_both_palettes() {
    let document = Document::parse(include_str!("../ui/components.json")).unwrap();
    document
        .validate_actions([
            "create",
            "details",
            "learn",
            "delete",
            "disabled",
            "form.submit",
            "modal.open",
            "toast.show",
        ])
        .unwrap();
    let state = bindings();
    for palette in [Palette::default(), Palette::light()] {
        assert!(render_bound(&document, &state, palette, |event| event).is_ok());
    }
}

#[test]
fn documented_json_remains_valid() {
    let guide = include_str!("../docs/ai-guide.md");
    let json = guide
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let document = Document::parse(json).unwrap();
    document.validate_actions(["project.save"]).unwrap();
}

#[test]
fn existing_documents_remain_compatible() {
    let document = Document::parse(include_str!("../ui/showcase.json")).unwrap();
    document.validate_actions(["increment", "reset"]).unwrap();
    let _: iced::Element<'_, String> = render(&document.root, Palette::default(), |action| action);
}
