//! The settings preview pane as text: its lines blanked out, or its cells with colours.

use ratatui::buffer::Buffer;
use ratatui::layout::Position;

use crate::theme::Theme;

use super::pane_bounds;

/// The lines of `buffer` with the preview pane of the settings screen blanked.
pub fn lines_without_pane(buffer: &Buffer, theme: &Theme) -> Vec<String> {
    let pane = pane_bounds(buffer, theme).unwrap_or_default();
    let area = buffer.area;
    (0..area.height)
        .map(|y| {
            (0..area.width)
                .map(|x| {
                    if pane.contains(Position::new(x, y)) {
                        " "
                    } else {
                        buffer[(x, y)].symbol()
                    }
                })
                .collect()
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
