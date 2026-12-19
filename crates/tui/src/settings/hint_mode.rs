//! Hint knowledge in play: what a hint may know, and how many stock cards it remembers.

use oxysol_core::HintKnowledge;
use serde::{Deserialize, Serialize};

use super::Settings;

/// How many stock cards the player's knowledge remembers when none is saved.
pub(crate) const DEFAULT_STOCK_MEMORY: u8 = 3;

/// What a hint in play may know: the whole deal, only what the player can see, or only the
/// game's rules.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HintMode {
    #[default]
    Player,
    Full,
    Rules,
}

impl HintMode {
    /// Every value, in the order the settings row steps through.
    pub const ALL: [HintMode; 3] = [HintMode::Player, HintMode::Full, HintMode::Rules];

    /// Localization key of the value name.
    pub const fn label_key(self) -> &'static str {
        match self {
            HintMode::Player => "settings.hint_knowledge.player",
            HintMode::Full => "settings.hint_knowledge.full",
            HintMode::Rules => "settings.hint_knowledge.rules",
        }
    }

    /// The next value in [`HintMode::ALL`], wrapping both ways.
    pub const fn stepped(self, forward: bool) -> Self {
        match (self, forward) {
            (HintMode::Player, true) | (HintMode::Rules, false) => HintMode::Full,
            (HintMode::Full, true) | (HintMode::Player, false) => HintMode::Rules,
            (HintMode::Rules, true) | (HintMode::Full, false) => HintMode::Player,
        }
    }
}

/// Keeps the stock memory of a hint between the minimum and the maximum of [`HintKnowledge`].
pub(crate) const fn clamp_stock_memory(memory: u8) -> u8 {
    if memory < HintKnowledge::MIN_STOCK_MEMORY {
        HintKnowledge::MIN_STOCK_MEMORY
    } else if memory > HintKnowledge::MAX_STOCK_MEMORY {
        HintKnowledge::MAX_STOCK_MEMORY
    } else {
        memory
    }
}

/// Steps the stock memory one card forward or backward, wrapping between 1 and 24.
pub(crate) const fn step_stock_memory(current: u8, forward: bool) -> u8 {
    let current = clamp_stock_memory(current);
    if forward {
        if current >= HintKnowledge::MAX_STOCK_MEMORY {
            HintKnowledge::MIN_STOCK_MEMORY
        } else {
            current + 1
        }
    } else if current <= HintKnowledge::MIN_STOCK_MEMORY {
        HintKnowledge::MAX_STOCK_MEMORY
    } else {
        current - 1
    }
}

impl Settings {
    /// What a hint in play may know, from the two settings.
    pub fn hint_knowledge(&self) -> HintKnowledge {
        match self.hint_mode {
            HintMode::Full => HintKnowledge::Full,
            HintMode::Rules => HintKnowledge::Rules,
            HintMode::Player => HintKnowledge::Player {
                stock_memory: clamp_stock_memory(self.stock_memory),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_settings_files_load_as_the_players_knowledge_with_three_stock_cards() {
        let settings = Settings::default();
        assert_eq!(settings.hint_mode, HintMode::Player);
        assert_eq!(settings.stock_memory, 3);
        assert_eq!(settings.hint_knowledge(), HintKnowledge::DEFAULT);
        let parsed = toml::from_str::<Settings>("volume = 10");
        assert!(matches!(
            parsed,
            Ok(ref s) if s.hint_mode == HintMode::Player
                && s.stock_memory == 3
                && s.hint_knowledge() == HintKnowledge::DEFAULT
        ));
    }

    #[test]
    fn hint_knowledge_round_trips_and_turns_into_the_core_value() {
        for mode in HintMode::ALL {
            for memory in [1, 3, 24] {
                let settings = Settings {
                    hint_mode: mode,
                    stock_memory: memory,
                    ..Settings::default()
                };
                let text = toml::to_string(&settings).unwrap_or_default();
                let back = toml::from_str::<Settings>(&text);
                assert!(
                    matches!(back, Ok(ref s) if *s == settings),
                    "{mode:?} {memory}"
                );
                let expected = match mode {
                    HintMode::Full => HintKnowledge::Full,
                    HintMode::Rules => HintKnowledge::Rules,
                    HintMode::Player => HintKnowledge::Player {
                        stock_memory: memory,
                    },
                };
                assert_eq!(settings.hint_knowledge(), expected, "{mode:?} {memory}");
            }
        }
    }

    #[test]
    fn stock_memory_stays_between_one_and_twenty_four() {
        assert_eq!(clamp_stock_memory(0), 1);
        assert_eq!(clamp_stock_memory(25), 24);
        let settings = Settings {
            stock_memory: 99,
            ..Settings::default()
        };
        assert_eq!(
            settings.hint_knowledge(),
            HintKnowledge::Player { stock_memory: 24 }
        );
        assert_eq!(step_stock_memory(24, true), 1);
        assert_eq!(step_stock_memory(1, false), 24);
        assert_eq!(step_stock_memory(3, true), 4);
        assert_eq!(step_stock_memory(3, false), 2);
    }

    #[test]
    fn hint_mode_cycles_both_ways() {
        assert_eq!(
            HintMode::ALL,
            [HintMode::Player, HintMode::Full, HintMode::Rules]
        );
        for (position, mode) in HintMode::ALL.into_iter().enumerate() {
            let next = HintMode::ALL[(position + 1) % HintMode::ALL.len()];
            let previous =
                HintMode::ALL[(position + HintMode::ALL.len() - 1) % HintMode::ALL.len()];
            assert_eq!(mode.stepped(true), next, "{mode:?}");
            assert_eq!(mode.stepped(false), previous, "{mode:?}");
        }
    }

    #[test]
    fn rules_is_saved_as_rules_and_old_files_still_load_the_players_knowledge() {
        let settings = Settings {
            hint_mode: HintMode::Rules,
            ..Settings::default()
        };
        let text = toml::to_string(&settings).unwrap_or_default();
        assert!(text.contains("hint_mode = \"rules\""), "{text}");
        let back = toml::from_str::<Settings>(&text);
        assert!(matches!(back, Ok(ref s) if s.hint_mode == HintMode::Rules));
        let old = toml::from_str::<Settings>("hint_mode = \"full\"\nstock_memory = 7\n");
        assert!(matches!(
            old,
            Ok(ref s) if s.hint_mode == HintMode::Full && s.stock_memory == 7
        ));
    }
}
