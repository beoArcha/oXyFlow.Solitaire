//! Description of TriPeaks: one variant, one boolean rule option and a depth-first solver.

use super::TriPeaks;
use crate::game::{
    Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, OptionDef, OptionId,
    PyramidKind, SINGLE_DECK_SIZE, StockKind, TriPeaksRules,
};
use crate::solver_models::{self, recipe::SolverRecipe};

/// Default solver budget for TriPeaks: on seeds 0–49 it decided 94% winnable, 6% unwinnable and 0%
/// unknown, with 169 ms the slowest deal.
const SOLVER_BUDGET: u64 = 600_000;

const OPTIONS: &[OptionDef] = &[OptionDef::bool(
    OptionId::TriPeaksNoWrap,
    "tripeaks_no_wrap",
    |o| o.tripeaks_no_wrap,
    |o, on| o.tripeaks_no_wrap = on,
)];

impl GameRules for TriPeaksRules {
    fn family(&self) -> GameFamily {
        GameFamily::TriPeaks
    }

    fn key(&self) -> &'static str {
        "tri_peaks"
    }

    fn facts(&self) -> Facts {
        Facts {
            aliases: &["tripeaks"],
            deck_size: SINGLE_DECK_SIZE,
            stock: StockKind::DrawToWaste,
            draw_count: 1,
            has_reserve: false,
            has_redeal: false,
            waste_moves: false,
            runs: false,
            pair_removal: false,
            foundation: FoundationOrder::None,
            pyramid: PyramidKind::Peak,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        OPTIONS
    }

    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game> {
        Box::new(TriPeaks::deal_with(seed, options))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        Some(solver_models::tripeaks::recipe(SOLVER_BUDGET))
    }
}
