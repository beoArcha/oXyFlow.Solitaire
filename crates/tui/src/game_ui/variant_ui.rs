//! Static presentation metadata for every concrete [`Variant`].

use oxysol_core::{
    DrawCount, FreeCellRules, MonteCarloRules, PyramidRules, ScorpionRules, SuitCount, Variant,
    YukonRules,
};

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
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.klondike",
            goal_key: "board.guide.goal.klondike",
        },
        Variant::Klondike(DrawCount::Three) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.klondike",
            goal_key: "board.guide.goal.klondike",
        },
        Variant::Spider(SuitCount::One) => VariantUi {
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
        },
        Variant::Spider(SuitCount::Two) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
        },
        Variant::Spider(SuitCount::Four) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
        },
        Variant::FreeCell(FreeCellRules::Classic) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.freecell",
            goal_key: "board.guide.goal.freecell",
        },
        Variant::FreeCell(FreeCellRules::BakersGame) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.bakers_game",
            goal_key: "board.guide.goal.freecell",
        },
        Variant::FreeCell(FreeCellRules::EightOff) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.eight_off",
            goal_key: "board.guide.goal.freecell",
        },
        Variant::FreeCell(FreeCellRules::SeahavenTowers) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.seahaven_towers",
            goal_key: "board.guide.goal.freecell",
        },
        Variant::Pyramid(PyramidRules::Relaxed) => VariantUi {
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.pyramid",
            goal_key: "board.guide.goal.pyramid",
        },
        Variant::Pyramid(PyramidRules::Classic) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.pyramid",
            goal_key: "board.guide.goal.pyramid",
        },
        Variant::Yukon(YukonRules::Classic) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
        },
        Variant::Yukon(YukonRules::Russian) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
        },
        Variant::Yukon(YukonRules::Alaska) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
        },
        Variant::Yukon(YukonRules::Moosehide) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
        },
        Variant::Yukon(YukonRules::Australian) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
        },
        Variant::Scorpion(ScorpionRules::Classic) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.scorpion",
            goal_key: "rules.scorpion.goal",
        },
        Variant::Scorpion(ScorpionRules::Wasp) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.wasp",
            goal_key: "rules.scorpion.goal",
        },
        Variant::Scorpion(ScorpionRules::ThreeBlindMice) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.three_blind_mice",
            goal_key: "rules.scorpion.goal",
        },
        Variant::Golf => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.golf",
            goal_key: "rules.golf.goal",
        },
        Variant::TriPeaks => VariantUi {
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.tripeaks",
            goal_key: "rules.tripeaks.goal",
        },
        Variant::Canfield => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.canfield",
            goal_key: "rules.canfield.goal",
        },
        Variant::BelleLucie => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.belle_lucie",
            goal_key: "rules.belle_lucie.goal",
        },
        Variant::MonteCarlo(MonteCarloRules::Classic) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.monte_carlo",
            goal_key: "board.guide.goal.monte_carlo",
        },
        Variant::MonteCarlo(MonteCarloRules::Thirteens) => VariantUi {
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.monte_carlo_thirteens",
            goal_key: "board.guide.goal.monte_carlo_thirteens",
        },
        Variant::Nestor => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.monte_carlo",
            goal_key: "rules.monte_carlo.goal",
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
