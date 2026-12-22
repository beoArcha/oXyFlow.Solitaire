//! Clipped cell painting shared by the parts of the card widget.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::Style;

use crate::widgets::text::{char_width, columns_of, take_cells};

pub(super) struct Painter<'a> {
    pub(super) buf: &'a mut Buffer,
    pub(super) clip: Rect,
}

impl Painter<'_> {
    pub(super) fn put(&mut self, x: u16, y: u16, symbol: &str, style: Style) {
        if !self.clip.contains(Position::new(x, y)) {
            return;
        }
        if let Some(cell) = self.buf.cell_mut((x, y)) {
            cell.set_symbol(symbol).set_style(style);
        }
    }

    pub(super) fn text(&mut self, x: u16, y: u16, text: &str, style: Style) {
        let clip = self.clip.intersection(self.buf.area);
        if y < clip.top() || y >= clip.bottom() || x >= clip.right() {
            return;
        }
        let mut at = x;
        let mut start_byte = text.len();
        for (byte, ch) in text.char_indices() {
            let w = u16::try_from(char_width(ch)).unwrap_or(1);
            if at >= clip.left() {
                start_byte = byte;
                break;
            }
            if at.saturating_add(w) > clip.left() {
                self.put(clip.left(), y, " ", style);
                at = at.saturating_add(w);
                start_byte = byte + ch.len_utf8();
                break;
            }
            at = at.saturating_add(w);
        }
        if at >= clip.right() || start_byte >= text.len() {
            return;
        }
        let visible = &text[start_byte..];
        let room = usize::from(clip.right().saturating_sub(at));
        let fitted = take_cells(visible, room);
        let (end_x, _) = self.buf.set_stringn(at, y, fitted, room, style);
        if fitted.len() < visible.len() && end_x < clip.right() {
            self.put(end_x, y, " ", style);
        }
    }

    pub(super) fn fill(&mut self, area: Rect, symbol: &str, style: Style) {
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                self.put(x, y, symbol, style);
            }
        }
    }
}

pub(super) fn centered(area: Rect, text: &str) -> u16 {
    area.x + area.width.saturating_sub(columns_of(text)) / 2
}
