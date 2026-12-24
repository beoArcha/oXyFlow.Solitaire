//! What the mouse can reach on the last drawn frame, by name.

mod regions;

use ratatui::layout::Rect;
use serde::Serialize;

pub(crate) use self::regions::{Regions, key_name};

/// What a [`Target`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    Pile,
    Card,
    Button,
    /// A row of a menu, a list or a settings tab.
    Entry,
    Tab,
    Slider,
}

/// Something a click reaches, and the cell to click.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Target {
    /// Unique in its frame.
    pub id: String,
    pub kind: TargetKind,
    pub x: u16,
    pub y: u16,
}

impl Target {
    pub(crate) fn new(id: impl Into<String>, kind: TargetKind, (x, y): (u16, u16)) -> Self {
        Self {
            id: id.into(),
            kind,
            x,
            y,
        }
    }
}

/// A terminal cell is about twice as high as it is wide.
const CELL_ASPECT: u32 = 2;

/// The cell in the middle of the part of `rect` that `belongs`: the middle of its bounding box, or
/// the nearest cell to it when something covers the middle. `None` when nothing of it is left.
pub(crate) fn middle_of(rect: Rect, belongs: impl Fn((u16, u16)) -> bool) -> Option<(u16, u16)> {
    let cells: Vec<(u16, u16)> = rect
        .positions()
        .map(|at| (at.x, at.y))
        .filter(|cell| belongs(*cell))
        .collect();
    let left = cells.iter().map(|cell| cell.0).min()?;
    let right = cells.iter().map(|cell| cell.0).max()?;
    let top = cells.iter().map(|cell| cell.1).min()?;
    let bottom = cells.iter().map(|cell| cell.1).max()?;
    let middle = (left + (right - left) / 2, top + (bottom - top) / 2);
    cells.into_iter().min_by_key(|cell| {
        let across = u32::from(cell.0.abs_diff(middle.0));
        let down = u32::from(cell.1.abs_diff(middle.1)) * CELL_ASPECT;
        across * across + down * down
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: Rect = Rect::new(10, 5, 9, 7);

    #[test]
    fn a_free_rectangle_is_clicked_in_its_centre() {
        let cell = middle_of(CARD, |_| true);

        assert_eq!(cell, Some((14, 8)));
    }

    #[test]
    fn a_covered_rectangle_is_clicked_in_the_centre_of_what_shows() {
        let strip = middle_of(CARD, |(_, y)| y < 6);
        let side = middle_of(CARD, |(x, _)| x < 13);

        assert_eq!(strip, Some((14, 5)));
        assert_eq!(side, Some((11, 8)));
    }

    #[test]
    fn a_corner_is_clicked_on_a_cell_of_its_own_and_a_hidden_rectangle_nowhere() {
        let shows = |(x, y): (u16, u16)| x < 13 || y < 6;

        let corner = middle_of(CARD, shows);

        assert!(corner.is_some_and(shows), "{corner:?}");
        assert_eq!(middle_of(CARD, |_| false), None);
    }
}
