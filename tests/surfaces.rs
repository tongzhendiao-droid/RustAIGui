use luma_native::{Document, Elevation, Palette, Surface, render};

fn document(style: &str) -> String {
    format!(
        r#"{{"version":1,"title":"Surface","root":{{"id":"card","type":"panel","style":{style},"children":[]}}}}"#
    )
}

#[test]
fn defaults_keep_existing_panels_flat() {
    let doc = Document::parse(&document("{}")).unwrap();
    assert_eq!(doc.root.style.surface, Surface::Flat);
    assert_eq!(doc.root.style.radius, None);
    assert_eq!(doc.root.style.shadow, Elevation::Auto);
    assert_eq!(doc.root.style.inset, 16);
}

#[test]
fn surface_protocol_roundtrips_and_renders() {
    for surface in ["flat", "raised", "accent"] {
        for shadow in ["auto", "none", "soft", "strong"] {
            let doc = Document::parse(&document(&format!(
                r#"{{"surface":"{surface}","shadow":"{shadow}","radius":24,"inset":32}}"#
            )))
            .unwrap();
            assert_eq!(
                Document::parse(&serde_json::to_string(&doc).unwrap()).unwrap(),
                doc
            );
            for palette in [Palette::default(), Palette::light()] {
                let _ = render(&doc.root, palette, |action| action);
            }
        }
    }
}

#[test]
fn surface_protocol_rejects_invalid_fields() {
    for style in [
        r#"{"surface":"glass"}"#,
        r#"{"shadow":"huge"}"#,
        r#"{"radius":-1}"#,
        r#"{"radius":1.5}"#,
        r#"{"radius":65536}"#,
        r#"{"inset":-1}"#,
        r#"{"inset":65536}"#,
        r#"{"surface":"flat","blur":10}"#,
    ] {
        assert!(Document::parse(&document(style)).is_err(), "{style}");
    }
}
