//! Description of Golf: one variant, two boolean rule options and a depth-first solver.

use super::Golf;
use crate::game::{
    Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, GolfRules, OptionDef,
    OptionId, PyramidKind, SINGLE_DECK_SIZE, StockKind,
};
use crate::solver_models::{self, recipe::SolverRecipe};

/// Default solver budget for Golf: decides every deal of seeds 0–999 (the largest needs 1,549,915)
/// within the 32 MiB memory limit.
const SOLVER_BUDGET: u64 = 1_600_000;

const OPTIONS: &[OptionDef] = &[
    OptionDef::bool(
        OptionId::GolfWrap,
        "golf_wrap",
        |o| o.golf_wrap,
        |o, on| o.golf_wrap = on,
    ),
    OptionDef::bool(
        OptionId::GolfKingStops,
        "golf_king_stops",
        |o| o.golf_king_stops,
        |o, on| o.golf_king_stops = on,
    ),
];

impl GameRules for GolfRules {
    fn family(&self) -> GameFamily {
        GameFamily::Golf
    }

    fn key(&self) -> &'static str {
        "golf"
    }

    fn facts(&self) -> Facts {
        Facts {
            aliases: &[],
            deck_size: SINGLE_DECK_SIZE,
            stock: StockKind::DrawToWaste,
            draw_count: 1,
            has_reserve: false,
            has_redeal: false,
            waste_moves: false,
            runs: false,
            pair_removal: false,
            foundation: FoundationOrder::None,
            pyramid: PyramidKind::None,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        OPTIONS
    }

    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game> {
        Box::new(Golf::deal_with(seed, options))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        Some(solver_models::golf::recipe(SOLVER_BUDGET))
    }
}
