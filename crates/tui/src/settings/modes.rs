//! Small display and menu mode enums stored in [`Settings`](super::Settings).

use oxysol_core::GameFamily;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuraMode {
    Full,
    FocusOnly,
}

/// The mouse pointer: the terminal's own, or a block drawn over the cell under the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MousePointer {
    System,
    Block,
}

/// A collapsible group in the game menu: the favourites group or a game family. The settings save
/// it as one text, `favourites` or the key of the family (`free_cell`, `tri_peaks`, …), so a group
/// folded by an older version is read again and written back as it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameGroup {
    Favourites,
    Family(GameFamily),
}

/// The saved text of the favourites group; a family is saved as its key.
const FAVOURITES: &str = "favourites";

impl Serialize for GameGroup {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(match *self {
            Self::Favourites => FAVOURITES,
            Self::Family(family) => family.key(),
        })
    }
}

impl<'de> Deserialize<'de> for GameGroup {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        if text == FAVOURITES {
            return Ok(Self::Favourites);
        }
        GameFamily::ALL
            .into_iter()
            .find(|family| family.key() == text)
            .map(Self::Family)
            .ok_or_else(|| {
                serde::de::Error::custom(format!(
                    "unknown game group `{text}`, expected `{FAVOURITES}` or the key of a game family"
                ))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The saved text of every group, exactly as the settings of the versions before P8-82 stored
    /// it. An unknown text makes the whole settings unreadable, so none of these may ever move.
    const SAVED: [(&str, GameGroup); 9] = [
        ("favourites", GameGroup::Favourites),
        ("klondike", GameGroup::Family(GameFamily::Klondike)),
        ("spider", GameGroup::Family(GameFamily::Spider)),
        ("free_cell", GameGroup::Family(GameFamily::FreeCell)),
        ("pyramid", GameGroup::Family(GameFamily::Pyramid)),
        ("yukon", GameGroup::Family(GameFamily::Yukon)),
        ("scorpion", GameGroup::Family(GameFamily::Scorpion)),
        ("golf", GameGroup::Family(GameFamily::Golf)),
        ("tri_peaks", GameGroup::Family(GameFamily::TriPeaks)),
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
}
