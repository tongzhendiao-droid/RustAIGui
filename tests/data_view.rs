use luma_native::{DataColumn, DataEvent, DataView, Palette, iced};
use std::cell::Cell;
fn data(count: usize) -> Vec<Vec<String>> {
    (0..count)
        .map(|i| vec![format!("row {i}"), format!("value {i}")])
        .collect()
}
fn view(count: usize) -> DataView {
    DataView::new(
        vec![
            DataColumn {
                label: "A".into(),
                width: 120,
            },
            DataColumn {
                label: "B".into(),
                width: 240,
            },
        ],
        data(count),
        32,
        320,
        2,
    )
    .unwrap()
}

#[test]
fn ranges_clamp_and_invalid_events_are_atomic() {
    let mut view = view(10_000);
    assert_eq!(view.visible_range(), 0..12);
    view.apply(DataEvent::Scroll {
        revision: 0,
        offset: 3200.0,
    })
    .unwrap();
    assert_eq!(view.visible_range(), 98..112);
    view.apply(DataEvent::Select {
        revision: 0,
        index: 100,
    })
    .unwrap();
    for event in [
        DataEvent::Scroll {
            revision: 0,
            offset: f32::NAN,
        },
        DataEvent::Select {
            revision: 0,
            index: 9999,
        },
        DataEvent::Scroll {
            revision: 1,
            offset: 0.0,
        },
    ] {
        assert!(view.apply(event).is_err());
        assert_eq!(view.selected(), Some(100));
        assert_eq!(view.visible_range(), 98..112);
    }
    view.apply(DataEvent::Scroll {
        revision: 0,
        offset: f32::MAX,
    })
    .unwrap();
    assert_eq!(view.visible_range(), 9988..10000);
}

#[test]
fn replacing_resets_scroll_and_selection_and_rejects_queued_events() {
    let mut view = view(100);
    view.apply(DataEvent::Select {
        revision: 0,
        index: 1,
    })
    .unwrap();
    assert!(view.replace(vec![vec![]]).is_err());
    assert_eq!(view.selected(), Some(1));
    view.replace(data(3)).unwrap();
    assert_eq!(view.visible_range(), 0..3);
    assert_eq!(view.selected(), None);
    assert!(
        view.apply(DataEvent::Select {
            revision: 0,
            index: 1
        })
        .is_err()
    );
    view.replace(vec![]).unwrap();
    assert!(view.is_empty());
    assert_eq!(view.visible_range(), 0..0);
    assert!(
        view.apply(DataEvent::Select {
            revision: 2,
            index: 0
        })
        .is_err()
    );
}

fn node_count(node: &iced::advanced::layout::Node) -> usize {
    1 + node.children().iter().map(node_count).sum::<usize>()
}

#[test]
fn real_layout_contains_only_visible_rows_and_header_widths_match() {
    let mut view = view(10_000);
    view.apply(DataEvent::Scroll {
        revision: 0,
        offset: 3200.0,
    })
    .unwrap();
    let calls = Cell::new(0);
    let mut element = view.view(Palette::default(), |event| {
        calls.set(calls.get() + 1);
        event
    });
    assert_eq!(calls.get(), 14); // Only mounted rows create selection messages.
    let mut tree = iced::advanced::widget::Tree::new(element.as_widget());
    let renderer = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
        iced::Font::DEFAULT,
        iced::Pixels(16.0),
    ));
    let layout = element.as_widget_mut().layout(
        &mut tree,
        &renderer,
        &iced::advanced::layout::Limits::new(iced::Size::ZERO, iced::Size::new(600.0, 800.0)),
    );
    assert_eq!(layout.size().height, 352.0);
    assert!(node_count(&layout) < 160);
    let column = &layout.children()[0];
    let header = &column.children()[0];
    assert_eq!(header.children()[0].size().width, 120.0);
    assert_eq!(header.children()[1].size().width, 240.0);
    let content = &column.children()[1].children()[0];
    assert_eq!(content.size().height, 320000.0);
    let cells = &content.children()[1].children()[0];
    assert_eq!(cells.children()[0].size().width, 120.0);
    assert_eq!(cells.children()[1].size().width, 240.0);
}

#[test]
fn data_replacement_rebuilds_native_scroll_state() {
    let mut view = view(100);
    let element = view.view(Palette::default(), |event| event);
    let mut tree = iced::advanced::widget::Tree::new(element.as_widget());
    // Put a marker in the native scroll subtree: revision-keyed replacement must discard it.
    tree.children[0].children[0].children[1].children[0]
        .children
        .push(iced::advanced::widget::Tree::empty());
    let old_count = tree.children[0].children[0].children[1].children[0]
        .children
        .len();
    drop(element);
    view.replace(data(100)).unwrap();
    let element = view.view(Palette::default(), |event| event);
    tree.diff(element.as_widget());
    assert_eq!(
        tree.children[0].children[0].children[1].children[0]
            .children
            .len(),
        old_count - 1
    );
}

#[test]
fn scrolling_reconciles_spacers_and_rows_without_state_panics() {
    let mut view = view(10_000);
    let element = view.view(Palette::default(), |event| event);
    let mut tree = iced::advanced::widget::Tree::new(element.as_widget());
    drop(element);
    for offset in (0..80).map(|i| match i % 4 {
        0 => (i * 32) as f32,
        1 => 319680.0 - (i * 32) as f32,
        2 => 0.0,
        _ => 3200.0,
    }) {
        view.apply(DataEvent::Scroll {
            revision: 0,
            offset,
        })
        .unwrap();
        let mut element = view.view(Palette::default(), |event| event);
        tree.diff(element.as_widget());
        let rows = &tree.children[0].children[0].children[1].children[0].children[0].children;
        let first_row = usize::from(view.visible_range().start > 0);
        for (index, row) in rows
            .iter()
            .enumerate()
            .skip(first_row)
            .take(view.visible_range().len())
        {
            assert!(
                matches!(
                    row.children[0].state,
                    iced::advanced::widget::tree::State::Some(_)
                ),
                "stateless button offset={offset} index={index}"
            );
        }
        let renderer = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
            iced::Font::DEFAULT,
            iced::Pixels(16.0),
        ));
        let layout = element.as_widget_mut().layout(
            &mut tree,
            &renderer,
            &iced::advanced::layout::Limits::new(iced::Size::ZERO, iced::Size::new(600.0, 800.0)),
        );
        let mut messages = Vec::new();
        let mut shell = iced::advanced::Shell::new(&mut messages);
        element.as_widget_mut().update(
            &mut tree,
            &iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
            iced::advanced::Layout::new(&layout),
            iced::mouse::Cursor::Available(iced::Point::new(20.0, 60.0)),
            &renderer,
            &mut iced::advanced::clipboard::Null,
            &mut shell,
            &iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(600.0, 800.0)),
        );
        element.as_widget().mouse_interaction(
            &tree,
            iced::advanced::Layout::new(&layout),
            iced::mouse::Cursor::Available(iced::Point::new(20.0, 60.0)),
            &iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(600.0, 800.0)),
            &renderer,
        );
    }
}

#[test]
fn configuration_and_overscan_limits_are_explicit() {
    let columns = || {
        vec![DataColumn {
            label: "A".into(),
            width: 120,
        }]
    };
    assert!(DataView::new(vec![], vec![], 32, 320, 2).is_err());
    assert!(DataView::new(columns(), vec![], 0, 320, 2).is_err());
    assert!(DataView::new(columns(), vec![], 32, 16, 2).is_err());
    assert!(DataView::new(columns(), vec![], 32, 320, 65).is_err());
    let view = DataView::new(columns(), vec![vec!["one".into()]], 32, 320, 0).unwrap();
    assert_eq!(view.visible_range(), 0..1);
}
