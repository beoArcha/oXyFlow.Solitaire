//! Small display and menu mode enums stored in [`Settings`](super::Settings).

use oxysol_core::GameFamily;
use serde::{Deserialize, Serialize};

/// How cards and markers are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GlyphMode {
    Font,
    Unicode,
    Ascii,
}

/// Color mode: detected from the terminal or forced by the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorMode {
    Auto,
    Ansi16,
    Ansi256,
    TrueColor,
}

/// Which halos the board draws: all three (focus, carried run, drop targets), or only the focus.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuraMode {
    #[default]
    Full,
    FocusOnly,
}

/// A collapsible group in the game menu: the favourites group or a game family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameGroup {
    Favourites,
    Klondike,
    Spider,
    FreeCell,
    Pyramid,
    Yukon,
    Scorpion,
    Golf,
    TriPeaks,
}

impl GameGroup {
    /// The menu group for a game family.
    pub const fn from_family(family: GameFamily) -> Self {
        match family {
            GameFamily::Klondike => Self::Klondike,
            GameFamily::Spider => Self::Spider,
            GameFamily::FreeCell => Self::FreeCell,
            GameFamily::Pyramid => Self::Pyramid,
            GameFamily::Yukon => Self::Yukon,
            GameFamily::Scorpion => Self::Scorpion,
            GameFamily::Golf => Self::Golf,
            GameFamily::TriPeaks => Self::TriPeaks,
        }
    }
}

impl From<GameFamily> for GameGroup {
    fn from(family: GameFamily) -> Self {
        Self::from_family(family)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn from_family_maps_every_game_family_to_a_distinct_group() {
        let mut groups = HashSet::new();
        for family in GameFamily::ALL {
            let group = GameGroup::from_family(family);
            assert_ne!(group, GameGroup::Favourites, "{family:?}");
            assert_eq!(GameGroup::from(family), group, "{family:?}");
            assert!(groups.insert(group), "duplicate group for {family:?}");
        }
        assert_eq!(groups.len(), GameFamily::ALL.len());
    }
}
