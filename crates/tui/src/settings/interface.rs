//! The look of the aura (colour, style, size) and its ring count helper on [`Settings`].

use serde::{Deserialize, Serialize};

use super::Settings;
pub use crate::layout::InterfaceSize;
use crate::theme::Token;

/// The colour of the aura: the theme's own colours, or one theme colour for every halo (the halos
/// still differ by symbol).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuraColour {
    Theme,
    Text,
    Selection,
    Hint,
}

impl AuraColour {
    /// Every colour, in the order of the settings screen.
    pub const ALL: [AuraColour; 4] = [
        AuraColour::Theme,
        AuraColour::Text,
        AuraColour::Selection,
        AuraColour::Hint,
    ];

    /// The token every halo is drawn in; `None` leaves each halo its own token.
    pub const fn token(self) -> Option<Token> {
        match self {
            AuraColour::Theme => None,
            AuraColour::Text => Some(Token::TableText),
            AuraColour::Selection => Some(Token::Selection),
            AuraColour::Hint => Some(Token::Hint),
        }
    }

    /// Localization key of the colour name.
    pub const fn label_key(self) -> &'static str {
        match self {
            AuraColour::Theme => "settings.aura_colour.theme",
            AuraColour::Text => "settings.aura_colour.text",
            AuraColour::Selection => "settings.aura_colour.selection",
            AuraColour::Hint => "settings.aura_colour.hint",
        }
    }
}

/// How the aura is drawn around a card or run: shade symbols, a line frame, or not at all (the `+`
/// and `●` marks on the cards stay).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuraStyle {
    Halo,
    Frame,
    MarksOnly,
}

impl AuraStyle {
    /// Every style, in the order of the settings screen.
    pub const ALL: [AuraStyle; 3] = [AuraStyle::Halo, AuraStyle::Frame, AuraStyle::MarksOnly];

    /// Localization key of the style name.
    pub const fn label_key(self) -> &'static str {
        match self {
            AuraStyle::Halo => "settings.aura_style.halo",
            AuraStyle::Frame => "settings.aura_style.frame",
            AuraStyle::MarksOnly => "settings.aura_style.marks_only",
        }
    }
}

/// How many cells wide the aura is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuraSize {
    Thin,
    Thick,
}

impl AuraSize {
    /// Both sizes, in the order of the settings screen.
    pub const ALL: [AuraSize; 2] = [AuraSize::Thin, AuraSize::Thick];

    /// The number of rings of free cells the aura covers.
    pub const fn rings(self) -> u16 {
        match self {
            AuraSize::Thin => 1,
            AuraSize::Thick => 2,
        }
    }

    /// Localization key of the size name.
    pub const fn label_key(self) -> &'static str {
        match self {
            AuraSize::Thin => "settings.aura_size.thin",
            AuraSize::Thick => "settings.aura_size.thick",
        }
    }
}

impl Settings {
    /// Rings of free cells the player wants around a card for its aura; none when the style shows
    /// only the card marks.
    pub fn aura_rings(&self) -> u16 {
        match self.aura_style {
            AuraStyle::MarksOnly => 0,
            AuraStyle::Halo | AuraStyle::Frame => self.aura_size.rings(),
        }
    }
}
