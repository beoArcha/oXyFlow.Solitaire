//! Documented 16-color contrast exceptions: pairs that keep a lower-than-target ratio on the
//! reference ANSI-16 palette, each with its exact scope and reason. The theme tests read this list
//! instead of lowering a limit.

use oxysol_core::Suit;

use super::Token;
use crate::settings::CardFaceTint;

const FIXED_LIGHT_TINTS: [CardFaceTint; 3] = [
    CardFaceTint::White,
    CardFaceTint::Ivory,
    CardFaceTint::LightGrey,
];

/// A card-face ink in the two-suit or four-color deck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FaceInk {
    TwoSuitRed,
    TwoSuitBlack,
    FourColor(Suit),
}

/// The pair a 16-color test is checking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ansi16Pair {
    Tokens(Token, Token),
    FieldEdge,
    FixedCardFace { tint: CardFaceTint, ink: FaceInk },
    ThemeCardFace { ink: FaceInk },
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum PairScope {
    FixedLightFaceInk,
    ThemeFaceInkAtSeven,
}

/// One documented exception from the 16-color pair limits.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ansi16Exception {
    pub(crate) pair: PairScope,
    pub(crate) reason: &'static str,
}

/// The complete list of documented 16-color exceptions.
pub(crate) const ANSI16_EXCEPTIONS: [Ansi16Exception; 2] = [
    Ansi16Exception {
        pair: PairScope::FixedLightFaceInk,
        reason: "On the White, Ivory and Light Grey fixed faces only named Black reaches 7:1; it is already the black suit and the spade, so red and the other four-color suits stay distinct and documented.",
    },
    Ansi16Exception {
        pair: PairScope::ThemeFaceInkAtSeven,
        reason: "On the theme's white card face at a 7:1 target only named Black reaches 7:1; it is already CardBlack and the spade, so CardRed and the other four-color suits stay distinct and documented.",
    },
];

fn is_light_fixed_tint(tint: CardFaceTint) -> bool {
    FIXED_LIGHT_TINTS.contains(&tint)
}

fn is_red_or_four_color_except_spades(ink: FaceInk) -> bool {
    match ink {
        FaceInk::TwoSuitRed => true,
        FaceInk::TwoSuitBlack | FaceInk::FourColor(Suit::Spades) => false,
        FaceInk::FourColor(Suit::Hearts)
        | FaceInk::FourColor(Suit::Diamonds)
        | FaceInk::FourColor(Suit::Clubs) => true,
    }
}

impl PairScope {
    fn matches(self, pair: Ansi16Pair, target: f32) -> bool {
        match self {
            Self::FixedLightFaceInk => match pair {
                Ansi16Pair::FixedCardFace { tint, ink } => {
                    is_light_fixed_tint(tint) && is_red_or_four_color_except_spades(ink)
                }
                Ansi16Pair::Tokens(first, second) => {
                    let _ = (first, second);
                    false
                }
                Ansi16Pair::FieldEdge => false,
                Ansi16Pair::ThemeCardFace { ink } => {
                    let _ = ink;
                    false
                }
            },
            Self::ThemeFaceInkAtSeven => match pair {
                Ansi16Pair::ThemeCardFace { ink } => {
                    target >= 7.0 && is_red_or_four_color_except_spades(ink)
                }
                Ansi16Pair::Tokens(first, second) => {
                    first == Token::CardRed && second == Token::CardFace && target >= 7.0
                }
                Ansi16Pair::FieldEdge => false,
                Ansi16Pair::FixedCardFace { tint, ink } => {
                    let _ = (tint, ink);
                    false
                }
            },
        }
    }
}

/// The exception for this pair at `target`, if the documented list covers it.
pub(crate) fn matching_exception(target: f32, pair: Ansi16Pair) -> Option<usize> {
    ANSI16_EXCEPTIONS
        .iter()
        .position(|entry| entry.pair.matches(pair, target))
}
