//! What `e` (waste quick move) does on the board: off, semi-automatic (play onto the focused
//! pile), or automatic (best target, the default).

use serde::{Deserialize, Serialize};

use crate::action::BoardCommand;

/// Action-line label for the plain quick move (`a`).
pub(crate) const QUICK_ACTION_KEY: &str = "board.action.quick";
/// Action-line label for the plain quick move when its destination is a foundation.
pub(crate) const QUICK_FOUNDATION_ACTION_KEY: &str = "board.action.quick_foundation";
/// Guide-panel label for the plain quick move.
pub(crate) const QUICK_GUIDE_KEY: &str = "board.guide.quick";
/// Possible-moves panel label for the plain quick move.
pub(crate) const QUICK_MOVES_KEY: &str = "board.moves.label.quick";
/// Rules-page control label for the plain quick move.
pub(crate) const QUICK_RULES_KEY: &str = "rules.control.quick_move";
/// Rules-page control label for the automatic waste quick move.
pub(crate) const WASTE_QUICK_RULES_KEY: &str = "rules.control.waste_quick_move";
const WASTE_TO_HERE_ACTION_KEY: &str = "board.action.waste_to_here";
const WASTE_TO_HERE_MOVES_KEY: &str = "board.moves.label.waste_to_here";

/// Behavior of the waste key (`e`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WasteKey {
    Off,
    SemiAutomatic,
    #[default]
    Automatic,
}

/// Localization keys for `Action::WasteQuickMove` across every board and help surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WasteKeyDisplay {
    pub do_key: &'static str,
    pub do_foundation_key: &'static str,
    pub guide_key: &'static str,
    pub moves_key: &'static str,
    pub moves_foundation_key: &'static str,
    pub help_key: &'static str,
    pub rules_key: &'static str,
}

impl WasteKey {
    /// Every value, in the order of the settings screen.
    pub const ALL: [WasteKey; 3] = [WasteKey::Off, WasteKey::SemiAutomatic, WasteKey::Automatic];

    /// Localization key of the value name.
    pub const fn label_key(self) -> &'static str {
        match self {
            WasteKey::Off => "settings.waste_key.off",
            WasteKey::SemiAutomatic => "settings.waste_key.semi_automatic",
            WasteKey::Automatic => "settings.waste_key.automatic",
        }
    }

    /// Steps forward (`forward`) or backward through [`WasteKey::ALL`], wrapping at both ends.
    pub const fn stepped(self, forward: bool) -> Self {
        match (self, forward) {
            (WasteKey::Off, true) | (WasteKey::Automatic, false) => WasteKey::SemiAutomatic,
            (WasteKey::SemiAutomatic, true) | (WasteKey::Off, false) => WasteKey::Automatic,
            (WasteKey::Automatic, true) | (WasteKey::SemiAutomatic, false) => WasteKey::Off,
        }
    }

    /// Whether `e` plays the waste card at all. `Off` adds no row to the `Do:` line, the guide,
    /// the Possible moves panel, Help or How to play.
    pub const fn plays(self) -> bool {
        match self {
            WasteKey::Off => false,
            WasteKey::SemiAutomatic | WasteKey::Automatic => true,
        }
    }

    /// Localization keys every surface names `e` with. `Off` names the plain quick move, the row
    /// the board leaves in place of the waste row; the surfaces where `e` has no row ask
    /// [`WasteKey::plays`] first.
    pub const fn display(self) -> WasteKeyDisplay {
        match self {
            WasteKey::Off => WasteKeyDisplay {
                do_key: QUICK_ACTION_KEY,
                do_foundation_key: QUICK_FOUNDATION_ACTION_KEY,
                guide_key: QUICK_GUIDE_KEY,
                moves_key: QUICK_MOVES_KEY,
                moves_foundation_key: QUICK_MOVES_KEY,
                help_key: BoardCommand::QuickMove.label_key(),
                rules_key: QUICK_RULES_KEY,
            },
            WasteKey::SemiAutomatic => WasteKeyDisplay {
                do_key: WASTE_TO_HERE_ACTION_KEY,
                do_foundation_key: WASTE_TO_HERE_ACTION_KEY,
                guide_key: "board.guide.waste_to_here",
                moves_key: WASTE_TO_HERE_MOVES_KEY,
                moves_foundation_key: WASTE_TO_HERE_MOVES_KEY,
                help_key: "help.action.waste_to_here",
                rules_key: "rules.control.waste_to_here",
            },
            WasteKey::Automatic => WasteKeyDisplay {
                do_key: "board.action.waste_quick",
                do_foundation_key: "board.action.waste_quick_foundation",
                guide_key: "board.guide.quick_waste",
                moves_key: "board.moves.label.waste_quick",
                moves_foundation_key: "board.moves.label.waste_foundation",
                help_key: BoardCommand::WasteQuickMove.label_key(),
                rules_key: WASTE_QUICK_RULES_KEY,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn waste_key_defaults_to_automatic_and_old_saves_load_as_automatic() {
        assert_eq!(WasteKey::default(), WasteKey::Automatic);
        assert_eq!(Settings::default().waste_key, WasteKey::Automatic);
        let parsed = toml::from_str::<Settings>("volume = 10");
        assert!(matches!(parsed, Ok(ref s) if s.waste_key == WasteKey::Automatic));
    }

    #[test]
    fn waste_key_round_trips_and_steps_both_ways() {
        for mode in WasteKey::ALL {
            let settings = Settings {
                waste_key: mode,
                ..Settings::default()
            };
            let text = toml::to_string(&settings).unwrap_or_default();
            let back = toml::from_str::<Settings>(&text);
            assert!(matches!(back, Ok(ref s) if *s == settings), "{mode:?}");
        }
        assert_eq!(WasteKey::Off.stepped(true), WasteKey::SemiAutomatic);
        assert_eq!(WasteKey::SemiAutomatic.stepped(true), WasteKey::Automatic);
        assert_eq!(WasteKey::Automatic.stepped(true), WasteKey::Off);
        assert_eq!(WasteKey::Off.stepped(false), WasteKey::Automatic);
        assert_eq!(WasteKey::Automatic.stepped(false), WasteKey::SemiAutomatic);
        assert_eq!(WasteKey::SemiAutomatic.stepped(false), WasteKey::Off);
    }

    #[test]
    fn quick_move_off_forces_the_effective_mode_to_off() {
        for mode in WasteKey::ALL {
            let mut settings = Settings {
                quick_move: false,
                waste_key: mode,
                ..Settings::default()
            };
            assert_eq!(settings.effective_waste_key(), WasteKey::Off);
            settings.quick_move = true;
            assert_eq!(settings.effective_waste_key(), mode);
        }
    }

    #[test]
    fn every_mode_has_a_row_and_only_off_plays_nothing() {
        for mode in WasteKey::ALL {
            let plays = match mode {
                WasteKey::Off => false,
                WasteKey::SemiAutomatic | WasteKey::Automatic => true,
            };
            assert_eq!(mode.plays(), plays, "{mode:?}");
        }
        let off = WasteKey::Off.display();
        assert_eq!(off.do_key, "board.action.quick");
        assert_eq!(off.guide_key, "board.guide.quick");
        assert_eq!(off.help_key, "help.action.quick_move");
        assert_eq!(off.rules_key, "rules.control.quick_move");
    }
}
