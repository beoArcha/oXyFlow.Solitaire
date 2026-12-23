//! The screen and settings preview pane as text: skipping continuation cells of two-cell wide
//! characters so wide text reads cleanly without inserted spaces.

use ratatui::buffer::Buffer;
use ratatui::layout::Position;

use crate::theme::Theme;
use crate::widgets::text;

use super::pane_bounds;

/// The lines of `buffer`, advancing by each symbol's display width so two-cell wide characters do
/// not leave their trailing continuation cell as a spurious space.
pub fn buffer_lines(buffer: &Buffer) -> Vec<String> {
    let area = buffer.area;
    (0..area.height)
        .map(|y| {
            let mut line = String::with_capacity(usize::from(area.width));
            let mut x = 0_u16;
            while x < area.width {
                let sym = buffer[(x, y)].symbol();
                line.push_str(sym);
                x += u16::try_from(text::width(sym).max(1)).unwrap_or(1);
            }
            line
        })
        .collect()
}

/// The lines of `buffer` with the preview pane of the settings screen blanked.
pub fn lines_without_pane(buffer: &Buffer, theme: &Theme) -> Vec<String> {
    let pane = pane_bounds(buffer, theme).unwrap_or_default();
    let area = buffer.area;
    (0..area.height)
        .map(|y| {
            let mut line = String::with_capacity(usize::from(area.width));
            let mut x = 0_u16;
            while x < area.width {
                if pane.contains(Position::new(x, y)) {
                    line.push(' ');
                    x += 1;
                } else {
                    let sym = buffer[(x, y)].symbol();
                    line.push_str(sym);
                    x += u16::try_from(text::width(sym).max(1)).unwrap_or(1);
                }
            }
            line
        })
        .collect()
}

/// Every cell of the preview pane with its colours, row by row: two panes are equal when they look
/// the same.
pub fn pane_cells(buffer: &Buffer, theme: &Theme) -> Vec<String> {
    let pane = pane_bounds(buffer, theme).unwrap_or_default();
    (pane.top()..pane.bottom())
        .flat_map(|y| (pane.left()..pane.right()).map(move |x| (x, y)))
        .map(|(x, y)| {
            let cell = &buffer[(x, y)];
            format!("{}|{:?}|{:?}", cell.symbol(), cell.fg, cell.bg)
        })
        .collect()
}

/// Characters of `line` whose display column starts in `[from, to)`, measured in terminal cells.
pub fn slice_cells(line: &str, from: usize, to: usize) -> String {
    let mut out = String::new();
    let mut col = 0_usize;
    for ch in line.chars() {
        let w = text::char_width(ch).max(1);
        if col >= to {
            break;
        }
        if col >= from {
            out.push(ch);
        }
        col += w;
    }
    out
}

/// The character drawn at display column `target` in `line`, or `None` if `target` falls inside
/// the trailing half of a wide character or past the end of the line.
pub fn char_at_cell(line: &str, target: usize) -> Option<char> {
    let mut col = 0_usize;
    for ch in line.chars() {
        if col == target {
            return Some(ch);
        }
        let w = text::char_width(ch).max(1);
        if col + w > target {
            return None;
        }
        col += w;
    }
    None
}

/// Whether `needle` appears in `rendered` lines, allowing line wraps inside unspaced wide text.
pub fn contains_wrapped(rendered: &str, needle: &str) -> bool {
    let norm = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    if norm(rendered).contains(&norm(needle)) {
        return true;
    }
    if text::width(needle) == needle.chars().count() {
        return false;
    }
    let compact = |s: &str| s.split_whitespace().collect::<String>();
    compact(rendered).contains(&compact(needle))
}
