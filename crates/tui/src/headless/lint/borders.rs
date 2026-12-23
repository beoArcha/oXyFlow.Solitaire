//! The rule for text that touches the border of a pane, from the inside or from beside it, or
//! runs over it.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::rules::{is_covered, push_warning};
use super::{LayoutWarning, LintCode, LintInput};
use crate::headless::trace::{TraceEntry, TraceRole};
use crate::widgets::text::columns_of;

const fn is_text(role: TraceRole) -> bool {
    match role {
        TraceRole::Text | TraceRole::Status | TraceRole::Footer => true,
        TraceRole::Column
        | TraceRole::Modal
        | TraceRole::Tooltip
        | TraceRole::Pane
        | TraceRole::Aura => false,
    }
}

/// The cells of `row` from its first drawn symbol to its last one; `None` for a blank row.
fn written(buffer: &Buffer, row: Rect) -> Option<Rect> {
    let row = row.intersection(buffer.area);
    let mut drawn =
        (row.left()..row.right()).filter(|x| !buffer[(*x, row.y)].symbol().trim().is_empty());
    let first = drawn.next()?;
    let last = drawn.next_back().unwrap_or(first);
    let end = last.saturating_add(columns_of(buffer[(last, row.y)].symbol()));
    Some(Rect::new(first, row.y, end - first, 1))
}

fn touches(text: Rect, pane: Rect) -> bool {
    let beside_a_side = !pane.is_empty() && (pane.top()..pane.bottom()).contains(&text.y);
    let borders = [pane.left(), pane.right().saturating_sub(1)];
    beside_a_side
        && borders
            .iter()
            .any(|border| text.left() <= border.saturating_add(1) && text.right() >= *border)
}

pub(super) fn text_touches_border(input: &LintInput<'_>, out: &mut Vec<LayoutWarning>) {
    if is_covered(input) {
        return;
    }
    let entries = &input.trace.entries;
    let panes: Vec<&TraceEntry> = entries.iter().filter(|entry| entry.bordered).collect();
    for entry in entries.iter().filter(|entry| is_text(entry.role)) {
        for text in entry
            .rect
            .rows()
            .filter_map(|row| written(input.buffer, row))
        {
            for pane in panes.iter().filter(|pane| touches(text, pane.rect)) {
                push_warning(
                    out,
                    LintCode::TextTouchesBorder,
                    text,
                    input.frame_id,
                    format!(
                        "{:?} `{}` has no free cell to the border of pane `{}`",
                        entry.role, entry.tag, pane.tag
                    ),
                );
            }
        }
    }
}
