//! Pure composition of multiple Ratatui cell buffers with caption rows into one strip buffer.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};

use crate::Rgb;

/// One cell buffer tile and its caption line inside a composite strip.
#[derive(Debug, Clone)]
pub struct StripTile {
    pub buffer: Buffer,
    pub label: String,
}

/// Grid spacing and background colors for [`compose_strip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripLayout {
    pub columns: u16,
    pub gap_cols: u16,
    pub gap_rows: u16,
    pub pad_cols: u16,
    pub pad_rows: u16,
    pub fg: Rgb,
    pub bg: Rgb,
}

/// Joins `tiles` in reading order into a single [`Buffer`] with a centered label row beneath each
/// tile. Returns an empty `0x0` buffer when `tiles` is empty.
pub fn compose_strip(tiles: &[StripTile], layout: StripLayout) -> Buffer {
    if tiles.is_empty() {
        return Buffer::empty(Rect::new(0, 0, 0, 0));
    }
    let tile_w = tiles
        .iter()
        .map(|tile| tile.buffer.area.width)
        .max()
        .unwrap_or(0);
    let tile_h = tiles
        .iter()
        .map(|tile| tile.buffer.area.height)
        .max()
        .unwrap_or(0);
    let cols_per_row = usize::from(layout.columns.max(1)).min(tiles.len());
    let rows = tiles.len().div_ceil(cols_per_row);
    let cell_h = tile_h.saturating_add(1);
    let total_w = u16::try_from(cols_per_row)
        .unwrap_or(u16::MAX)
        .saturating_mul(tile_w)
        .saturating_add(
            u16::try_from(cols_per_row.saturating_sub(1))
                .unwrap_or(u16::MAX)
                .saturating_mul(layout.gap_cols),
        )
        .saturating_add(layout.pad_cols.saturating_mul(2));
    let total_h = u16::try_from(rows)
        .unwrap_or(u16::MAX)
        .saturating_mul(cell_h)
        .saturating_add(
            u16::try_from(rows.saturating_sub(1))
                .unwrap_or(u16::MAX)
                .saturating_mul(layout.gap_rows),
        )
        .saturating_add(layout.pad_rows.saturating_mul(2));

    let label_style = Style::default()
        .fg(Color::Rgb(layout.fg.0, layout.fg.1, layout.fg.2))
        .bg(Color::Rgb(layout.bg.0, layout.bg.1, layout.bg.2));
    let mut canvas = Buffer::empty(Rect::new(0, 0, total_w, total_h));
    for cell in &mut canvas.content {
        cell.set_style(label_style);
    }

    for (index, tile) in tiles.iter().enumerate() {
        let col = index % cols_per_row;
        let row = index / cols_per_row;
        let x0 = layout.pad_cols.saturating_add(
            u16::try_from(col)
                .unwrap_or(u16::MAX)
                .saturating_mul(tile_w.saturating_add(layout.gap_cols)),
        );
        let y0 = layout.pad_rows.saturating_add(
            u16::try_from(row)
                .unwrap_or(u16::MAX)
                .saturating_mul(cell_h.saturating_add(layout.gap_rows)),
        );
        blit(&mut canvas, &tile.buffer, x0, y0);
        write_centered_label(
            &mut canvas,
            x0,
            y0.saturating_add(tile_h),
            tile_w,
            &tile.label,
            label_style,
        );
    }
    canvas
}

fn blit(dst: &mut Buffer, src: &Buffer, x0: u16, y0: u16) {
    let area = src.area;
    for dy in 0..area.height {
        for dx in 0..area.width {
            let target_x = x0.saturating_add(dx);
            let target_y = y0.saturating_add(dy);
            if target_x < dst.area.width && target_y < dst.area.height {
                dst[(target_x, target_y)] = src[(area.x + dx, area.y + dy)].clone();
            }
        }
    }
}

fn write_centered_label(dst: &mut Buffer, x0: u16, y: u16, width: u16, label: &str, style: Style) {
    if y >= dst.area.height || width == 0 {
        return;
    }
    let text_chars: Vec<char> = label.chars().take(usize::from(width)).collect();
    let offset = width.saturating_sub(u16::try_from(text_chars.len()).unwrap_or(width)) / 2;
    for (idx, ch) in text_chars.into_iter().enumerate() {
        let x = x0
            .saturating_add(offset)
            .saturating_add(u16::try_from(idx).unwrap_or(u16::MAX));
        if x < dst.area.width {
            dst[(x, y)].set_char(ch).set_style(style);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled_tile(width: u16, height: u16, ch: char, label: &str) -> StripTile {
        let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
        for cell in &mut buffer.content {
            cell.set_char(ch);
        }
        StripTile {
            buffer,
            label: label.to_owned(),
        }
    }

    #[test]
    fn empty_strip_is_zero_sized() {
        let layout = StripLayout {
            columns: 2,
            gap_cols: 1,
            gap_rows: 1,
            pad_cols: 1,
            pad_rows: 1,
            fg: Rgb(255, 255, 255),
            bg: Rgb(0, 0, 0),
        };
        let buffer = compose_strip(&[], layout);
        assert_eq!(buffer.area, Rect::new(0, 0, 0, 0));
    }

    #[test]
    fn strip_arranges_tiles_in_reading_order_with_labels() {
        let tiles = vec![
            filled_tile(4, 2, 'A', "f0"),
            filled_tile(4, 2, 'B', "f1"),
            filled_tile(4, 2, 'C', "f2"),
        ];
        let layout = StripLayout {
            columns: 2,
            gap_cols: 2,
            gap_rows: 1,
            pad_cols: 1,
            pad_rows: 1,
            fg: Rgb(200, 200, 200),
            bg: Rgb(10, 10, 10),
        };
        let buffer = compose_strip(&tiles, layout);
        assert_eq!(buffer.area, Rect::new(0, 0, 12, 9));
        assert_eq!(buffer[(1, 1)].symbol(), "A");
        assert_eq!(buffer[(7, 1)].symbol(), "B");
        assert_eq!(buffer[(1, 5)].symbol(), "C");
        let row_label_0: String = (1..5).map(|x| buffer[(x, 3)].symbol()).collect();
        assert_eq!(row_label_0, " f0 ");
        let row_label_1: String = (7..11).map(|x| buffer[(x, 3)].symbol()).collect();
        assert_eq!(row_label_1, " f1 ");
        let row_label_2: String = (1..5).map(|x| buffer[(x, 7)].symbol()).collect();
        assert_eq!(row_label_2, " f2 ");
    }
}
