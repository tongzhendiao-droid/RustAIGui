use luma_native::{Document, Palette, Width, iced, render};

fn measure(source: &str, parent: iced::Size) -> iced_tiny_skia::core::layout::Node {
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
        &layout::Limits::new(iced::Size::ZERO, parent),
    )
}

#[test]
fn minimums_affect_actual_layout_including_padding() {
    let source = r#"{"version":1,"title":"Minimum","root":{"id":"p","type":"panel","style":{"min_width":200,"min_height":100,"padding":10},"children":[]}}"#;
    assert_eq!(
        measure(source, iced::Size::new(500.0, 500.0)).size(),
        iced::Size::new(200.0, 100.0)
    );
    assert_eq!(
        measure(source, iced::Size::new(50.0, 50.0)).size(),
        iced::Size::new(50.0, 50.0)
    );
}

#[test]
fn actual_bounds_respect_padding_maximums_and_parent_limits() {
    for (style, expected) in [
        (r#"{"min_width":200,"padding":10}"#, (200.0, 52.0)),
        (r#"{"min_height":100,"padding":10}"#, (52.0, 100.0)),
        (
            r#"{"min_width":20,"min_height":20,"padding":10}"#,
            (52.0, 52.0),
        ),
        (
            r#"{"width":"fill","height":"fill","min_width":200,"max_width":240,"min_height":100,"max_height":120,"padding":10}"#,
            (240.0, 120.0),
        ),
        (
            r#"{"width":{"fixed":220},"height":{"fixed":110},"min_width":200,"max_width":240,"min_height":100,"max_height":120,"padding":10}"#,
            (220.0, 110.0),
        ),
        (
            r#"{"min_width":0,"max_width":0,"min_height":0,"max_height":0}"#,
            (0.0, 0.0),
        ),
    ] {
        let source = format!(
            r#"{{"version":1,"title":"Bounds","root":{{"id":"p","type":"panel","style":{style},"children":[]}}}}"#
        );
        assert_eq!(
            measure(&source, iced::Size::new(500.0, 500.0)).size(),
            iced::Size::new(expected.0, expected.1),
            "{style}"
        );
        let constrained = measure(&source, iced::Size::new(40.0, 30.0)).size();
        assert!(
            constrained.width <= 40.0 && constrained.height <= 30.0,
            "{style}: {constrained:?}"
        );
    }
}

#[test]
fn actual_sibling_layout_distributes_fill_portions_on_both_axes() {
    for (kind, axis, cross) in [("row", "width", "height"), ("column", "height", "width")] {
        let source = format!(
            r#"{{"version":1,"title":"Portions","root":{{"id":"root","type":"{kind}","style":{{"width":"fill","height":"fill","spacing":0}},"children":[
            {{"id":"a","type":"panel","style":{{"{axis}":{{"fill_portion":1}},"{cross}":"fill","min_{axis}":60,"max_{axis}":500,"padding":10}},"children":[]}},
            {{"id":"b","type":"panel","style":{{"{axis}":{{"fill_portion":2}},"{cross}":"fill","min_{axis}":60,"max_{axis}":500,"padding":10}},"children":[]}}
        ]}}}}"#
        );
        let layout = measure(&source, iced::Size::new(600.0, 600.0));
        let children = layout.children()[0].children();
        assert_eq!(children.len(), 2);
        let extent = |node: &iced_tiny_skia::core::layout::Node| {
            if axis == "width" {
                node.size().width
            } else {
                node.size().height
            }
        };
        assert_eq!(extent(&children[0]), 200.0, "{kind}");
        assert_eq!(extent(&children[1]), 400.0, "{kind}");
        let start = if axis == "width" {
            children[1].bounds().x
        } else {
            children[1].bounds().y
        };
        assert_eq!(start, 200.0, "{kind}");
    }
}

fn document(style: &str) -> String {
    format!(
        r#"{{"version":1,"title":"Layout","root":{{"id":"content","type":"column","style":{style},"children":[]}}}}"#
    )
}

#[test]
fn bounds_and_fill_portions_roundtrip() {
    let source = document(
        r#"{"width":{"fill_portion":2},"height":{"fill_portion":3},"min_width":120,"max_width":640,"min_height":40,"max_height":480}"#,
    );
    let doc = Document::parse(&source).unwrap();
    assert_eq!(doc.root.style.width, Width::FillPortion(2));
    assert_eq!(doc.root.style.height, Width::FillPortion(3));
    assert_eq!(doc.root.style.min_width, Some(120));
    assert_eq!(doc.root.style.max_height, Some(480));
    assert_eq!(
        Document::parse(&serde_json::to_string(&doc).unwrap()).unwrap(),
        doc
    );
    for palette in [Palette::default(), Palette::light()] {
        let _: iced::Element<'_, String> = render(&doc.root, palette, |action| action);
    }
}

#[test]
fn contradictory_dimensions_are_rejected_with_node_context() {
    for style in [
        r#"{"width":{"fill_portion":0}}"#,
        r#"{"height":{"fill_portion":0}}"#,
        r#"{"min_width":80,"max_width":40}"#,
        r#"{"min_height":80,"max_height":40}"#,
        r#"{"width":{"fixed":40},"min_width":80}"#,
        r#"{"width":{"fixed":80},"max_width":40}"#,
        r#"{"height":{"fixed":40},"min_height":80}"#,
        r#"{"height":{"fixed":80},"max_height":40}"#,
    ] {
        let error = Document::parse(&document(style)).unwrap_err();
        assert!(error.contains("content"), "{error}");
    }
}

#[test]
fn invalid_numeric_fields_are_rejected() {
    for style in [
        r#"{"width":{"fill_portion":-1}}"#,
        r#"{"width":{"fill_portion":65536}}"#,
        r#"{"width":{"fill_portion":1.5}}"#,
        r#"{"min_width":-1}"#,
        r#"{"max_height":65536}"#,
        r#"{"min_height":1.5}"#,
        r#"{"max_width":"640"}"#,
    ] {
        assert!(Document::parse(&document(style)).is_err(), "{style}");
    }
}

#[test]
fn equal_bounds_and_zero_sizes_are_valid() {
    for style in [
        r#"{"width":{"fixed":40},"min_width":40,"max_width":40}"#,
        r#"{"height":{"fixed":40},"min_height":40,"max_height":40}"#,
        r#"{"min_width":0,"max_width":0,"min_height":0,"max_height":0}"#,
        r#"{"width":{"fill_portion":65535},"max_width":640}"#,
    ] {
        let doc = Document::parse(&document(style)).unwrap();
        let _: iced::Element<'_, String> = render(&doc.root, Palette::default(), |action| action);
    }
}

#[test]
fn old_documents_keep_unbounded_defaults() {
    for source in [
        include_str!("../ui/showcase.json"),
        include_str!("../ui/form.json"),
        include_str!("../ui/preferences.json"),
    ] {
        let doc = Document::parse(source).unwrap();
        assert_eq!(doc.root.style.min_width, None);
        assert_eq!(doc.root.style.max_width, None);
        assert_eq!(doc.root.style.min_height, None);
        assert_eq!(doc.root.style.max_height, None);
    }
}

#[test]
fn portions_remain_visible_to_the_native_parent_layout() {
    let doc = Document::parse(&document(r#"{"width":{"fill_portion":2},"height":{"fill_portion":3},"min_width":80,"max_width":640,"min_height":40,"max_height":480}"#)).unwrap();
    let element: iced::Element<'_, String> = render(&doc.root, Palette::default(), |action| action);
    let size = element.as_widget().size();
    assert_eq!(size.width, iced::Length::FillPortion(2));
    assert_eq!(size.height, iced::Length::FillPortion(3));
}
