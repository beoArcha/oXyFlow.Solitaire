//! Documented 16-color contrast exceptions: pairs that keep a lower-than-target ratio on the
//! reference ANSI-16 palette, each with its exact scope and reason. The theme tests read this list
//! instead of lowering a limit.

use oxysol_core::Suit;

use super::{ThemeId, Token};
use crate::settings::{CardFaceTint, ColorVision};

const FIXED_LIGHT_TINTS: [CardFaceTint; 3] = [
    CardFaceTint::White,
    CardFaceTint::Ivory,
    CardFaceTint::LightGrey,
];
const DARK_FRAMELESS_THEMES: [ThemeId; 3] = [ThemeId::Dark, ThemeId::Dracula, ThemeId::Monokai];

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
pub(crate) enum ThemeScope {
    Any,
    These(&'static [ThemeId]),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum VisionScope {
    Any,
    Not(ColorVision),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum LowVisionScope {
    Any,
    Off,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum PairScope {
    FieldEdge,
    FixedLightFaceInk,
    ThemeFaceInkAtSeven,
}

/// One documented exception from the 16-color pair limits.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ansi16Exception {
    pub(crate) theme: ThemeScope,
    pub(crate) vision: VisionScope,
    pub(crate) low_vision: LowVisionScope,
    pub(crate) pair: PairScope,
    pub(crate) reason: &'static str,
}

/// The complete list of documented 16-color exceptions.
pub(crate) const ANSI16_EXCEPTIONS: [Ansi16Exception; 3] = [
    Ansi16Exception {
        theme: ThemeScope::These(&DARK_FRAMELESS_THEMES),
        vision: VisionScope::Not(ColorVision::Monochrome),
        low_vision: LowVisionScope::Off,
        pair: PairScope::FieldEdge,
        reason: "Dark, Dracula and Monokai draw no field frame; at 16 colors felt and background are both named Black, and no named color stays 3:1 from Black while White table text reaches 7:1 in low vision.",
    },
    Ansi16Exception {
        theme: ThemeScope::Any,
        vision: VisionScope::Any,
        low_vision: LowVisionScope::Any,
        pair: PairScope::FixedLightFaceInk,
        reason: "On the White, Ivory and Light Grey fixed faces only named Black reaches 7:1; it is already the black suit and the spade, so red and the other four-color suits stay distinct and documented.",
    },
    Ansi16Exception {
        theme: ThemeScope::Any,
        vision: VisionScope::Any,
        low_vision: LowVisionScope::Any,
        pair: PairScope::ThemeFaceInkAtSeven,
        reason: "On the theme's white card face at a 7:1 target only named Black reaches 7:1; it is already CardBlack and the spade, so CardRed and the other four-color suits stay distinct and documented.",
    },
];

impl ThemeScope {
    fn matches(self, theme: ThemeId) -> bool {
        match self {
            Self::Any => true,
            Self::These(themes) => themes.contains(&theme),
        }
    }
}

impl VisionScope {
    fn matches(self, vision: ColorVision) -> bool {
        match self {
            Self::Any => true,
            Self::Not(excluded) => vision != excluded,
        }
    }
}

impl LowVisionScope {
    fn matches(self, low_vision: bool) -> bool {
        match self {
            Self::Any => true,
            Self::Off => !low_vision,
        }
    }
}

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
            Self::FieldEdge => matches!(pair, Ansi16Pair::FieldEdge),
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

/// The exception for this pair and mode, if the documented list covers it.
pub(crate) fn matching_exception(
    theme: ThemeId,
    vision: ColorVision,
    low_vision: bool,
    target: f32,
    pair: Ansi16Pair,
) -> Option<(usize, &'static Ansi16Exception)> {
    ANSI16_EXCEPTIONS.iter().enumerate().find(|(_, entry)| {
        entry.theme.matches(theme)
            && entry.vision.matches(vision)
            && entry.low_vision.matches(low_vision)
            && entry.pair.matches(pair, target)
    })
}
