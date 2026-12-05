//! Fixed-height host-owned data views. Data is never embedded into UI JSON.
mod guard;
use crate::Palette;
use guard::Guard;
use iced::widget::{Row, button, container, scrollable, space, text};
use iced::{Element, Fill};
use std::ops::Range;

#[derive(Debug, Clone)]
pub struct DataColumn {
    pub label: String,
    pub width: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataRow {
    pub id: String,
    pub cells: Vec<String>,
}

/// Events carry a revision so queued events cannot select a replaced dataset.
#[derive(Debug, Clone)]
pub enum DataEvent {
    Scroll { revision: u64, offset: f32 },
    Select { revision: u64, index: usize },
    Navigate { revision: u64, direction: i8 },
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
    ids: Vec<String>,
    order: Vec<usize>,
    filter: String,
    sort: Option<(usize, bool)>,
    selected_id: Option<String>,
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
        if columns
            .iter()
            .map(|column| u64::from(column.width))
            .sum::<u64>()
            > 16_777_216
        {
            return Err("columns exceed fixed-coordinate width budget".into());
        }
        if row_height < 24 || viewport_height < row_height || overscan > 64 {
            return Err("require row height >= 24, viewport >= row height, overscan <= 64".into());
        }
        let view = Self {
            columns,
            rows: Vec::new(),
            ids: (0..rows.len()).map(|i| i.to_string()).collect(),
            order: (0..rows.len()).collect(),
            filter: String::new(),
            sort: None,
            selected_id: None,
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
        self.ids = (0..rows.len()).map(|i| i.to_string()).collect();
        self.rows = rows;
        self.selected_id = None;
        self.rebuild_order();
        self.revision = revision;
        self.offset = 0.0;
        self.selected = None;
        self.scroll_id = iced::widget::Id::unique();
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }
    pub fn total_len(&self) -> usize {
        self.rows.len()
    }
    pub fn selected_id(&self) -> Option<&str> {
        self.selected_id.as_deref()
    }
    pub fn row_id(&self, index: usize) -> Option<&str> {
        self.order.get(index).map(|&i| self.ids[i].as_str())
    }
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    pub fn row(&self, index: usize) -> Option<&[String]> {
        self.order.get(index).map(|&i| self.rows[i].as_slice())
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
                self.selected_id = Some(self.ids[self.order[index]].clone());
            }
            DataEvent::Navigate {
                revision,
                direction,
            } => {
                if revision != self.revision || ![-1, 1].contains(&direction) {
                    return Err("invalid or stale navigation event".into());
                }
                if self.is_empty() {
                    return Ok(());
                }
                let index = match self.selected {
                    Some(i) if direction < 0 => i.saturating_sub(1),
                    Some(i) => (i + 1).min(self.len() - 1),
                    None if direction < 0 => self.len() - 1,
                    None => 0,
                };
                self.selected = Some(index);
                self.selected_id = Some(self.ids[self.order[index]].clone());
                self.reveal(index);
            }
        }
        Ok(())
    }

    /// Explicit stable IDs; duplicate/blank IDs are rejected.
    pub fn with_ids(
        columns: Vec<DataColumn>,
        rows: Vec<DataRow>,
        row_height: u16,
        viewport_height: u16,
        overscan: u16,
    ) -> Result<Self, String> {
        let mut view = Self::new(columns, Vec::new(), row_height, viewport_height, overscan)?;
        view.replace_with_ids(rows)?;
        Ok(view)
    }

    /// Preserve selection by ID. Scroll resets; filtered-out selections remain remembered.
    pub fn replace_with_ids(&mut self, rows: Vec<DataRow>) -> Result<(), String> {
        let mut seen = std::collections::HashSet::new();
        for row in &rows {
            if row.id.trim().is_empty() || !seen.insert(row.id.as_str()) {
                return Err("row IDs must be nonempty and unique".into());
            }
        }
        let (ids, cells): (Vec<_>, Vec<_>) =
            rows.into_iter().map(|row| (row.id, row.cells)).unzip();
        self.validate_rows(&cells)?;
        let revision = self.revision.checked_add(1).ok_or("revision exhausted")?;
        if self
            .selected_id
            .as_ref()
            .is_some_and(|selected| !ids.contains(selected))
        {
            self.selected_id = None;
        }
        self.ids = ids;
        self.rows = cells;
        self.rebuild_order();
        self.reset_scroll(revision);
        Ok(())
    }

    fn rebuild_order(&mut self) {
        self.order = (0..self.rows.len())
            .filter(|&i| {
                self.filter.is_empty()
                    || self.rows[i].iter().any(|cell| cell.contains(&self.filter))
            })
            .collect();
        if let Some((column, descending)) = self.sort {
            self.order.sort_by(|&a, &b| {
                let order = self.rows[a][column].cmp(&self.rows[b][column]);
                if descending { order.reverse() } else { order }
            });
        }
        self.selected = self
            .selected_id
            .as_ref()
            .and_then(|id| self.order.iter().position(|&i| &self.ids[i] == id));
    }

    fn reset_scroll(&mut self, revision: u64) {
        self.revision = revision;
        self.offset = 0.0;
        self.scroll_id = iced::widget::Id::unique();
    }

    /// Case-sensitive substring and stable lexicographic sort. Calculated here, never in view.
    /// sort = (column, descending). Selection is retained even when filtered out.
    pub fn set_query(
        &mut self,
        filter: impl Into<String>,
        sort: Option<(usize, bool)>,
    ) -> Result<(), String> {
        if sort.is_some_and(|(column, _)| column >= self.columns.len()) {
            return Err("invalid sort column".into());
        }
        let filter = filter.into();
        if self.filter == filter && self.sort == sort {
            return Ok(());
        }
        let revision = self.revision.checked_add(1).ok_or("revision exhausted")?;
        self.filter = filter;
        self.sort = sort;
        self.rebuild_order();
        self.reset_scroll(revision);
        Ok(())
    }

    fn reveal(&mut self, index: usize) {
        let top = index as f32 * f32::from(self.row_height);
        let bottom = top + f32::from(self.row_height);
        if top < self.offset {
            self.offset = top;
        }
        if bottom > self.offset + f32::from(self.viewport_height) {
            self.offset = bottom - f32::from(self.viewport_height);
        }
        let max = (self.len() as f32 * f32::from(self.row_height)
            - f32::from(self.viewport_height))
        .max(0.0);
        self.offset = self.offset.min(max);
    }

    /// Host must execute this task to synchronize native scrolling after navigation.
    pub fn apply_task<Message: Send + 'static>(
        &mut self,
        event: DataEvent,
    ) -> Result<iced::Task<Message>, String> {
        let navigate = matches!(event, DataEvent::Navigate { .. });
        self.apply(event)?;
        Ok(if navigate {
            self.scroll_task()
        } else {
            iced::Task::none()
        })
    }

    pub fn scroll_to_id<Message: Send + 'static>(
        &mut self,
        id: &str,
    ) -> Result<iced::Task<Message>, String> {
        let index = self
            .order
            .iter()
            .position(|&i| self.ids[i] == id)
            .ok_or_else(|| format!("unknown or filtered row ID {id:?}"))?;
        self.selected = Some(index);
        self.selected_id = Some(id.into());
        self.reveal(index);
        Ok(self.scroll_task())
    }

    fn scroll_task<Message: Send + 'static>(&self) -> iced::Task<Message> {
        iced::widget::operation::scroll_to(
            self.scroll_id.clone(),
            scrollable::AbsoluteOffset {
                x: 0.0,
                y: self.offset,
            },
        )
    }

    /// Only the current range is constructed. Header stays outside vertical scroll.
    /// Fixed-width columns share one horizontal scroll viewport with the header.
    /// Click to activate Up/Down navigation; host executes apply_task for native scrolling.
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
            let cells = Row::with_children(
                self.row(index)
                    .expect("visible row")
                    .iter()
                    .zip(&self.columns)
                    .map(|(value, column)| {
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
                    }),
            );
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
        if self.is_empty() {
            items.push((
                usize::MAX - 2,
                container(text("没有匹配的数据").color(palette.muted))
                    .padding(12)
                    .width(width)
                    .into(),
            ));
        }
        // Exact slot identity guards cancel a press when a recycled row changes.
        let items = items.into_iter().map(|(key, item)| {
            (
                key,
                Guard::new(item, (revision, key, self.offset.to_bits()), None).into_element(),
            )
        });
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
        let vertical = iced::widget::Column::with_children([
            header.into(),
            Guard::new(body.into(), (revision, 0, 0), None)
                .vertical_only()
                .into_element(),
        ]);
        // A single horizontal viewport moves the header and body together.
        let horizontal = scrollable(vertical).horizontal().width(Fill);
        Guard::new(
            horizontal.into(),
            (0, 0, 0),
            Some(Box::new(move |direction| {
                on_event(DataEvent::Navigate {
                    revision,
                    direction,
                })
            })),
        )
        .into_element()
    }
}
