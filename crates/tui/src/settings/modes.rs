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

    /// The saved text of every group, exactly as the settings of the versions before P8-82 stored
    /// it. An unknown text makes the whole settings unreadable, so none of these may ever move.
    const SAVED: [(&str, GameGroup); 9] = [
        ("favourites", GameGroup::Favourites),
        ("klondike", GameGroup::Klondike),
        ("spider", GameGroup::Spider),
        ("free_cell", GameGroup::FreeCell),
        ("pyramid", GameGroup::Pyramid),
        ("yukon", GameGroup::Yukon),
        ("scorpion", GameGroup::Scorpion),
        ("golf", GameGroup::Golf),
        ("tri_peaks", GameGroup::TriPeaks),
    ];

    #[test]
    fn every_group_keeps_the_saved_text_it_had() {
        for (text, group) in SAVED {
            assert_eq!(
                toml::Value::try_from(group).ok(),
                Some(toml::Value::String(text.to_owned())),
                "{group:?} must be saved as {text}"
            );
            assert_eq!(
                toml::Value::String(text.to_owned())
                    .try_into::<GameGroup>()
                    .ok(),
                Some(group),
                "{text} must load as {group:?}"
            );
        }
        assert!(
            toml::Value::String("nope".to_owned())
                .try_into::<GameGroup>()
                .is_err(),
            "an unknown group is an error, never a silently dropped group"
        );
    }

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
