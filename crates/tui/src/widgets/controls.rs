//! The parts every screen and window shares: the key line, the button and the headings. Each has
//! one form, so a key, a button or a title looks the same everywhere and reads without color.

pub mod button;
pub mod heading;
pub mod keys;

use crate::theme::Token;

/// What a part is drawn on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ground {
    /// The background of a full screen.
    Screen,
    /// The surface of a window.
    Window,
}

impl Ground {
    const fn token(self) -> Token {
        match self {
            Self::Screen => Token::Background,
            Self::Window => Token::Surface,
        }
    }
}

#[cfg(test)]
mod tests;
