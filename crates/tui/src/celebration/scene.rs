//! The colors of the parts of a scene, and the frames in which a part is at its place.

use ratatui::layout::Rect;

use crate::theme::Token;

/// A part of the picture with a color of its own, in cells from its top left corner. What no area
/// covers has the accent color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneArea {
    pub cells: Rect,
    pub token: Token,
    first_frame: usize,
    last_frame: usize,
}

impl SceneArea {
    pub(super) const fn new(cells: Rect, token: Token) -> Self {
        Self {
            cells,
            token,
            first_frame: 0,
            last_frame: usize::MAX,
        }
    }

    /// The same area, colored only from frame `first` to frame `last`: a part that moves needs an
    /// area for each of its places.
    pub(super) const fn during(self, first: usize, last: usize) -> Self {
        Self {
            first_frame: first,
            last_frame: last,
            ..self
        }
    }

    /// Whether the area has its color in the frame at `index`.
    pub const fn covers(&self, index: usize) -> bool {
        self.first_frame <= index && index <= self.last_frame
    }
}
