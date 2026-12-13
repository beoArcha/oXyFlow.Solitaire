//! The search of one position, given as the engine shows it: the piles and the stock counters. It
//! knows no seed and verifies nothing; that is up to the caller.

use crate::game::{GameRules, GolfRules, StockStatus, TriPeaksRules, Variant};
use crate::pile::PileSnapshot;
use crate::solver::recipe::Start;
use crate::solver::search::{Hooks, Outcome, Searched};
use crate::solver::SolveBudget;

fn unknown() -> Searched {
    Searched {
        outcome: Outcome::OutOfBudget,
        nodes: 0,
    }
}

fn run_recipe(
    rules: &dyn GameRules,
    variant: Variant,
    piles: &[PileSnapshot],
    stock_status: Option<StockStatus>,
    budget: SolveBudget,
    hooks: Hooks<'_>,
) -> Searched {
    let Some(recipe) = rules.solver() else {
        return unknown();
    };
    let start = Start {
        variant,
        piles,
        stock: stock_status,
    };
    recipe.run(&start, budget.nodes, hooks)
}

/// The unverified search from `piles`; no work and `OutOfBudget` when the variant has no model or
/// the piles are not understood.
pub(super) fn search_from_piles(
    variant: Variant,
    piles: &[PileSnapshot],
    stock_status: Option<StockStatus>,
    budget: SolveBudget,
    hooks: Hooks,
) -> Searched {
    match variant {
        Variant::Klondike(draw) => run_recipe(&draw, variant, piles, stock_status, budget, hooks),
        Variant::FreeCell(rules) => run_recipe(&rules, variant, piles, stock_status, budget, hooks),
        Variant::Spider(suits) => run_recipe(&suits, variant, piles, stock_status, budget, hooks),
        Variant::Pyramid(rules) => run_recipe(&rules, variant, piles, stock_status, budget, hooks),
        Variant::Yukon(rules) => run_recipe(&rules, variant, piles, stock_status, budget, hooks),
        Variant::Scorpion(rules) => run_recipe(&rules, variant, piles, stock_status, budget, hooks),
        Variant::Golf => run_recipe(&GolfRules, variant, piles, stock_status, budget, hooks),
        Variant::TriPeaks => {
            run_recipe(&TriPeaksRules, variant, piles, stock_status, budget, hooks)
        }
    }
}

