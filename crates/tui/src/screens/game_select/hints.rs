//! The one-line hint under the game list: the difficulty word and what the game asks for.

use oxysol_core::{DrawCount, FreeCellRules, PyramidRules, ScorpionRules, SuitCount, Variant};

use crate::i18n::{t, tf};

fn difficulty_key(variant: Variant) -> &'static str {
    match variant {
        Variant::Klondike(DrawCount::One)
        | Variant::Spider(SuitCount::One)
        | Variant::Pyramid(PyramidRules::Relaxed)
        | Variant::TriPeaks => "menu.difficulty.easy",
        Variant::Klondike(DrawCount::Three)
        | Variant::Spider(SuitCount::Two)
        | Variant::FreeCell(FreeCellRules::Classic)
        | Variant::Yukon(_)
        | Variant::Scorpion(ScorpionRules::Wasp)
        | Variant::Golf => "menu.difficulty.medium",
        Variant::Spider(SuitCount::Four)
        | Variant::FreeCell(FreeCellRules::BakersGame)
        | Variant::Pyramid(PyramidRules::Classic)
        | Variant::Scorpion(ScorpionRules::Classic | ScorpionRules::ThreeBlindMice) => {
            "menu.difficulty.hard"
        }
    }
}

const fn game_hint_key(variant: Variant) -> &'static str {
    match variant {
        Variant::Klondike(_) => "menu.game_hint.klondike",
        Variant::Spider(_) => "menu.game_hint.spider",
        Variant::FreeCell(FreeCellRules::Classic) => "menu.game_hint.freecell",
        Variant::FreeCell(FreeCellRules::BakersGame) => "menu.game_hint.bakers_game",
        Variant::Pyramid(_) => "menu.game_hint.pyramid",
        Variant::Yukon(_) => "menu.game_hint.yukon",
        Variant::Scorpion(ScorpionRules::Classic) => "menu.game_hint.scorpion",
        Variant::Scorpion(ScorpionRules::Wasp) => "menu.game_hint.wasp",
        Variant::Scorpion(ScorpionRules::ThreeBlindMice) => "menu.game_hint.three_blind_mice",
        Variant::Golf => "menu.game_hint.golf",
        Variant::TriPeaks => "menu.game_hint.tripeaks",
    }
}

pub(super) fn hint_text(variant: Variant) -> String {
    let level = t(difficulty_key(variant)).into_owned();
    let description = t(game_hint_key(variant)).into_owned();
    tf(
        "menu.variant_hint",
        &[
            ("level", level.as_str()),
            ("description", description.as_str()),
        ],
    )
}
