//! Description of the Canfield family: one variant, two boolean rule options and its solver
//! budget.

use super::Canfield;
use crate::game::{
    CanfieldRules, Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, OptionDef,
    OptionId, PyramidKind, SINGLE_DECK_SIZE, StockKind,
};
use crate::solver_models::{self, recipe::SolverRecipe};

/// The node budget, chosen by measurement on 200 deals with the default rules: 100,000 positions
/// leave 48 of them undecided, 200,000 leave 43 and 400,000 leave 39, in about a tenth of a second
/// on average. A larger budget proves little more and would not fit the memory limit when
/// another search runs beside this one.
const SOLVER_BUDGET: u64 = 400_000;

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
            draw_count: Self::DRAW_COUNT,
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
        Some(solver_models::canfield::recipe(SOLVER_BUDGET))
    }
}
