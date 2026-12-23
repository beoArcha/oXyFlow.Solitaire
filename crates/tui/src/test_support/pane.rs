//! Where the preview pane of the settings screen sits in the cell buffer.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::settings::CardBack;
use crate::theme::{Theme, Token};
use crate::widgets::text;

use super::buffer_lines;

fn find_pane_title(buffer: &Buffer) -> Option<(u16, u16, u16)> {
    let title = crate::i18n::t("settings.pane.title");
    let width = u16::try_from(text::width(&title)).ok()?;
    let area = buffer.area;
    buffer_lines(buffer)
        .into_iter()
        .enumerate()
        .find_map(|(i, row)| {
            let byte = row.find(&*title)?;
            let col = area.left() + u16::try_from(text::width(&row[..byte])).ok()?;
            let y = area.top() + u16::try_from(i).ok()?;
            Some((col, y, width))
        })
}

fn same_bg_pane_bounds(buffer: &Buffer, theme: &Theme) -> Option<Rect> {
    let (title_x, title_y, title_w) = find_pane_title(buffer)?;
    let back_bgs = [CardBack::Theme, CardBack::Monokai, CardBack::Dracula].map(|back| {
        theme
            .card_back_style(back, (Token::CardBackMark, Token::CardBack))
            .bg
    });
    let area = buffer.area;
    let back = ((title_y + 1)..area.bottom())
        .flat_map(|y| (area.left()..area.right()).map(move |x| (x, y)))
        .filter(|(x, y)| back_bgs.contains(&Some(buffer[(*x, *y)].bg)))
        .fold(None, |bounds: Option<Rect>, (x, y)| {
            let cell = Rect::new(x, y, 1, 1);
            Some(bounds.map_or(cell, |bounds| bounds.union(cell)))
        })?;
    let rings = back.top().saturating_sub(title_y + 1);
    let left = back.left().saturating_sub(rings + 1).min(title_x);
    let right = (2 * title_x + title_w)
        .saturating_sub(left)
        .min(area.right())
        .max(title_x + title_w);
    let bottom = (back.bottom() + rings + 1).min(area.bottom());
    Some(Rect::new(
        left,
        title_y,
        right.saturating_sub(left),
        bottom.saturating_sub(title_y),
    ))
}

/// The bounding box of the cells on the table colour of `theme`: the preview pane of the settings
/// screen, the only part of that screen on the table colour. `None` when no cell is.
pub fn pane_bounds(buffer: &Buffer, theme: &Theme) -> Option<Rect> {
    let table = theme.style(Token::TableText, Token::Table).bg;
    let background = theme.style(Token::Text, Token::Background).bg;
    if table == background {
        return same_bg_pane_bounds(buffer, theme);
    }
    let area = buffer.area;
    let cells = (0..area.height)
        .flat_map(|y| (0..area.width).map(move |x| (x, y)))
        .filter(|(x, y)| table == Some(buffer[(*x, *y)].bg));
    cells.fold(None, |bounds: Option<Rect>, (x, y)| {
        let cell = Rect::new(x, y, 1, 1);
        Some(bounds.map_or(cell, |bounds| bounds.union(cell)))
    })
}
