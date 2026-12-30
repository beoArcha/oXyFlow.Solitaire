//! The scrolling list of the game menu: headings and variants, one row each. Both headings and
//! variants take the focus. The focused row has a marker before it and reverse video; a variant's
//! marks (the favourite sign and the popularity star) are drawn before its name, and a click on
//! them toggles the favourite. Wheel and scroll-bar clicks/drags scroll without moving focus off a
//! visible row; keyboard navigation keeps the focused row and its heading in view.

use oxysol_core::Variant;
use ratatui::Frame;
use ratatui::crossterm::event::MouseEvent;
use ratatui::layout::Rect;

use super::rows::{FocusItem, Heading, Row, resolve_position};
use crate::action::Nav;
use crate::mouse::{contains, left_press, wheel_action};
use crate::view::ViewCtx;
use crate::widgets::menu_list::Highlight;
use crate::widgets::scrollbar;

mod draw;
mod navigation;
mod scroll;
#[cfg(feature = "dev")]
mod targets;

use draw::{block_width, draw_heading, draw_item};

const WHEEL_ROWS: isize = 3;
/// Columns of the scroll bar at the right edge of the list.
const SCROLLBAR_COLUMNS: u16 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MouseOutcome {
    Handled,
    Fold(Heading),
    ToggleFavourite(Variant),
    Start(Variant),
}

#[derive(Debug, Clone, Copy)]
enum HitTarget {
    Heading(Heading),
    Item(Variant),
}

#[derive(Debug, Clone, Copy)]
struct Hit {
    row: Rect,
    mark: Rect,
    target: HitTarget,
}

/// What the list shows: the rows, the favourites, the games with a waiting deal and the name of
/// each variant.
pub(super) struct Content<'a> {
    pub rows: &'a [Row],
    pub favourites: &'a [Variant],
    pub waiting: &'a [Variant],
    pub label_of: &'a dyn Fn(Variant) -> String,
}

/// The focus, the scroll position and the rectangles of the rows and scroll bar drawn last.
#[derive(Debug, Default)]
pub(super) struct ListView {
    focused: Option<FocusItem>,
    scroll: usize,
    area: Rect,
    view_height: usize,
    track: Rect,
    drag: Option<u16>,
    hits: Vec<Hit>,
}

impl ListView {
    pub(super) fn focused_row(&self, rows: &[Row], favourites: &[Variant]) -> Option<usize> {
        resolve_position(rows, self.focused, favourites)
    }

    pub(super) fn focused_item(&self, rows: &[Row], favourites: &[Variant]) -> Option<FocusItem> {
        self.focused_row(rows, favourites)
            .and_then(|pos| rows.get(pos).and_then(|row| row.focus_item()))
    }

    pub(super) fn set_focus_item(&mut self, item: FocusItem) {
        self.focused = Some(item);
    }

    pub(super) fn clear_layout(&mut self) {
        self.hits.clear();
        self.track = Rect::default();
        self.drag = None;
    }

    pub(super) fn reset(&mut self) {
        self.focused = None;
        self.scroll = 0;
        self.clear_layout();
    }

    /// Handles the wheel over the list, scroll-bar paging and dragging, and row clicks.
    pub(super) fn on_mouse(
        &mut self,
        event: &MouseEvent,
        rows: &[Row],
        favourites: &[Variant],
    ) -> Option<MouseOutcome> {
        if let Some(action) = wheel_action(event) {
            if !contains(self.area, (event.column, event.row)) {
                return None;
            }
            let delta = if action == Nav::Up {
                -WHEEL_ROWS
            } else {
                WHEEL_ROWS
            };
            self.scroll_by(delta, rows, favourites);
            return Some(MouseOutcome::Handled);
        }
        let metrics = self.metrics(rows.len());
        if !metrics.scrolls() {
            self.drag = None;
        }
        let was_dragging = self.drag.is_some();
        if let Some(offset) = scrollbar::handle_mouse(event, self.track, metrics, &mut self.drag) {
            self.scroll_to(offset, rows, favourites);
            return Some(MouseOutcome::Handled);
        }
        if !was_dragging && self.drag.is_some() {
            return Some(MouseOutcome::Handled);
        }
        let cell = left_press(event)?;
        let hit = self.hits.iter().find(|hit| contains(hit.row, cell))?;
        match hit.target {
            HitTarget::Heading(heading) => {
                self.focused = Some(FocusItem::Heading(heading));
                Some(MouseOutcome::Fold(heading))
            }
            HitTarget::Item(variant) => {
                self.focused = Some(FocusItem::Variant(variant));
                if contains(hit.mark, cell) {
                    Some(MouseOutcome::ToggleFavourite(variant))
                } else {
                    Some(MouseOutcome::Start(variant))
                }
            }
        }
    }

    /// Draws the visible rows in `area` and the scroll bar when the list scrolls.
    pub(super) fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        content: &Content<'_>,
        highlight: Highlight,
        ctx: &ViewCtx<'_>,
    ) {
        self.area = area;
        let height = usize::from(area.height).max(1);
        self.view_height = height;
        self.hits.clear();
        let rows = content.rows;
        self.clamp_in_view(rows, height, content.favourites);
        let metrics = self.metrics(rows.len());
        let scrolls = metrics.scrolls();
        if !scrolls {
            self.drag = None;
        }
        let focus_pos = self.focused_row(rows, content.favourites);
        let width = block_width(content).min(area.width);
        let row_width = if scrolls {
            width.saturating_sub(SCROLLBAR_COLUMNS)
        } else {
            width
        };
        let x = area.x + (area.width - width) / 2;
        self.track = if scrolls && width > 0 && area.height > 0 {
            Rect::new(
                x + width.saturating_sub(SCROLLBAR_COLUMNS),
                area.y,
                SCROLLBAR_COLUMNS,
                area.height,
            )
        } else {
            Rect::default()
        };
        for (offset, (row_idx, row)) in rows
            .iter()
            .enumerate()
            .skip(self.scroll)
            .take(height)
            .enumerate()
        {
            let Ok(offset) = u16::try_from(offset) else {
                break;
            };
            let line = Rect::new(x, area.y + offset, row_width, 1);
            let is_focus = focus_pos == Some(row_idx);
            match row {
                Row::Heading { heading, .. } => {
                    draw_heading(frame, line, row, highlight, is_focus, ctx);
                    self.hits.push(Hit {
                        row: line,
                        mark: Rect::default(),
                        target: HitTarget::Heading(*heading),
                    });
                }
                Row::Gap => {}
                Row::Item(variant) => {
                    draw_item(frame, line, *variant, highlight, is_focus, content, ctx);
                    self.hits.push(Hit {
                        row: line,
                        mark: Rect::new(x + draw::MARKS_OFFSET, line.y, draw::MARKS_CELLS, 1)
                            .intersection(line),
                        target: HitTarget::Item(*variant),
                    });
                }
            }
        }
        scrollbar::draw(frame, self.track, metrics, ctx);
    }
}

#[cfg(test)]
mod tests;
