//! Description of the Monte Carlo family: Monte Carlo and Monte Carlo Thirteens on the shared
//! game contract, with a depth-first solver.

use super::MonteCarlo;
use crate::game::{
    Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, MonteCarloRules, OptionDef,
    OptionId, PyramidKind, SINGLE_DECK_SIZE, StockKind,
};
use crate::solver_models::{self, recipe::SolverRecipe};

/// Default solver budget. The table of visited positions takes 23 bytes for each, so this is close
/// to the most that keeps a search below the limit of a heavy one. Of seeds 0-29,999 one stays
/// open in Monte Carlo (9379) and one in Thirteens (20321), and none when gaps close by themselves.
const SOLVER_BUDGET: u64 = 400_000;

const AUTO_CLOSE: OptionDef = OptionDef::bool(
    OptionId::MonteCarloAutoClose,
    "monte_carlo_auto_close",
    |o| o.monte_carlo_auto_close,
    |o, on| o.monte_carlo_auto_close = on,
);

const OPTIONS: &[OptionDef] = &[AUTO_CLOSE];

struct Plan {
    key: &'static str,
    aliases: &'static [&'static str],
    foundation: FoundationOrder,
}

impl MonteCarloRules {
    const fn plan(self) -> Plan {
        match self {
            Self::Classic => Plan {
                key: "monte_carlo",
                aliases: &["montecarlo", "monte_carlo_classic"],
                foundation: FoundationOrder::SameRankPairs,
            },
            Self::Thirteens => Plan {
                key: "monte_carlo_thirteens",
                aliases: &["montecarlo_thirteens", "monte_carlo_13"],
                foundation: FoundationOrder::PairsToThirteen,
            },
        }
    }
}

impl GameRules for MonteCarloRules {
    fn family(&self) -> GameFamily {
        GameFamily::MonteCarlo
    }

    fn key(&self) -> &'static str {
        self.plan().key
    }

    fn facts(&self) -> Facts {
        let plan = self.plan();
        Facts {
            aliases: plan.aliases,
            deck_size: SINGLE_DECK_SIZE,
            stock: StockKind::RefillGrid,
            draw_count: 0,
            has_reserve: false,
            has_redeal: false,
            waste_moves: false,
            runs: false,
            pair_removal: true,
            foundation: plan.foundation,
            pyramid: PyramidKind::None,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        OPTIONS
    }

    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game> {
        Box::new(MonteCarlo::deal(*self, seed, options))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        Some(solver_models::monte_carlo::recipe(SOLVER_BUDGET))
    }
}
