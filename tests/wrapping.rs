use luma_native::{Document, Palette, iced, render};

fn source(extra: &str) -> String {
    format!(
        r#"{{"version":1,"title":"Wrap","root":{{"id":"row","type":"row","style":{{"width":"fill","spacing":10,"padding":8{extra}}},"children":[
        {{"id":"a","type":"panel","style":{{"width":{{"fixed":80}},"height":{{"fixed":30}},"inset":0}},"children":[]}},
        {{"id":"b","type":"panel","style":{{"width":{{"fixed":80}},"height":{{"fixed":30}},"inset":0}},"children":[]}},
        {{"id":"c","type":"panel","style":{{"width":{{"fixed":80}},"height":{{"fixed":30}},"inset":0}},"children":[]}}
    ]}}}}"#
    )
}

fn measure(source: &str, width: f32) -> iced_tiny_skia::core::layout::Node {
    use iced_tiny_skia::core::{layout, widget};
    let document = Document::parse(source).unwrap();
    let mut element: iced::Element<'_, String> =
        render(&document.root, Palette::default(), |action| action);
    let mut tree = widget::Tree::new(element.as_widget());
    let renderer = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
        iced::Font::DEFAULT,
        iced::Pixels(16.0),
    ));
    element.as_widget_mut().layout(
        &mut tree,
        &renderer,
        &layout::Limits::new(iced::Size::ZERO, iced::Size::new(width, 500.0)),
    )
}

#[test]
fn narrow_rows_wrap_and_wide_rows_keep_one_line() {
    let source = source(r#", "wrap":true"#);
    let narrow = measure(&source, 200.0);
    let row = &narrow.children()[0];
    assert_eq!(row.bounds().x, 8.0);
    assert_eq!(row.bounds().y, 8.0);
    let children = row.children();
    assert_eq!(children.len(), 3);
    assert_eq!(children[0].bounds().position(), iced::Point::new(0.0, 0.0));
    assert_eq!(children[1].bounds().position(), iced::Point::new(90.0, 0.0));
    assert_eq!(children[2].bounds().position(), iced::Point::new(0.0, 40.0));
    assert_eq!(narrow.size(), iced::Size::new(200.0, 86.0));

    let wide = measure(&source, 300.0);
    let children = wide.children()[0].children();
    for (index, child) in children.iter().enumerate() {
        assert_eq!(
            child.bounds().position(),
            iced::Point::new(index as f32 * 90.0, 0.0)
        );
        assert_eq!(child.size(), iced::Size::new(80.0, 30.0));
    }
    assert_eq!(wide.size(), iced::Size::new(300.0, 46.0));
}

#[test]
fn padding_changes_the_wrap_threshold_and_spacing_sets_both_gaps() {
    let source = source(r#", "wrap":true"#);
    assert_eq!(measure(&source, 276.0).size().height, 46.0);
    assert_eq!(measure(&source, 275.0).size().height, 86.0);
    let tight = source.replace("\"spacing\":10", "\"spacing\":0");
    let layout = measure(&tight, 176.0);
    let children = layout.children()[0].children();
    assert_eq!(children[1].bounds().x, 80.0);
    assert_eq!(children[2].bounds().y, 30.0);
    assert_eq!(layout.size().height, 76.0);
}

#[test]
fn default_is_the_existing_nonwrapping_row() {
    let omitted = source("");
    let explicit = source(r#", "wrap":false"#);
    assert!(!Document::parse(&omitted).unwrap().root.style.wrap);
    let before = measure(&omitted, 200.0);
    let after = measure(&explicit, 200.0);
    assert_eq!(before.size(), after.size());
    for (left, right) in before.children()[0]
        .children()
        .iter()
        .zip(after.children()[0].children())
    {
        assert_eq!(left.bounds(), right.bounds());
        assert_eq!(left.bounds().y, 0.0);
    }
}

#[test]
fn wrapping_protocol_roundtrips_and_rejects_non_booleans() {
    let document = Document::parse(&source(r#", "wrap":true"#)).unwrap();
    assert!(document.root.style.wrap);
    assert_eq!(
        Document::parse(&serde_json::to_string(&document).unwrap()).unwrap(),
        document
    );
    for value in ["1", "null", "\"true\"", "[]"] {
        assert!(Document::parse(&source(&format!(",\"wrap\":{value}"))).is_err());
    }
}

#[test]
fn wrap_does_not_change_column_layout() {
    let original = source("").replacen("\"type\":\"row\"", "\"type\":\"column\"", 1);
    let wrapped = source(r#", "wrap":true"#).replacen("\"type\":\"row\"", "\"type\":\"column\"", 1);
    let before = measure(&original, 200.0);
    let after = measure(&wrapped, 200.0);
    assert_eq!(before.size(), after.size());
    for (left, right) in before.children()[0]
        .children()
        .iter()
        .zip(after.children()[0].children())
    {
        assert_eq!(left.bounds(), right.bounds());
    }
}
