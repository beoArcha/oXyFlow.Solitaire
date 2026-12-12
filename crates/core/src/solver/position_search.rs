//! The search of one position, given as the engine shows it: the piles and the stock counters. It
//! knows no seed and verifies nothing; that is up to the caller.

use crate::game::{StockStatus, SuitCount, Variant};
use crate::pile::PileSnapshot;
use crate::solver::search::{self, Finisher, Model, Outcome, Searched, Strategy};
use crate::solver::{SolveBudget, freecell, golf, klondike, pyramid, spider, tripeaks, yukon};

fn unknown() -> Searched {
    Searched {
        outcome: Outcome::OutOfBudget,
        nodes: 0,
    }
}

/// The unverified search from `piles`; no work and `OutOfBudget` when the variant has no model or
/// the piles are not understood.
pub(super) fn search_from_piles(
    variant: Variant,
    piles: &[PileSnapshot],
    stock_status: Option<StockStatus>,
    budget: SolveBudget,
    finish: Finisher,
) -> Searched {
    match variant {
        Variant::Klondike(draw) => match klondike::Position::from_piles(draw, piles) {
            Some(start) => klondike::search(&start, budget.nodes, finish),
            None => unknown(),
        },
        Variant::FreeCell(rules) => solve_model(
            Strategy::BestFirst,
            freecell::Position::cells_in_piles(piles)
                .and_then(|cells| freecell::Position::from_piles(rules, cells, piles)),
            budget,
            finish,
        ),
        Variant::Spider(suits) => {
            solve_spider(suits, spider::Position::from_piles(piles), budget, finish)
        }
        Variant::Pyramid(rules) => {
            let recycles = stock_status.and_then(|status| status.recycles_left);
            solve_model(
                Strategy::DepthFirst,
                pyramid::Position::from_piles(rules, piles, recycles.unwrap_or(0)),
                budget,
                finish,
            )
        }
        Variant::Yukon(rules) => solve_model(
            Strategy::DepthFirst,
            yukon::Position::from_piles(rules, piles),
            budget,
            finish,
        ),
        Variant::Scorpion(_) => unknown(),
        Variant::Golf => solve_model(
            Strategy::DepthFirst,
            golf::Position::from_piles(piles),
            budget,
            finish,
        ),
        Variant::TriPeaks => solve_model(
            Strategy::DepthFirst,
            tripeaks::Position::from_piles(piles),
            budget,
            finish,
        ),
    }
}

/// Searches from `start` with `strategy`, or answers `Unknown` when the piles do not fit the model
/// at all.
fn solve_model<M: Model>(
    strategy: Strategy,
    start: Option<M>,
    budget: SolveBudget,
    finish: Finisher,
) -> Searched {
    match start {
        Some(start) => search::run(strategy, &start, budget.nodes, finish),
        None => unknown(),
    }
}

/// Spider: the plain depth-first search for one suit, the pruned multi-phase search for two and
/// four suits.
fn solve_spider(
    suits: SuitCount,
    start: Option<spider::Position>,
    budget: SolveBudget,
    finish: Finisher,
) -> Searched {
    let Some(start) = start else {
        return unknown();
    };
    match suits {
        SuitCount::One => search::run(Strategy::DepthFirst, &start, budget.nodes, finish),
        SuitCount::Two | SuitCount::Four => {
            search::run_pruned(&start, budget.nodes, finish, spider::search_multi)
        }
    }
}
