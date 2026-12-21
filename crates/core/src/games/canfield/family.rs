//! Description of the Canfield family: one variant, two boolean rule options and no solver yet.

use super::{Canfield, DRAW_THREE};
use crate::game::{
    CanfieldRules, Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, OptionDef,
    OptionId, PyramidKind, SINGLE_DECK_SIZE, StockKind,
};
use crate::solver::SolverRecipe;

const OPTIONS: &[OptionDef] = &[
    OptionDef::bool(
        OptionId::CanfieldDrawOne,
        "canfield_draw_one",
        |o| o.canfield_draw_one,
        |o, on| o.canfield_draw_one = on,
    ),
    OptionDef::bool(
        OptionId::CanfieldPartialMove,
        "canfield_partial_move",
        |o| o.canfield_partial_move,
        |o, on| o.canfield_partial_move = on,
    ),
];

impl GameRules for CanfieldRules {
    fn family(&self) -> GameFamily {
        GameFamily::Canfield
    }

    fn key(&self) -> &'static str {
        "canfield"
    }

    fn facts(&self) -> Facts {
        Facts {
            aliases: &[],
            deck_size: SINGLE_DECK_SIZE,
            stock: StockKind::DrawToWaste,
            draw_count: DRAW_THREE,
            has_reserve: true,
            has_redeal: false,
            waste_moves: true,
            runs: true,
            pair_removal: false,
            foundation: FoundationOrder::BaseUp,
            pyramid: PyramidKind::None,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        OPTIONS
    }

    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game> {
        Box::new(Canfield::deal_with(seed, options))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        None
    }
}
