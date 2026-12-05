use luma_native::{Document, Kind, Node, Style, component_contract};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn nodes(node: &Node, types: &mut BTreeSet<String>) {
    let encoded = serde_json::to_value(node).unwrap();
    types.insert(encoded["type"].as_str().unwrap().into());
    match &node.kind {
        Kind::Column { children }
        | Kind::Row { children }
        | Kind::Panel { children }
        | Kind::Tabs { children, .. }
        | Kind::Disclosure { children, .. }
        | Kind::Tooltip { children, .. }
        | Kind::Modal { children, .. } => {
            for child in children {
                nodes(child, types);
            }
        }
        Kind::Image { .. }
        | Kind::Svg { .. }
        | Kind::TextArea { .. }
        | Kind::RadioGroup { .. }
        | Kind::Menu { .. }
        | Kind::Toast { .. }
        | Kind::Notice { .. }
        | Kind::Text { .. }
        | Kind::Badge { .. }
        | Kind::Divider
        | Kind::Input { .. }
        | Kind::Checkbox { .. }
        | Kind::Select { .. }
        | Kind::Toggle { .. }
        | Kind::Slider { .. }
        | Kind::BoundText { .. }
        | Kind::FieldError { .. }
        | Kind::Button { .. } => {}
    }
}

#[test]
fn generated_contract_covers_every_kind_and_parser_accepts_catalogue() {
    let source = include_str!("../ui/components.json");
    let document = Document::parse_detailed(source).unwrap();
    assert_eq!(document, Document::parse(source).unwrap());
    let mut found = BTreeSet::new();
    nodes(&document.root, &mut found);
    let advertised: BTreeSet<String> = component_contract()["x-component-kinds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().into())
        .collect();
    assert_eq!(found, advertised);
    assert_eq!(advertised.len(), 25);
    assert!(std::ptr::eq(component_contract(), component_contract()));
}

#[test]
fn every_component_rejects_unknown_fields_without_flatten_false_positives() {
    let source: Value = serde_json::from_str(include_str!("../ui/components.json")).unwrap();
    fn walk(root: &Value, current: &Value, pointer: &str, seen: &mut BTreeSet<String>) {
        if let Some(kind) = current.get("type").and_then(Value::as_str) {
            seen.insert(kind.into());
            let mut changed = root.clone();
            changed
                .pointer_mut(pointer)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .insert("unknown_field".into(), json!(1));
            let text = changed.to_string();
            assert!(Document::parse(&text).is_err());
            let error = Document::parse_detailed(&text).unwrap_err();
            assert_eq!(error.pointer, format!("{pointer}/unknown_field"));
            assert_eq!(error.node_id.as_deref(), current["id"].as_str());
        }
        if let Some(children) = current.get("children").and_then(Value::as_array) {
            for (index, child) in children.iter().enumerate() {
                walk(root, child, &format!("{pointer}/children/{index}"), seen);
            }
        }
    }
    let mut seen = BTreeSet::new();
    walk(&source, &source["root"], "/root", &mut seen);
    assert_eq!(seen.len(), 25);
}

#[test]
fn defaults_come_from_actual_style_and_optional_fields() {
    let defaults = serde_json::to_value(Style::default()).unwrap();
    for (field, value) in defaults.as_object().unwrap() {
        assert_eq!(
            &component_contract()["$defs"]["Style"]["properties"][field]["default"],
            value
        );
    }
    for variant in component_contract()["$defs"]["Node"]["oneOf"]
        .as_array()
        .unwrap()
    {
        assert_eq!(variant["additionalProperties"], false);
        if variant["properties"].get("disabled").is_some() {
            assert_eq!(variant["properties"]["disabled"]["default"], false);
            assert!(
                !variant["required"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("disabled"))
            );
        }
    }
    let doc = Document::parse_detailed(
        r#"{"version":1,"title":"A","root":{"id":"a","type":"input","binding":"a"}}"#,
    )
    .unwrap();
    assert_eq!(doc.root.style, Style::default());
}

#[test]
fn structural_errors_have_field_pointer_and_node_id() {
    let base = json!({"version":1,"title":"A","root":{"id":"root","type":"column","children":[{"id":"field","type":"input","binding":"name"}]}});
    for (key, value, path) in [
        ("disabled", json!("yes"), "/root/children/0/disabled"),
        ("typo", json!(true), "/root/children/0/typo"),
        ("binding", json!(12), "/root/children/0/binding"),
        ("type", json!("invented"), "/root/children/0/type"),
    ] {
        let mut source = base.clone();
        source["root"]["children"][0][key] = value;
        let error = Document::parse_detailed(&source.to_string()).unwrap_err();
        assert_eq!(error.pointer, path);
        assert_eq!(error.node_id.as_deref(), Some("field"));
        assert!(Document::parse(&source.to_string()).is_err());
    }
    let mut source = base;
    source["root"]["children"][0]
        .as_object_mut()
        .unwrap()
        .remove("binding");
    assert_eq!(
        Document::parse_detailed(&source.to_string())
            .unwrap_err()
            .pointer,
        "/root/children/0/binding"
    );
}

#[test]
fn detailed_parser_preserves_strict_boundaries_and_semantic_checks() {
    for style in [
        json!({"padding":-1}),
        json!({"padding":65536}),
        json!({"padding":1.2}),
        json!({"role":"invalid"}),
        json!({"width":{"fill_portion":0}}),
        json!({"min_width":200,"max_width":100}),
        json!({"unknown":1}),
    ] {
        let source = json!({"version":1,"title":"A","root":{"id":"a","type":"text","value":"x","style":style}}).to_string();
        assert!(Document::parse(&source).is_err());
        assert!(Document::parse_detailed(&source).is_err());
    }
    for value in [0, 65535] {
        let source = json!({"version":1,"title":"A","root":{"id":"a","type":"text","value":"x","style":{"padding":value}}}).to_string();
        assert_eq!(
            Document::parse(&source).unwrap(),
            Document::parse_detailed(&source).unwrap()
        );
    }
    for source in [
        "broken",
        r#"{"version":1,"title":"A","extra":1,"root":{"id":"a","type":"divider"}}"#,
        r#"{"version":1,"title":"A","root":{"id":"a","type":"column","children":[{"id":"a","type":"divider"}]}}"#,
    ] {
        assert!(Document::parse_detailed(source).is_err());
    }
    let error = Document::parse_detailed("broken").unwrap_err();
    assert_eq!(error.phase, "syntax");
    let _: Value = serde_json::to_value(error).unwrap();
}
