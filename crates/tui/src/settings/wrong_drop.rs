//! What a card does when a drag ends where it may not lie: it goes back to its pile, or it stays
//! in hand, ready for a click on another pile.

use serde::{Deserialize, Serialize};

/// Where a dragged card goes when it is let go where it may not lie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WrongDrop {
    /// The card returns to the pile it came from.
    Back,
    /// The card stays picked up, as after a click on it.
    StayInHand,
}

impl WrongDrop {
    /// Every value, in the order of the settings screen.
    pub const ALL: [WrongDrop; 2] = [WrongDrop::Back, WrongDrop::StayInHand];

    /// Localization key of the value name.
    pub const fn label_key(self) -> &'static str {
        match self {
            WrongDrop::Back => "settings.wrong_drop.back",
            WrongDrop::StayInHand => "settings.wrong_drop.stay_in_hand",
        }
    }
}
