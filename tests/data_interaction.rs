use iced::advanced::{Layout, Shell, layout, widget::Tree};
use luma_native::{DataColumn, DataEvent, DataRow, DataView, Palette, iced};

fn rows(n: usize) -> Vec<DataRow> {
    (0..n)
        .map(|i| DataRow {
            id: format!("id-{i}"),
            cells: vec![format!("row {i:05}"), format!("value {i:05}")],
        })
        .collect()
}
fn data(n: usize) -> DataView {
    DataView::with_ids(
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
        rows(n),
        32,
        320,
        2,
    )
    .unwrap()
}
fn renderer() -> iced::Renderer {
    iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
        iced::Font::DEFAULT,
        iced::Pixels(16.0),
    ))
}
fn event(
    view: &DataView,
    tree: &mut Tree,
    event: iced::Event,
    point: iced::Point,
) -> Vec<DataEvent> {
    let mut element = view.view(Palette::default(), |event| event);
    tree.diff(element.as_widget());
    let renderer = renderer();
    let bounds = iced::Size::new(240.0, 500.0);
    let layout = element.as_widget_mut().layout(
        tree,
        &renderer,
        &layout::Limits::new(iced::Size::ZERO, bounds),
    );
    let mut messages = Vec::new();
    element.as_widget_mut().update(
        tree,
        &event,
        Layout::new(&layout),
        iced::mouse::Cursor::Available(point),
        &renderer,
        &mut iced::advanced::clipboard::Null,
        &mut Shell::new(&mut messages),
        &iced::Rectangle::new(iced::Point::ORIGIN, bounds),
    );
    messages
}
fn execute(view: &DataView, tree: &mut Tree, task: iced::Task<()>) {
    use iced_runtime::futures::futures::{StreamExt, executor::block_on};
    let mut stream = iced_runtime::task::into_stream(task).expect("scroll operation task");
    let action = block_on(stream.next()).expect("widget action");
    let iced_runtime::Action::Widget(mut operation) = action else {
        panic!("not a widget operation")
    };
    let mut element = view.view(Palette::default(), |event| event);
    tree.diff(element.as_widget());
    let renderer = renderer();
    let layout = element.as_widget_mut().layout(
        tree,
        &renderer,
        &layout::Limits::new(iced::Size::ZERO, iced::Size::new(240.0, 500.0)),
    );
    element
        .as_widget_mut()
        .operate(tree, Layout::new(&layout), &renderer, operation.as_mut());
}

fn mouse(pressed: bool) -> iced::Event {
    iced::Event::Mouse(if pressed {
        iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)
    } else {
        iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)
    })
}
fn key(named: iced::keyboard::key::Named) -> iced::Event {
    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
        key: iced::keyboard::Key::Named(named),
        modified_key: iced::keyboard::Key::Named(named),
        physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::ArrowDown),
        location: iced::keyboard::Location::Standard,
        modifiers: iced::keyboard::Modifiers::empty(),
        text: None,
        repeat: false,
    })
}

#[test]
fn native_press_rebuild_release_and_changed_identity_do_not_select_wrong_row() {
    let mut view = data(10_000);
    let mut tree = Tree::new(view.view(Palette::default(), |e| e).as_widget());
    let point = iced::Point::new(20.0, 48.0);
    assert!(event(&view, &mut tree, mouse(true), point).is_empty());
    let messages = event(&view, &mut tree, mouse(false), point);
    assert!(matches!(
        messages.as_slice(),
        [DataEvent::Select { index: 0, .. }]
    ));
    view.apply(messages[0].clone()).unwrap();
    for offset in [96.0, 3200.0, 319648.0, 0.0] {
        event(&view, &mut tree, mouse(true), point);
        view.apply(DataEvent::Scroll {
            revision: view.revision(),
            offset,
        })
        .unwrap();
        let messages = event(&view, &mut tree, mouse(false), point);
        assert!(
            !messages
                .iter()
                .any(|e| matches!(e, DataEvent::Select { .. })),
            "stale press at offset {offset}"
        );
    }
    event(&view, &mut tree, mouse(true), point);
    view.replace_with_ids(rows(100)).unwrap();
    assert!(event(&view, &mut tree, mouse(false), point).is_empty());
    event(&view, &mut tree, mouse(true), point);
    view.set_query("", Some((0, true))).unwrap();
    assert!(event(&view, &mut tree, mouse(false), point).is_empty());
}

#[test]
fn real_wheel_rebuild_release_cancels_press_and_empty_results_are_safe() {
    let mut view = data(10_000);
    let mut tree = Tree::new(view.view(Palette::default(), |e| e).as_widget());
    let point = iced::Point::new(20.0, 48.0);
    for _ in 0..30 {
        event(&view, &mut tree, mouse(true), point);
        let messages = event(
            &view,
            &mut tree,
            iced::Event::Mouse(iced::mouse::Event::WheelScrolled {
                delta: iced::mouse::ScrollDelta::Pixels { x: 0.0, y: -96.0 },
            }),
            point,
        );
        assert!(
            messages
                .iter()
                .any(|e| matches!(e, DataEvent::Scroll { .. }))
        );
        for message in messages {
            view.apply(message).unwrap();
        }
        assert!(
            !event(&view, &mut tree, mouse(false), point)
                .iter()
                .any(|e| matches!(e, DataEvent::Select { .. }))
        );
    }
    view.set_query("no such data", None).unwrap();
    assert!(view.is_empty());
    assert!(event(&view, &mut tree, mouse(true), point).is_empty());
    assert!(event(&view, &mut tree, mouse(false), point).is_empty());
    view.set_query("", None).unwrap();
    event(&view, &mut tree, mouse(true), point);
    assert!(matches!(
        event(&view, &mut tree, mouse(false), point).as_slice(),
        [DataEvent::Select { index: 0, .. }]
    ));
}

#[test]
fn unmounting_for_modal_or_tab_cancels_pressed_and_keyboard_state() {
    let view = data(100);
    let mut tree = Tree::new(view.view(Palette::default(), |e| e).as_widget());
    let point = iced::Point::new(20.0, 48.0);
    event(&view, &mut tree, mouse(true), point);
    // The host's modal/tab branch replaces the entire data subtree.
    let replacement: iced::Element<'_, DataEvent> = iced::widget::text("模态区域").into();
    tree.diff(replacement.as_widget());
    assert!(event(&view, &mut tree, mouse(false), point).is_empty());
    assert!(
        event(
            &view,
            &mut tree,
            key(iced::keyboard::key::Named::ArrowDown),
            point
        )
        .is_empty()
    );
    event(&view, &mut tree, mouse(true), point);
    assert!(matches!(
        event(&view, &mut tree, mouse(false), point).as_slice(),
        [DataEvent::Select { index: 0, .. }]
    ));
}

#[test]
fn stable_ids_filter_sort_and_invalid_replacement_are_atomic() {
    let mut view = data(100);
    view.apply(DataEvent::Select {
        revision: view.revision(),
        index: 2,
    })
    .unwrap();
    let old_revision = view.revision();
    view.set_query("", Some((0, true))).unwrap();
    assert_eq!(view.selected_id(), Some("id-2"));
    assert_eq!(view.selected(), Some(97));
    assert!(
        view.apply(DataEvent::Select {
            revision: old_revision,
            index: 2
        })
        .is_err()
    );
    view.set_query("not found", None).unwrap();
    assert!(view.is_empty());
    assert_eq!(view.selected_id(), Some("id-2"));
    assert_eq!(view.selected(), None);
    view.set_query("", None).unwrap();
    let mut reversed = rows(100);
    reversed.reverse();
    view.replace_with_ids(reversed).unwrap();
    assert_eq!(view.selected(), Some(97));
    let rev = view.revision();
    assert!(
        view.replace_with_ids(vec![rows(1).remove(0), rows(1).remove(0)])
            .is_err()
    );
    assert!(view.set_query("", Some((10, false))).is_err());
    assert_eq!(view.revision(), rev);
    assert_eq!(view.selected_id(), Some("id-2"));
    view.replace_with_ids(rows(1)).unwrap();
    assert_eq!(view.selected_id(), None);
}

#[test]
fn native_keyboard_is_scoped_to_clicked_view_and_reveals_selected_row() {
    use iced::keyboard::key::Named;
    let mut view = data(100);
    let mut tree = Tree::new(view.view(Palette::default(), |e| e).as_widget());
    let inside = iced::Point::new(20.0, 48.0);
    assert!(event(&view, &mut tree, key(Named::ArrowDown), inside).is_empty());
    event(&view, &mut tree, mouse(true), inside);
    for message in event(&view, &mut tree, mouse(false), inside) {
        view.apply(message).unwrap();
    }
    for _ in 0..15 {
        let messages = event(&view, &mut tree, key(Named::ArrowDown), inside);
        assert_eq!(messages.len(), 1);
        let task: iced::Task<()> = view.apply_task(messages[0].clone()).unwrap();
        execute(&view, &mut tree, task);
    }
    assert_eq!(view.selected_id(), Some("id-15"));
    assert!(view.visible_range().contains(&15));
    let task: iced::Task<()> = view.scroll_to_id("id-99").unwrap();
    execute(&view, &mut tree, task);
    assert!(view.visible_range().contains(&99));
    // Native scroll task places row 90 at the first body line, not at dataset origin.
    event(&view, &mut tree, mouse(true), inside);
    let messages = event(&view, &mut tree, mouse(false), inside);
    assert!(
        messages
            .iter()
            .any(|event| matches!(event, DataEvent::Select { index: 90, .. }))
    );
    assert!(view.scroll_to_id::<()>("missing").is_err());
    event(
        &view,
        &mut tree,
        mouse(true),
        iced::Point::new(300.0, 480.0),
    );
    assert!(event(&view, &mut tree, key(Named::ArrowDown), inside).is_empty());
}

#[test]
fn horizontal_native_scroll_moves_header_and_body_together() {
    let view = data(100);
    let mut tree = Tree::new(view.view(Palette::default(), |e| e).as_widget());
    let point = iced::Point::new(20.0, 48.0);
    event(
        &view,
        &mut tree,
        iced::Event::Mouse(iced::mouse::Event::WheelScrolled {
            delta: iced::mouse::ScrollDelta::Pixels { x: -80.0, y: 0.0 },
        }),
        point,
    );
    let mut element = view.view(Palette::default(), |e| e);
    tree.diff(element.as_widget());
    let renderer = renderer();
    let layout = element.as_widget_mut().layout(
        &mut tree,
        &renderer,
        &layout::Limits::new(iced::Size::ZERO, iced::Size::new(240.0, 500.0)),
    );
    struct Offsets(Vec<iced::Vector>);
    impl iced::advanced::widget::Operation for Offsets {
        fn traverse(
            &mut self,
            operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation),
        ) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _: Option<&iced::widget::Id>,
            _: iced::Rectangle,
            _: iced::Rectangle,
            translation: iced::Vector,
            _: &mut dyn iced::advanced::widget::operation::Scrollable,
        ) {
            self.0.push(translation);
        }
    }
    let mut offsets = Offsets(Vec::new());
    element
        .as_widget_mut()
        .operate(&mut tree, Layout::new(&layout), &renderer, &mut offsets);
    assert!(offsets.0[0].x > 0.0);
    assert_eq!(layout.size().width, 240.0);
    let column = &layout.children()[0];
    assert_eq!(column.children()[0].children()[0].size().width, 120.0);
    let body = &column.children()[1].children()[0];
    assert_eq!(
        body.children()[0].children()[0].children()[0].size().width,
        120.0
    );
    // Header and body share this one horizontal native viewport, never independent offsets.
    assert_eq!(
        column.children()[0].bounds().x,
        column.children()[1].bounds().x
    );
}
