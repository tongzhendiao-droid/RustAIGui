//! `cargo run --release --example data_bench`: actual build + tree + layout.
use luma_native::{DataColumn, DataView, Palette, iced};
use std::time::Instant;
fn main() {
    let renderer = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
        iced::Font::DEFAULT,
        iced::Pixels(16.0),
    ));
    for count in [100, 10_000, 100_000] {
        let view = DataView::new(
            vec![DataColumn {
                label: "Record".into(),
                width: 400,
            }],
            (0..count).map(|i| vec![format!("Record {i}")]).collect(),
            32,
            320,
            3,
        )
        .unwrap();
        let mut samples = Vec::new();
        for _ in 0..5 {
            let start = Instant::now();
            for _ in 0..100 {
                let mut element = view.view(Palette::default(), |event| event);
                let mut tree = iced::advanced::widget::Tree::new(element.as_widget());
                std::hint::black_box(element.as_widget_mut().layout(
                    &mut tree,
                    &renderer,
                    &iced::advanced::layout::Limits::new(
                        iced::Size::ZERO,
                        iced::Size::new(600.0, 600.0),
                    ),
                ));
            }
            samples.push(start.elapsed().as_nanos() / 100);
        }
        samples.sort();
        println!(
            "rows={count}, mounted={}, build+layout median={} ns",
            view.visible_range().len(),
            samples[2]
        );
    }
}
