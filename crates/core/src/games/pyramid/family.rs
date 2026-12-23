//! Description of the Pyramid family: two rule sets over the same deal, differing in the passes
//! through the stock and the win condition, with a best-first solver for Relaxed and a depth-first
//! solver for Classic.

use super::Pyramid;
use crate::game::{
    Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, OptionDef, PyramidKind,
    PyramidRules, SINGLE_DECK_SIZE, StockKind,
};
use crate::solver_models::{self, recipe::SolverRecipe};

/// Default solver budget for Pyramid variants: best-first for Relaxed, depth-first for Classic; on
/// seeds 0–49 in release builds, Relaxed averages 28 ms with 427 ms slowest and Classic averages
/// 51 ms with 287 ms slowest.
const SOLVER_BUDGET: u64 = 500_000;

struct Plan {
    key: &'static str,
    aliases: &'static [&'static str],
}

impl PyramidRules {
    const fn plan(self) -> Plan {
        match self {
            Self::Relaxed => Plan {
                key: "pyramid_relaxed",
                aliases: &["pyramid"],
            },
            Self::Classic => Plan {
                key: "pyramid_classic",
                aliases: &[],
            },
        }
    }
}

impl GameRules for PyramidRules {
    fn family(&self) -> GameFamily {
        GameFamily::Pyramid
    }

    fn key(&self) -> &'static str {
        self.plan().key
    }

    fn facts(&self) -> Facts {
        Facts {
            aliases: self.plan().aliases,
            deck_size: SINGLE_DECK_SIZE,
            stock: StockKind::DrawToWaste,
            draw_count: 1,
            has_reserve: false,
            has_redeal: false,
            waste_moves: true,
            runs: false,
            pair_removal: true,
            foundation: FoundationOrder::PairsToThirteen,
            pyramid: PyramidKind::Pyramid,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        &[]
    }

    fn deal(&self, seed: u64, _options: GameOptions) -> Box<dyn Game> {
        Box::new(Pyramid::deal(*self, seed))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        Some(solver_models::pyramid::recipe(*self, SOLVER_BUDGET))
    }
}
