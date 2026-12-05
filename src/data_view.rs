//! Fixed-height host-owned data views. Data is never embedded into UI JSON.
use crate::Palette;
use iced::widget::{Row, button, container, scrollable, space, text};
use iced::{Element, Fill};
use std::ops::Range;

#[derive(Debug, Clone)]
pub struct DataColumn {
    pub label: String,
    pub width: u16,
}

/// Events carry a revision so queued events cannot select a replaced dataset.
#[derive(Debug, Clone)]
pub enum DataEvent {
    Scroll { revision: u64, offset: f32 },
    Select { revision: u64, index: usize },
}

/// A list (one column) or table (multiple columns), with immutable-width columns.
/// Rows are transferred once at construction/replacement, not cloned by view.
/// ```
/// use luma_native::{DataColumn, DataEvent, DataView};
/// let mut list = DataView::new(
///     vec![DataColumn { label: "任务".into(), width: 240 }],
///     vec![vec!["任务一".into()]], 32, 320, 2,
/// )?;
/// list.apply(DataEvent::Select { revision: list.revision(), index: 0 })?;
/// assert_eq!(list.selected(), Some(0));
/// # Ok::<(), String>(())
/// ```
pub struct DataView {
    columns: Vec<DataColumn>,
    rows: Vec<Vec<String>>,
    row_height: u16,
    viewport_height: u16,
    overscan: u16,
    offset: f32,
    selected: Option<usize>,
    revision: u64,
    scroll_id: iced::widget::Id,
}

impl DataView {
    pub fn new(
        columns: Vec<DataColumn>,
        rows: Vec<Vec<String>>,
        row_height: u16,
        viewport_height: u16,
        overscan: u16,
    ) -> Result<Self, String> {
        if columns.is_empty() || columns.iter().any(|c| c.width < 24) {
            return Err("columns must be nonempty with widths >= 24".into());
        }
        if row_height < 24 || viewport_height < row_height || overscan > 64 {
            return Err("require row height >= 24, viewport >= row height, overscan <= 64".into());
        }
        let view = Self {
            columns,
            rows: Vec::new(),
            row_height,
            viewport_height,
            overscan,
            offset: 0.0,
            selected: None,
            revision: 0,
            scroll_id: iced::widget::Id::unique(),
        };
        view.validate_rows(&rows)?;
        Ok(Self { rows, ..view })
    }

    fn validate_rows(&self, rows: &[Vec<String>]) -> Result<(), String> {
        // Bound total height to exactly representable integer coordinates in f32.
        if rows.len() as u64 * u64::from(self.row_height) > 16_777_216 {
            return Err("dataset exceeds fixed-coordinate height budget".into());
        }
        if rows.iter().any(|row| row.len() != self.columns.len()) {
            return Err("row cell count must match columns".into());
        }
        Ok(())
    }

    /// Replace atomically; reset selection and native scroll identity on success.
    pub fn replace(&mut self, rows: Vec<Vec<String>>) -> Result<(), String> {
        self.validate_rows(&rows)?;
        let revision = self.revision.checked_add(1).ok_or("revision exhausted")?;
        self.rows = rows;
        self.revision = revision;
        self.offset = 0.0;
        self.selected = None;
        self.scroll_id = iced::widget::Id::unique();
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    pub fn row(&self, index: usize) -> Option<&[String]> {
        self.rows.get(index).map(Vec::as_slice)
    }

    /// Constant-time range calculation, including overscan on both sides.
    pub fn visible_range(&self) -> Range<usize> {
        let first = (self.offset / f32::from(self.row_height)).floor() as usize;
        let last = ((self.offset + f32::from(self.viewport_height)) / f32::from(self.row_height))
            .ceil() as usize;
        first
            .saturating_sub(usize::from(self.overscan))
            .min(self.len())
            ..last
                .saturating_add(usize::from(self.overscan))
                .min(self.len())
    }

    pub fn apply(&mut self, event: DataEvent) -> Result<(), String> {
        match event {
            DataEvent::Scroll { revision, offset } => {
                if revision != self.revision || !offset.is_finite() || offset < 0.0 {
                    return Err("invalid or stale scroll event".into());
                }
                let max = (self.len() as f32 * f32::from(self.row_height)
                    - f32::from(self.viewport_height))
                .max(0.0);
                self.offset = offset.min(max);
            }
            DataEvent::Select { revision, index } => {
                if revision != self.revision
                    || index >= self.len()
                    || !self.visible_range().contains(&index)
                {
                    return Err("invalid, stale or unmounted row selection".into());
                }
                self.selected = Some(index);
            }
        }
        Ok(())
    }

    /// Only the current range is constructed. Header stays outside vertical scroll.
    /// Fixed widths deliberately clip at a narrow parent; this is not responsive layout.
    pub fn view<'a, Message: Clone + 'a>(
        &'a self,
        palette: Palette,
        on_event: impl Fn(DataEvent) -> Message + Copy + 'a,
    ) -> Element<'a, Message> {
        let range = self.visible_range();
        let revision = self.revision;
        let width: f32 = self.columns.iter().map(|c| f32::from(c.width)).sum();
        let mut items: Vec<(usize, Element<'a, Message>)> = Vec::with_capacity(range.len() + 2);
        if range.start > 0 {
            items.push((
                usize::MAX,
                space()
                    .width(width)
                    .height(range.start as f32 * f32::from(self.row_height))
                    .into(),
            ));
        }
        for index in range.clone() {
            let cells = Row::with_children(self.rows[index].iter().zip(&self.columns).map(
                |(value, column)| {
                    container(
                        text(value)
                            .size(14)
                            .wrapping(iced::widget::text::Wrapping::None),
                    )
                    .padding([0, 10])
                    .width(f32::from(column.width))
                    .height(f32::from(self.row_height))
                    .align_y(iced::alignment::Vertical::Center)
                    .clip(true)
                    .into()
                },
            ));
            let selected = self.selected == Some(index);
            items.push((
                index,
                button(cells)
                    .padding(0)
                    .width(width)
                    .height(f32::from(self.row_height))
                    .style(move |_, status| {
                        let background = if selected {
                            palette.accent
                        } else if matches!(
                            status,
                            button::Status::Hovered | button::Status::Pressed
                        ) {
                            palette.border
                        } else {
                            palette.surface
                        };
                        button::Style {
                            background: Some(background.into()),
                            text_color: if selected {
                                palette.surface
                            } else {
                                palette.body
                            },
                            ..Default::default()
                        }
                    })
                    .on_press(on_event(DataEvent::Select { revision, index }))
                    .into(),
            ));
        }
        if range.end < self.len() {
            items.push((
                usize::MAX - 1,
                space()
                    .width(width)
                    .height((self.len() - range.end) as f32 * f32::from(self.row_height))
                    .into(),
            ));
        }
        // iced's keyed diff calls Widget::diff directly, without Tree::diff's
        // tag check. A recycled Space state cannot be used by a Button. Give
        // every slot the same Column shape; its child diff checks widget tags.
        let items = items
            .into_iter()
            .map(|(key, item)| (key, iced::widget::Column::from_vec(vec![item]).into()));
        let body = scrollable(iced::widget::keyed::Column::with_children(items).width(width))
            .id(self.scroll_id.clone())
            .height(f32::from(self.viewport_height))
            .width(width + 12.0)
            .on_scroll(move |viewport| {
                on_event(DataEvent::Scroll {
                    revision,
                    offset: viewport.absolute_offset().y,
                })
            });
        let header = Row::with_children(self.columns.iter().map(|column| {
            container(text(&column.label).size(14).color(palette.muted))
                .padding([0, 10])
                .height(f32::from(self.row_height))
                .width(f32::from(column.width))
                .align_y(iced::alignment::Vertical::Center)
                .clip(true)
                .into()
        }));
        container(
            iced::widget::keyed::Column::with_children([
                ((false, 0), header.into()),
                ((true, self.revision), body.into()),
            ])
            .spacing(0),
        )
        .width(Fill)
        .clip(true)
        .into()
    }
}
