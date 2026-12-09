//! Static presentation metadata for every concrete [`Variant`] (decision T-72).

use oxysol_core::{
    DrawCount, FreeCellRules, PyramidRules, ScorpionRules, SuitCount, Variant, YukonRules,
};

/// Presentation keys and winnability hint flag for one concrete [`Variant`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VariantUi {
    pub label_key: &'static str,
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
            label_key: "common.variant.klondike_one",
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.klondike",
            goal_key: "board.guide.goal.klondike",
            slow_to_prove: false,
        },
        Variant::Klondike(DrawCount::Three) => VariantUi {
            label_key: "common.variant.klondike_three",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.klondike",
            goal_key: "board.guide.goal.klondike",
            slow_to_prove: false,
        },
        Variant::Spider(SuitCount::One) => VariantUi {
            label_key: "common.variant.spider_one",
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
            slow_to_prove: false,
        },
        Variant::Spider(SuitCount::Two) => VariantUi {
            label_key: "common.variant.spider_two",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
            slow_to_prove: false,
        },
        Variant::Spider(SuitCount::Four) => VariantUi {
            label_key: "common.variant.spider_four",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::Classic) => VariantUi {
            label_key: "common.variant.free_cell",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.freecell",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::BakersGame) => VariantUi {
            label_key: "common.variant.bakers_game",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.bakers_game",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::EightOff) => VariantUi {
            label_key: "common.variant.eight_off",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.eight_off",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::SeahavenTowers) => VariantUi {
            label_key: "common.variant.seahaven_towers",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.seahaven_towers",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Pyramid(PyramidRules::Relaxed) => VariantUi {
            label_key: "common.variant.pyramid_relaxed",
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.pyramid",
            goal_key: "board.guide.goal.pyramid",
            slow_to_prove: false,
        },
        Variant::Pyramid(PyramidRules::Classic) => VariantUi {
            label_key: "common.variant.pyramid_classic",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.pyramid",
            goal_key: "board.guide.goal.pyramid",
            slow_to_prove: true,
        },
        Variant::Yukon(YukonRules::Classic) => VariantUi {
            label_key: "common.variant.yukon_classic",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Yukon(YukonRules::Russian) => VariantUi {
            label_key: "common.variant.yukon_russian",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: true,
        },
        Variant::Yukon(YukonRules::Alaska) => VariantUi {
            label_key: "common.variant.yukon_alaska",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Yukon(YukonRules::Moosehide) => VariantUi {
            label_key: "common.variant.yukon_moosehide",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Yukon(YukonRules::Australian) => VariantUi {
            label_key: "common.variant.yukon_australian",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Scorpion(ScorpionRules::Classic) => VariantUi {
            label_key: "common.variant.scorpion_classic",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.scorpion",
            goal_key: "rules.scorpion.goal",
            slow_to_prove: false,
        },
        Variant::Scorpion(ScorpionRules::Wasp) => VariantUi {
            label_key: "common.variant.scorpion_wasp",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.wasp",
            goal_key: "rules.scorpion.goal",
            slow_to_prove: false,
        },
        Variant::Scorpion(ScorpionRules::ThreeBlindMice) => VariantUi {
            label_key: "common.variant.scorpion_three_blind_mice",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.three_blind_mice",
            goal_key: "rules.scorpion.goal",
            slow_to_prove: false,
        },
        Variant::Golf => VariantUi {
            label_key: "common.variant.golf",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.golf",
            goal_key: "rules.golf.goal",
            slow_to_prove: false,
        },
        Variant::TriPeaks => VariantUi {
            label_key: "common.variant.tri_peaks",
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.tripeaks",
            goal_key: "rules.tripeaks.goal",
            slow_to_prove: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use oxysol_core::GameFamily;

    use super::*;
    use crate::screens::variant_label_key;
    use crate::solver::slow_to_prove;
    use crate::widgets::overlay::Rules;

    #[test]
    fn variant_ui_agrees_with_accessors_and_rules_pages() {
        assert_eq!(GameFamily::ALL.map(Rules::from_family), Rules::ALL);
        for variant in Variant::ALL {
            let ui = variant_ui(variant);
            assert_eq!(variant_label_key(variant), ui.label_key, "{variant:?}");
            assert_eq!(slow_to_prove(variant), ui.slow_to_prove, "{variant:?}");
            let expected_rules = Rules::from_family(variant.family());
            assert_eq!(Rules::of(variant), expected_rules, "{variant:?}");
        }
    }
}
