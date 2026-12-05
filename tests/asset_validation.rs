use luma_native::{Assets, Document};

#[test]
fn checks_hidden_resources_and_reports_all_failures() {
    let doc = Document::parse(r#"{"version":1,"title":"Resources","root":{"id":"details","type":"disclosure","binding":"open","label":"Details","children":[
        {"id":"photo","type":"image","asset":"missing","alt":"Photo"},
        {"id":"icon","type":"svg","asset":"broken","alt":"Icon"},
        {"id":"wrong","type":"image","asset":"vector","alt":"Wrong type"}
    ]}}"#).unwrap();
    let mut assets = Assets::default();
    assert!(assets.svg("broken", b"invalid").is_err());
    assets
        .svg("vector", include_bytes!("../ui/assets/orbit.svg"))
        .unwrap();
    let errors = assets.validate(&doc).unwrap_err();
    assert_eq!(errors.len(), 3);
    assert!(errors[0].contains("photo"));
    assert!(errors[1].contains("icon"));
    assert!(errors[2].contains("expected image"));
}

#[test]
fn registrations_can_repair_validation_without_mutating_document() {
    let doc = Document::parse(r#"{"version":1,"title":"Resources","root":{"id":"photo","type":"image","asset":"photo","alt":"Photo"}}"#).unwrap();
    let before = doc.clone();
    let mut assets = Assets::default();
    assert!(assets.validate(&doc).is_err());
    assets
        .image("photo", include_bytes!("../ui/assets/gradient.png"))
        .unwrap();
    for _ in 0..10 {
        assets.validate(&doc).unwrap();
    }
    assert_eq!(doc, before);
    assets.remove("photo");
    assert!(assets.validate(&doc).is_err());
}
