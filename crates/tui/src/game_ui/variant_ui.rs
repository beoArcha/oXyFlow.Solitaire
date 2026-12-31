//! Static presentation metadata for every concrete [`Variant`].

use oxysol_core::{
    DrawCount, FreeCellRules, MonteCarloRules, PyramidRules, ScorpionRules, SuitCount, Variant,
    YukonRules,
};

use super::pages::data::{
    BELLE_LUCIE_GOAL, CANFIELD_GOAL, GOLF_GOAL, SCORPION_GOAL, TRIPEAKS_GOAL,
};

const DIFFICULTY_EASY: &str = "menu.difficulty.easy";
const DIFFICULTY_MEDIUM: &str = "menu.difficulty.medium";
const DIFFICULTY_HARD: &str = "menu.difficulty.hard";

const HINT_KLONDIKE: &str = "menu.game_hint.klondike";
const HINT_SPIDER: &str = "menu.game_hint.spider";
const HINT_PYRAMID: &str = "menu.game_hint.pyramid";
const HINT_YUKON: &str = "menu.game_hint.yukon";

const GOAL_KLONDIKE: &str = "board.guide.goal.klondike";
const GOAL_SPIDER: &str = "board.guide.goal.spider";
const GOAL_FREECELL: &str = "board.guide.goal.freecell";
const GOAL_PYRAMID: &str = "board.guide.goal.pyramid";
const GOAL_YUKON: &str = "board.guide.goal.yukon";

/// Presentation keys for one concrete [`Variant`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VariantUi {
    pub difficulty_key: &'static str,
    pub hint_key: &'static str,
    pub goal_key: &'static str,
}

/// Static presentation entry for one concrete [`Variant`].
pub const fn variant_ui(variant: Variant) -> VariantUi {
    match variant {
        Variant::Klondike(DrawCount::One) => VariantUi {
            difficulty_key: DIFFICULTY_EASY,
            hint_key: HINT_KLONDIKE,
            goal_key: GOAL_KLONDIKE,
        },
        Variant::Klondike(DrawCount::Three) => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: HINT_KLONDIKE,
            goal_key: GOAL_KLONDIKE,
        },
        Variant::Spider(SuitCount::One) => VariantUi {
            difficulty_key: DIFFICULTY_EASY,
            hint_key: HINT_SPIDER,
            goal_key: GOAL_SPIDER,
        },
        Variant::Spider(SuitCount::Two) => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: HINT_SPIDER,
            goal_key: GOAL_SPIDER,
        },
        Variant::Spider(SuitCount::Four) => VariantUi {
            difficulty_key: DIFFICULTY_HARD,
            hint_key: HINT_SPIDER,
            goal_key: GOAL_SPIDER,
        },
        Variant::FreeCell(FreeCellRules::Classic) => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: "menu.game_hint.freecell",
            goal_key: GOAL_FREECELL,
        },
        Variant::FreeCell(FreeCellRules::BakersGame) => VariantUi {
            difficulty_key: DIFFICULTY_HARD,
            hint_key: "menu.game_hint.bakers_game",
            goal_key: GOAL_FREECELL,
        },
        Variant::FreeCell(FreeCellRules::EightOff) => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: "menu.game_hint.eight_off",
            goal_key: GOAL_FREECELL,
        },
        Variant::FreeCell(FreeCellRules::SeahavenTowers) => VariantUi {
            difficulty_key: DIFFICULTY_HARD,
            hint_key: "menu.game_hint.seahaven_towers",
            goal_key: GOAL_FREECELL,
        },
        Variant::Pyramid(PyramidRules::Relaxed) => VariantUi {
            difficulty_key: DIFFICULTY_EASY,
            hint_key: HINT_PYRAMID,
            goal_key: GOAL_PYRAMID,
        },
        Variant::Pyramid(PyramidRules::Classic) => VariantUi {
            difficulty_key: DIFFICULTY_HARD,
            hint_key: HINT_PYRAMID,
            goal_key: GOAL_PYRAMID,
        },
        Variant::Yukon(YukonRules::Classic) => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: HINT_YUKON,
            goal_key: GOAL_YUKON,
        },
        Variant::Yukon(YukonRules::Russian) => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: HINT_YUKON,
            goal_key: GOAL_YUKON,
        },
        Variant::Yukon(YukonRules::Alaska) => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: HINT_YUKON,
            goal_key: GOAL_YUKON,
        },
        Variant::Yukon(YukonRules::Moosehide) => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: HINT_YUKON,
            goal_key: GOAL_YUKON,
        },
        Variant::Yukon(YukonRules::Australian) => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: HINT_YUKON,
            goal_key: GOAL_YUKON,
        },
        Variant::Scorpion(ScorpionRules::Classic) => VariantUi {
            difficulty_key: DIFFICULTY_HARD,
            hint_key: "menu.game_hint.scorpion",
            goal_key: SCORPION_GOAL,
        },
        Variant::Scorpion(ScorpionRules::Wasp) => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: "menu.game_hint.wasp",
            goal_key: SCORPION_GOAL,
        },
        Variant::Scorpion(ScorpionRules::ThreeBlindMice) => VariantUi {
            difficulty_key: DIFFICULTY_HARD,
            hint_key: "menu.game_hint.three_blind_mice",
            goal_key: SCORPION_GOAL,
        },
        Variant::Golf => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: "menu.game_hint.golf",
            goal_key: GOLF_GOAL,
        },
        Variant::TriPeaks => VariantUi {
            difficulty_key: DIFFICULTY_EASY,
            hint_key: "menu.game_hint.tripeaks",
            goal_key: TRIPEAKS_GOAL,
        },
        Variant::Canfield => VariantUi {
            difficulty_key: DIFFICULTY_HARD,
            hint_key: "menu.game_hint.canfield",
            goal_key: CANFIELD_GOAL,
        },
        Variant::BelleLucie => VariantUi {
            difficulty_key: DIFFICULTY_HARD,
            hint_key: "menu.game_hint.belle_lucie",
            goal_key: BELLE_LUCIE_GOAL,
        },
        Variant::MonteCarlo(MonteCarloRules::Classic) => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: "menu.game_hint.monte_carlo",
            goal_key: "board.guide.goal.monte_carlo",
        },
        Variant::MonteCarlo(MonteCarloRules::Thirteens) => VariantUi {
            difficulty_key: DIFFICULTY_EASY,
            hint_key: "menu.game_hint.monte_carlo_thirteens",
            goal_key: "board.guide.goal.monte_carlo_thirteens",
        },
        Variant::Nestor => VariantUi {
            difficulty_key: DIFFICULTY_MEDIUM,
            hint_key: "menu.game_hint.nestor",
            goal_key: "board.guide.goal.nestor",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Locale, set_locale, t};

    #[test]
    fn every_variant_has_its_hints_and_goal_in_every_locale() {
        for locale in Locale::offered() {
            set_locale(locale);
            for variant in Variant::ALL {
                let ui = variant_ui(variant);
                for key in [ui.difficulty_key, ui.hint_key, ui.goal_key] {
                    let text = t(key);
                    assert_ne!(text.as_ref(), key, "{locale:?} {variant:?} {key}");
                    assert!(!text.is_empty(), "{locale:?} {variant:?} {key}");
                }
            }
        }
        set_locale(Locale::EnUs);
    }
}
