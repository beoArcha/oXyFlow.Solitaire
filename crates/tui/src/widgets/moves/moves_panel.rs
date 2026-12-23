//! Drawing of the possible moves panel: the framed list, its wrapped labels and reasons, and the
//! rows that take a click.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Span;
use ratatui::widgets::Widget;

use super::super::guide::{FRAME_ROWS, SIDE, draw_titled_frame, wrapped_lines};
use super::{MoveEntry, PanelMap, entry_head, entry_style, row_text, unavailable_style};
use crate::action::BoardCommand;
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::mouse::contains;
use crate::screens::ViewCtx;
use crate::screens::focus::marker;
#[cfg(feature = "dev")]
use crate::widgets::text::columns_of;
use crate::widgets::text::{width as text_width, wrap};

/// Columns a continuation row of a label or reason is indented under the text.
fn indent(ctx: &ViewCtx<'_>) -> usize {
    text_width(marker(ctx, false)) + 2
}

fn reason_lines(reason: &str, width: usize, ctx: &ViewCtx<'_>) -> Vec<String> {
    wrapped_lines(&" ".repeat(indent(ctx)), reason, width)
}

fn label_lines(
    entry: &MoveEntry,
    focused: bool,
    width: usize,
    wrap_labels: bool,
    ctx: &ViewCtx<'_>,
) -> Vec<String> {
    if !wrap_labels {
        return vec![row_text(entry, focused, "", width, ctx)];
    }
    let head = entry_head(entry, focused, "", ctx);
    let head_width = text_width(&head);
    let key_width = text_width(&entry.key);
    let room = width.saturating_sub(head_width + key_width + 1);
    if room == 0 || text_width(&entry.label) <= room {
        return vec![row_text(entry, focused, "", width, ctx)];
    }
    let lines = wrap(&entry.label, room);
    if lines.len() <= 1 {
        return vec![row_text(entry, focused, "", width, ctx)];
    }
    let continuation = " ".repeat(head_width);
    lines
        .into_iter()
        .enumerate()
        .map(|(index, line)| {
            if index == 0 {
                let used = head_width + text_width(&line) + key_width;
                let gap = " ".repeat(width.saturating_sub(used).max(1));
                format!("{head}{line}{gap}{}", entry.key)
            } else {
                format!("{continuation}{line}")
            }
        })
        .collect()
}

/// Columns the panel row of `entry` takes with its whole label.
#[cfg(feature = "dev")]
fn wanted_columns(entry: &MoveEntry, ctx: &ViewCtx<'_>) -> u16 {
    let bare = MoveEntry {
        label: String::new(),
        ..entry.clone()
    };
    columns_of(&row_text(&bare, false, "", 0, ctx)).saturating_add(columns_of(&entry.label))
}

struct PanelLayout {
    width: usize,
    wrap_labels: bool,
    reasons: bool,
}

impl PanelLayout {
    fn new(entries: &[MoveEntry], rows: usize, width: usize, ctx: &ViewCtx<'_>) -> Self {
        let wrapped: usize = entries
            .iter()
            .map(|entry| label_lines(entry, false, width, true, ctx).len())
            .sum();
        let wrap_labels = wrapped <= rows;
        let entry_rows = if wrap_labels { wrapped } else { entries.len() };
        let reason_rows: usize = entries
            .iter()
            .filter(|entry| !entry.active)
            .filter_map(|entry| entry.reason.as_deref())
            .map(|reason| reason_lines(reason, width, ctx).len())
            .sum();
        Self {
            width,
            wrap_labels,
            reasons: entry_rows + reason_rows <= rows,
        }
    }
}

/// Whether every inactive entry can show its wrapped reason in `rows` rows, with the labels
/// wrapped when all of them fit.
pub fn reasons_fit(entries: &[MoveEntry], rows: usize, width: usize, ctx: &ViewCtx<'_>) -> bool {
    PanelLayout::new(entries, rows, width, ctx).reasons
}

fn draw_row(buf: &mut Buffer, row: Rect, text: &str, style: Style) {
    Span::styled(text.to_owned(), style).render(row, buf);
}

struct PanelPainter<'a, 'ctx> {
    buf: &'a mut Buffer,
    map: &'a mut PanelMap,
    inner: Rect,
    layout: PanelLayout,
    ctx: &'ctx ViewCtx<'ctx>,
    #[cfg(feature = "dev")]
    any_hovered: bool,
}

impl PanelPainter<'_, '_> {
    fn draw_reasons(&mut self, mut y: u16, reason: &str) -> u16 {
        for line in reason_lines(reason, self.layout.width, self.ctx) {
            if y >= self.inner.bottom() {
                break;
            }
            let row = Rect::new(self.inner.x, y, self.inner.width, 1);
            #[cfg(feature = "dev")]
            crate::headless::trace::record_text("moves_panel", row, columns_of(&line));
            draw_row(self.buf, row, &line, unavailable_style(self.ctx.theme));
            y += 1;
        }
        y
    }

    fn draw_entry(&mut self, y: u16, entry: &MoveEntry, focused: bool) -> u16 {
        let lines = label_lines(
            entry,
            focused,
            self.layout.width,
            self.layout.wrap_labels,
            self.ctx,
        );
        let height = u16::try_from(lines.len()).unwrap_or(u16::MAX);
        let whole = Rect::new(self.inner.x, y, self.inner.width, height);
        let hovered = entry.active && self.ctx.pointer.is_some_and(|cell| contains(whole, cell));
        let style = entry_style(entry, focused, hovered, self.ctx);
        #[cfg(feature = "dev")]
        let wrapped = lines.len() > 1;
        let mut row_y = y;
        for line in &lines {
            let row = Rect::new(self.inner.x, row_y, self.inner.width, 1);
            #[cfg(feature = "dev")]
            {
                let wanted = if wrapped {
                    columns_of(line)
                } else {
                    wanted_columns(entry, self.ctx)
                };
                crate::headless::trace::record_text("moves_panel", row, wanted);
            }
            draw_row(self.buf, row, line, style);
            row_y = row_y.saturating_add(1);
        }
        if entry.active {
            self.map.push_hit(whole, entry.action);
        }
        #[cfg(feature = "dev")]
        {
            self.any_hovered |= hovered;
        }
        let mut next = y.saturating_add(height);
        let reason = entry
            .reason
            .as_deref()
            .filter(|_| self.layout.reasons && !entry.active);
        if let Some(reason) = reason {
            next = self.draw_reasons(next, reason);
        }
        next
    }
}

/// Draws the panel into `area`: the frame with its title, then the entries (wrapped when all of
/// them fit, shortened otherwise) and their wrapped reasons when every reason fits. `focus` is
/// the entry that has the focus. Returns the active rows.
pub fn draw(
    buf: &mut Buffer,
    area: Rect,
    entries: &[MoveEntry],
    focus: Option<usize>,
    ctx: &ViewCtx<'_>,
) -> PanelMap {
    let mut map = PanelMap::default();
    if area.width <= 2 * SIDE || area.height <= FRAME_ROWS {
        return map;
    }
    let hide = primary_key(BoardCommand::Moves).unwrap_or_default();
    let full = tf("board.moves.title", &[("key", &hide)]);
    let name = t("board.moves.window_title");
    draw_titled_frame(buf, area, &full, &name, &hide, ctx);
    let inner = Rect::new(
        area.x + SIDE,
        area.y + 1,
        area.width - 2 * SIDE,
        area.height - FRAME_ROWS,
    );
    let width = usize::from(inner.width);
    let layout = PanelLayout::new(entries, usize::from(inner.height), width, ctx);
    let mut y = inner.y;
    #[cfg(feature = "dev")]
    let any_hovered;
    {
        let mut painter = PanelPainter {
            buf,
            map: &mut map,
            inner,
            layout,
            ctx,
            #[cfg(feature = "dev")]
            any_hovered: false,
        };
        for (index, entry) in entries.iter().enumerate() {
            if y >= inner.bottom() {
                break;
            }
            y = painter.draw_entry(y, entry, focus == Some(index));
        }
        #[cfg(feature = "dev")]
        {
            any_hovered = painter.any_hovered;
        }
    }
    #[cfg(feature = "dev")]
    crate::headless::trace::record(
        crate::headless::trace::TraceEntry::new(
            crate::headless::trace::TraceRole::Pane,
            area,
            area.width,
            focus.is_some(),
        )
        .with_wanted_height(
            u16::try_from(entries.len())
                .unwrap_or(u16::MAX)
                .saturating_add(FRAME_ROWS),
        )
        .with_hovered(any_hovered)
        .with_border()
        .with_tag("moves_panel"),
    );
    map
}

#[cfg(all(test, feature = "dev"))]
#[path = "moves_panel_tests.rs"]
mod tests;
