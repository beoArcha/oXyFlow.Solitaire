//! The search of one position, given as the engine shows it: the piles and the stock counters. It
//! knows no seed and verifies nothing; that is up to the caller.

use crate::game::{GameOptions, StockStatus, Variant};
use crate::pile::PileSnapshot;
use crate::solver::SolveBudget;
use crate::solver::recipe::Start;
use crate::solver::search::{Hooks, Outcome, Searched};

fn unknown() -> Searched {
    Searched {
        outcome: Outcome::OutOfBudget,
        nodes: 0,
    }
}

/// The unverified search from `piles`; no work and `OutOfBudget` when the variant has no model,
/// does not cover `options`, or the piles are not understood.
pub(super) fn search_from_piles(
    variant: Variant,
    options: GameOptions,
    piles: &[PileSnapshot],
    stock_status: Option<StockStatus>,
    budget: SolveBudget,
    hooks: Hooks,
) -> Searched {
    let Some(recipe) = variant.rules().solver() else {
        return unknown();
    };
    let start = Start {
        variant,
        options: options.for_variant(variant),
        piles,
        stock: stock_status,
    };
    recipe.run(&start, budget.nodes, hooks)
}
