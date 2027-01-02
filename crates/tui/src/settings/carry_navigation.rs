//! Where `Left`, `Right`, `Tab` and `Shift+Tab` move while a card or pair is carried: only from
//! legal target to legal target, or over every pile as when nothing is carried.

use serde::{Deserialize, Serialize};

/// How `Left`, `Right`, `Tab` and `Shift+Tab` move the focus while a card or pair is carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarryNavigation {
    /// Step only between legal targets in screen reading order.
    TargetsOnly,
    /// Step over every pile as when nothing is carried.
    EveryPile,
}

impl CarryNavigation {
    /// Every value, in the order of the settings screen.
    pub const ALL: [CarryNavigation; 2] =
        [CarryNavigation::TargetsOnly, CarryNavigation::EveryPile];

    /// Localization key of the value name.
    pub const fn label_key(self) -> &'static str {
        match self {
            CarryNavigation::TargetsOnly => "settings.carry_navigation.targets_only",
            CarryNavigation::EveryPile => "settings.carry_navigation.every_pile",
        }
    }
}
