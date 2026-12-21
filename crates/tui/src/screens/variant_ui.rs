//! Static presentation metadata for every concrete [`Variant`].

use oxysol_core::{
    DrawCount, FreeCellRules, PyramidRules, ScorpionRules, SuitCount, Variant, YukonRules,
};

/// Presentation keys and winnability hint flag for one concrete [`Variant`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VariantUi {
    pub difficulty_key: &'static str,
    pub hint_key: &'static str,
    pub goal_key: &'static str,
    /// Whether the solver proves only a small share of deals winnable, so searching can take long.
    pub slow_to_prove: bool,
}

/// Static presentation entry for one concrete [`Variant`].
pub const fn variant_ui(variant: Variant) -> VariantUi {
    match variant {
        Variant::Klondike(DrawCount::One) => VariantUi {
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.klondike",
            goal_key: "board.guide.goal.klondike",
            slow_to_prove: false,
        },
        Variant::Klondike(DrawCount::Three) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.klondike",
            goal_key: "board.guide.goal.klondike",
            slow_to_prove: false,
        },
        Variant::Spider(SuitCount::One) => VariantUi {
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
            slow_to_prove: false,
        },
        Variant::Spider(SuitCount::Two) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
            slow_to_prove: false,
        },
        Variant::Spider(SuitCount::Four) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::Classic) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.freecell",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::BakersGame) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.bakers_game",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::EightOff) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.eight_off",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::SeahavenTowers) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.seahaven_towers",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Pyramid(PyramidRules::Relaxed) => VariantUi {
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.pyramid",
            goal_key: "board.guide.goal.pyramid",
            slow_to_prove: false,
        },
        Variant::Pyramid(PyramidRules::Classic) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.pyramid",
            goal_key: "board.guide.goal.pyramid",
            slow_to_prove: true,
        },
        Variant::Yukon(YukonRules::Classic) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Yukon(YukonRules::Russian) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: true,
        },
        Variant::Yukon(YukonRules::Alaska) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Yukon(YukonRules::Moosehide) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Yukon(YukonRules::Australian) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Scorpion(ScorpionRules::Classic) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.scorpion",
            goal_key: "rules.scorpion.goal",
            slow_to_prove: false,
        },
        Variant::Scorpion(ScorpionRules::Wasp) => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.wasp",
            goal_key: "rules.scorpion.goal",
            slow_to_prove: false,
        },
        Variant::Scorpion(ScorpionRules::ThreeBlindMice) => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.three_blind_mice",
            goal_key: "rules.scorpion.goal",
            slow_to_prove: false,
        },
        Variant::Golf => VariantUi {
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.golf",
            goal_key: "rules.golf.goal",
            slow_to_prove: false,
        },
        Variant::TriPeaks => VariantUi {
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.tripeaks",
            goal_key: "rules.tripeaks.goal",
            slow_to_prove: false,
        },
        Variant::Canfield => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.canfield",
            goal_key: "rules.canfield.goal",
            slow_to_prove: false,
        },
        Variant::BelleLucie => VariantUi {
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.belle_lucie",
            goal_key: "rules.belle_lucie.goal",
            slow_to_prove: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solver::slow_to_prove;

    #[test]
    fn variant_ui_agrees_with_the_accessors() {
        for variant in Variant::ALL {
            assert_eq!(
                slow_to_prove(variant),
                variant_ui(variant).slow_to_prove,
                "{variant:?}"
            );
        }
    }
}
