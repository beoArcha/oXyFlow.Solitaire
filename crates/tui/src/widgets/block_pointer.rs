//! The MS-DOS style block pointer: the cell under the mouse with its colors swapped.

use ratatui::buffer::Buffer;
use ratatui::text::Span;

use crate::mouse::contains;

/// Swaps the foreground and background of `cell`, leaving two-cell characters whole.
pub fn draw(buf: &mut Buffer, cell: Option<(u16, u16)>) {
    let Some((x, y)) = cell.filter(|&cell| contains(buf.area, cell)) else {
        return;
    };
    if spans_wide(buf, x, y) {
        return;
    }
    let target = &mut buf[(x, y)];
    std::mem::swap(&mut target.fg, &mut target.bg);
}

fn spans_wide(buf: &Buffer, x: u16, y: u16) -> bool {
    let width = |cell: (u16, u16)| Span::raw(buf[cell].symbol()).width();
    width((x, y)) != 1 || (x > 0 && width((x - 1, y)) > 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;
    use ratatui::style::{Color, Style};

    fn buffer(lines: &[&str]) -> Buffer {
        let mut buf = Buffer::empty(Rect::new(0, 0, 8, 2));
        for (y, line) in lines.iter().enumerate() {
            buf.set_string(
                0,
                u16::try_from(y).unwrap_or_default(),
                line,
                Style::default().fg(Color::Yellow).bg(Color::Blue),
            );
        }
        buf
    }

    #[test]
    fn swaps_only_the_pointer_cell() {
        let mut buf = buffer(&["abcdefgh", "ijklmnop"]);
        draw(&mut buf, Some((3, 1)));
        assert_eq!(buf[(3, 1)].fg, Color::Blue);
        assert_eq!(buf[(3, 1)].bg, Color::Yellow);
        assert_eq!(buf[(3, 1)].symbol(), "l");
        for cell in &buf.content {
            if cell != &buf[(3, 1)] {
                assert_eq!(cell.fg, Color::Yellow);
                assert_eq!(cell.bg, Color::Blue);
            }
        }
    }

    #[test]
    fn nothing_is_swapped_without_a_cell_or_inside_a_wide_character() {
        let mut buf = buffer(&["a漢cdefg", "ijklmnop"]);
        let before = buf.clone();
        draw(&mut buf, None);
        assert_eq!(buf, before);
        draw(&mut buf, Some((1, 0)));
        assert_eq!(buf, before);
        draw(&mut buf, Some((2, 0)));
        assert_eq!(buf, before);
    }

    #[test]
    fn a_cell_outside_the_frame_is_ignored() {
        let mut buf = buffer(&["abcdefgh", "ijklmnop"]);
        draw(&mut buf, Some((8, 0)));
        draw(&mut buf, Some((0, 2)));
        for cell in &buf.content {
            assert_eq!(cell.fg, Color::Yellow);
            assert_eq!(cell.bg, Color::Blue);
        }
    }
}
