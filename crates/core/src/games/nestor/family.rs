//! Description of Nestor on the shared game contract: belongs to the Monte Carlo family, has no
//! stock, holds four single open reserve cards, removes same-rank pairs, and has a depth-first
//! solver.

use super::Nestor;
use crate::game::{
    Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, NestorRules, OptionDef,
    OptionId, PyramidKind, SINGLE_DECK_SIZE, StockKind,
};
use crate::solver_models::{self, recipe::SolverRecipe};

/// Default solver budget: every deal of seeds 0-29,999 is decided, with either value of the option,
/// and the largest needs 1,153 positions. The rest is room for deals not measured.
const SOLVER_BUDGET: u64 = 50_000;

const RESERVE_ROW: OptionDef = OptionDef::bool(
    OptionId::NestorReserveRow,
    "nestor_reserve_row",
    |o| o.nestor_reserve_row,
    |o, on| o.nestor_reserve_row = on,
);

const OPTIONS: &[OptionDef] = &[RESERVE_ROW];

impl GameRules for NestorRules {
    fn family(&self) -> GameFamily {
        GameFamily::MonteCarlo
    }

    fn key(&self) -> &'static str {
        "nestor"
    }

    fn facts(&self) -> Facts {
        Facts {
            aliases: &[],
            deck_size: SINGLE_DECK_SIZE,
            stock: StockKind::None,
            draw_count: 0,
            has_reserve: true,
            has_redeal: false,
            waste_moves: false,
            runs: false,
            pair_removal: true,
            foundation: FoundationOrder::SameRankPairs,
            pyramid: PyramidKind::None,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        OPTIONS
    }

    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game> {
        Box::new(Nestor::deal(seed, options))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        Some(solver_models::monte_carlo::nestor::recipe(SOLVER_BUDGET))
    }
}
