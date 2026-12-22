//! Suit pictograms as tables of rows, in three scales and two symbol sets. The Unicode rows use
//! only WGL4 block characters, the ASCII rows only printable ASCII; the four shapes of a deck differ
//! in both sets, so the suit reads without color.

mod french;
mod latin;

use oxysol_core::Suit;

use crate::card_style::{Pictograms, suit_index};

/// Size class of the card centre, chosen from the interior of the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scale {
    Large,
    Medium,
    Small,
}

pub(super) type Rows = &'static [&'static str];

/// The four suits of one scale; the order is clubs, diamonds, hearts, spades.
type Shapes = [Rows; 4];

struct Pictures {
    large: Shapes,
    medium: Shapes,
    small: Shapes,
}

struct Set {
    unicode: Pictures,
    ascii: Pictures,
}

impl Scale {
    pub(super) const fn suit_height(self) -> u16 {
        match self {
            Self::Large => 4,
            Self::Medium => 3,
            Self::Small => 2,
        }
    }

    pub(super) const fn suit_width(self) -> u16 {
        match self {
            Self::Large => 7,
            Self::Medium => 5,
            Self::Small => 5,
        }
    }
}

/// The rows of a suit pictogram.
pub(super) fn suit_art(pictograms: Pictograms, scale: Scale, suit: Suit, unicode: bool) -> Rows {
    let set = match pictograms {
        Pictograms::French => &french::FRENCH,
        Pictograms::Latin => &latin::LATIN,
    };
    let pictures = if unicode { &set.unicode } else { &set.ascii };
    let shapes = match scale {
        Scale::Large => &pictures.large,
        Scale::Medium => &pictures.medium,
        Scale::Small => &pictures.small,
    };
    shapes[suit_index(suit)]
}
