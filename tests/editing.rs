use luma_native::{Bindings, Document, Kind, Node, Value};

fn document() -> Document {
    Document::parse(
        r#"{"version":1,"title":"Editing","root":{"id":"root","type":"column","children":[
      {"id":"heading","type":"text","value":"Original"},
      {"id":"tabs","type":"tabs","binding":"tab","labels":["One","Two"],"children":[
        {"id":"one","type":"panel","children":[]},
        {"id":"two","type":"disclosure","binding":"open","label":"Details","children":[
          {"id":"tip","type":"tooltip","tip":"Help","children":[
            {"id":"save","type":"button","label":"Save","action":"save"}
          ]}
        ]}
      ]}
    ]}}"#,
    )
    .unwrap()
}

fn state() -> Bindings {
    Bindings::new([
        ("tab".into(), Value::Text("one".into())),
        ("open".into(), Value::Bool(false)),
        ("payload".into(), Value::Text("x".repeat(1024 * 1024))),
    ])
}

fn node(id: &str, kind: Kind) -> Node {
    Node {
        id: id.into(),
        style: Default::default(),
        kind,
    }
}

#[test]
fn finds_and_replaces_hidden_nodes_without_changing_state() {
    let mut doc = document();
    let state = state();
    let before = state.clone();
    let Some(Value::Text(payload)) = state.get("payload") else {
        panic!()
    };
    let allocation = payload.as_ptr();
    assert!(doc.find_node("save").is_some());
    assert!(doc.find_node("SAVE").is_none());
    let replacement = node(
        "save",
        Kind::Button {
            label: "Save changes".into(),
            action: "save".into(),
            disabled: false,
        },
    );
    doc.replace_node("save", replacement.clone(), ["save"], &state)
        .unwrap();
    assert_eq!(doc.find_node("save"), Some(&replacement));
    assert_eq!(state, before);
    let Some(Value::Text(payload)) = state.get("payload") else {
        panic!()
    };
    assert_eq!(payload.as_ptr(), allocation);
}

#[test]
fn replaces_root_but_never_renames_or_creates_target() {
    let mut doc = document();
    let state = state();
    for id in ["missing", "root"] {
        let before = doc.clone();
        let replacement = node(if id == "root" { "renamed" } else { id }, Kind::Divider);
        assert!(doc.replace_node(id, replacement, ["save"], &state).is_err());
        assert_eq!(doc, before);
    }
    let replacement = node(
        "root",
        Kind::Text {
            value: "New root".into(),
        },
    );
    doc.replace_node("root", replacement.clone(), std::iter::empty(), &state)
        .unwrap();
    assert_eq!(doc.root, replacement);
    assert!(doc.find_node("save").is_none());
}

#[test]
fn invalid_candidates_are_atomic_and_never_grant_capabilities() {
    let mut doc = document();
    let state = state();
    let original = doc.clone();
    let state_before = state.clone();
    let candidates = [
        node(
            "heading",
            Kind::Column {
                children: vec![node("save", Kind::Divider)],
            },
        ),
        node(
            "heading",
            Kind::Input {
                binding: "missing".into(),
                placeholder: String::new(),
                disabled: false,
                required: None,
            },
        ),
        node(
            "heading",
            Kind::Checkbox {
                binding: "tab".into(),
                label: "Mismatch".into(),
                disabled: false,
                required: None,
            },
        ),
        node(
            "heading",
            Kind::Button {
                label: "Execute".into(),
                action: "shell".into(),
                disabled: false,
            },
        ),
        node(
            "heading",
            Kind::Tooltip {
                tip: "Help".into(),
                children: vec![],
            },
        ),
        node(
            "heading",
            Kind::Tabs {
                binding: "tab".into(),
                labels: vec!["Extra".into()],
                children: vec![],
                disabled: false,
            },
        ),
    ];
    for candidate in candidates {
        assert!(
            doc.replace_node("heading", candidate, ["save"], &state)
                .is_err()
        );
        assert_eq!(doc, original);
        assert_eq!(state, state_before);
    }
    // Allowed actions are supplied by the host on every edit, including references
    // in unrelated hidden branches. Omitting an existing action rejects the edit.
    assert!(
        doc.replace_node(
            "heading",
            node("heading", Kind::Divider),
            std::iter::empty(),
            &state
        )
        .is_err()
    );
    assert_eq!(doc, original);
}

#[test]
fn tabs_and_tooltip_constraints_are_checked_after_subtree_replacement() {
    let mut doc = document();
    let state = state();
    let before = doc.clone();
    let invalid_tabs = node(
        "tabs",
        Kind::Tabs {
            binding: "tab".into(),
            labels: vec!["Other".into()],
            children: vec![node("other", Kind::Divider)],
            disabled: false,
        },
    );
    assert!(
        doc.replace_node("tabs", invalid_tabs, ["save"], &state)
            .is_err()
    );
    assert_eq!(doc, before);
    let invalid_tip = node(
        "tip",
        Kind::Tooltip {
            tip: "Help".into(),
            children: vec![node("first", Kind::Divider), node("second", Kind::Divider)],
        },
    );
    assert!(
        doc.replace_node("tip", invalid_tip, ["save"], &state)
            .is_err()
    );
    assert_eq!(doc, before);
    doc.replace_node(
        "tip",
        node(
            "tip",
            Kind::Tooltip {
                tip: "Updated help".into(),
                children: vec![node("inside", Kind::Divider)],
            },
        ),
        std::iter::empty(),
        &state,
    )
    .unwrap();
    assert!(doc.find_node("inside").is_some());
}

#[test]
fn full_structure_is_rechecked_even_outside_the_edited_subtree() {
    let mut doc = document();
    doc.version = 99;
    let before = doc.clone();
    assert!(
        doc.replace_node(
            "heading",
            node("heading", Kind::Divider),
            ["save"],
            &state()
        )
        .is_err()
    );
    assert_eq!(doc, before);
}
