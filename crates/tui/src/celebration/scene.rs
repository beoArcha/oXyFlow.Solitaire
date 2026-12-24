//! The colors of the parts of a scene that stay in place while it plays.

use ratatui::layout::Rect;

use crate::theme::Token;

/// A part of the picture with a color of its own, in cells from its top left corner. What no area
/// covers has the accent color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneArea {
    pub cells: Rect,
    pub token: Token,
}

impl SceneArea {
    pub(super) const fn new(cells: Rect, token: Token) -> Self {
        Self { cells, token }
    }
}
