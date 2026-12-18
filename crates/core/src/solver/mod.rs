//! A bounded solver: for a deal, or a position of a game of that deal, it answers "winnable" with
//! the winning moves, "unwinnable", or "unknown within the budget". The budget is a count of generated positions, never time, so the
//! core stays clock-free and the answer for one input never changes.
//!
//! Every game has its own compact model of the rules ([`search::Model`]) built from the game's
//! piles. The search walks the models, so it is fast; the engine is used to reach the position and
//! to check the result: the moves played and the winning line are replayed on a fresh deal and
//! must end in `is_won()`, otherwise the answer is `Unknown`. The solver sees the whole deal, face-down cards and stock order
//! included, so it decides whether the deal as dealt can be won (the "thoroughly solvable"
//! notion of the Klondike literature), not whether a player without that knowledge could win it.
//!
//! A game without a model ([`has_model`] is false) answers `Unknown` for every deal at once,
//! with no nodes spent.

mod board;
mod face;
pub(crate) mod freecell;
pub(crate) mod golf;
mod hash;
pub(crate) mod klondike;
mod packed;
mod position_search;
pub(crate) mod pyramid;
pub(crate) mod recipe;
mod search;
pub(crate) mod spider;
#[cfg(test)]
mod tests;
pub(crate) mod tripeaks;
mod waste;
pub(crate) mod yukon;

pub use position_search::solve_from_piles;
pub use recipe::{HEAVY_THRESHOLD_BYTES, SolverRecipe};

use crate::game::{Game, GameOptions, Variant, deal_with};
use crate::moves::Move;
use position_search::search_from_piles;
use search::{Hooks, Outcome};

/// What the solver found out about a deal or a position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// It can be won; `moves` win it when applied in order to the deal or position asked about.
    Winnable { moves: Vec<Move> },
    /// The search space was exhausted within the budget and holds no win.
    Unwinnable,
    /// The budget ran out first, or the answer could not be verified.
    Unknown,
}

/// How much work the solver may do: the number of positions it may generate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolveBudget {
    pub nodes: u64,
}

impl SolveBudget {
    pub const fn nodes(nodes: u64) -> Self {
        Self { nodes }
    }

    /// The budget that answers most deals of `variant` in about half a second in a release build.
    pub fn default_for(variant: Variant) -> Self {
        Self::default_for_with(variant, GameOptions::DEFAULT)
    }

    /// The default budget for `variant` under `options` (narrowed with [`GameOptions::for_variant`]).
    pub fn default_for_with(variant: Variant, options: GameOptions) -> Self {
        Self::nodes(default_budget_with(variant, options).unwrap_or(0))
    }
}

/// Default node budget for `variant` with default options, or `None` when the solver has no model
/// for it.
pub fn default_budget(variant: Variant) -> Option<u64> {
    default_budget_with(variant, GameOptions::DEFAULT)
}

/// Default node budget for `variant` under `options`, or `None` when the solver has no model for
/// it.
pub fn default_budget_with(variant: Variant, options: GameOptions) -> Option<u64> {
    let options = options.for_variant(variant);
    variant
        .rules()
        .solver()
        .map(|recipe| recipe.budget_for(options))
}

/// Whether the solver has a model of `variant`. Without one, [`solve`] answers `Unknown` at once,
/// so a search for a winnable deal of that variant cannot succeed.
pub fn has_model(variant: Variant) -> bool {
    variant.rules().solver().is_some()
}

/// Whether searching `variant` under `options` can exceed [`HEAVY_THRESHOLD_BYTES`] (10 MiB) of
/// solver heap (decision T-70), so at most one heavy search runs at a time.
///
/// Variants without a solver model are never heavy.
pub fn is_heavy_search(variant: Variant, options: GameOptions) -> bool {
    let options = options.for_variant(variant);
    variant
        .rules()
        .solver()
        .is_some_and(|recipe| recipe.is_heavy(options))
}

/// How many candidate positions a search examines between two questions to the stop signal of
/// [`solve_stoppable`]. Every candidate counts, also a duplicate or dead one that adds no node, so
/// a search that is told to stop ends within this many more candidates, a few milliseconds in a
/// release build for every variant.
pub const STOP_POLL_NODES: u64 = 1024;

/// A verdict together with the positions it cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub verdict: Verdict,
    pub nodes: u64,
    /// The stop signal ended the search; the verdict is then `Unknown` and proves nothing.
    pub stopped: bool,
}

/// Solves the deal of `variant` and `seed`, with the default rules, within `budget`.
pub fn solve(variant: Variant, seed: u64, budget: SolveBudget) -> Verdict {
    solve_with(variant, seed, GameOptions::DEFAULT, budget)
}

/// Solves the deal of `variant` and `seed`, under `options`, within `budget`. Answers
/// `Verdict::Unknown` at 0 nodes when the solver does not cover `options` for `variant`.
pub fn solve_with(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    budget: SolveBudget,
) -> Verdict {
    solve_from_with(variant, seed, options, &[], budget)
}

/// Like [`solve`], and also reports how many positions were generated (at most `budget.nodes`
/// unless the deal is won at once).
pub fn solve_report(variant: Variant, seed: u64, budget: SolveBudget) -> Report {
    solve_report_with(variant, seed, GameOptions::DEFAULT, budget)
}

/// Like [`solve_with`], and also reports how many positions were generated (at most
/// `budget.nodes` unless the deal is won at once).
pub fn solve_report_with(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    budget: SolveBudget,
) -> Report {
    report_from_with(variant, seed, options, &[], budget, &never_stop)
}

/// Solves the position reached by `played` on the deal of `variant` and `seed`, with the default
/// rules. The moves of `Winnable` start at that position, so there are none when it is already won.
/// A move of `played` that is not legal gives `Unknown`.
pub fn solve_from(variant: Variant, seed: u64, played: &[Move], budget: SolveBudget) -> Verdict {
    solve_from_with(variant, seed, GameOptions::DEFAULT, played, budget)
}

/// Solves the position reached by `played` on the deal of `variant` and `seed` under `options`.
/// The moves of `Winnable` start at that position, so there are none when it is already won. A
/// move of `played` that is not legal, or `options` not covered by the solver, gives `Unknown`.
pub fn solve_from_with(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    played: &[Move],
    budget: SolveBudget,
) -> Verdict {
    report_from_with(variant, seed, options, played, budget, &never_stop).verdict
}

/// Like [`solve_from`], and also reports the positions generated. The search asks `stop` every
/// [`STOP_POLL_NODES`] candidate positions; once it answers true, the search ends with `Unknown` and
/// `stopped: true`. A `stop` that never answers true gives the verdict and node count of
/// [`solve_from`]. The caller builds the signal (a flag, a clock); the core never waits.
pub fn solve_stoppable(
    variant: Variant,
    seed: u64,
    played: &[Move],
    budget: SolveBudget,
    stop: &dyn Fn() -> bool,
) -> Report {
    solve_stoppable_with(variant, seed, GameOptions::DEFAULT, played, budget, stop)
}

/// Like [`solve_from_with`], and also reports the positions generated and polls `stop` every
/// [`STOP_POLL_NODES`] candidate positions.
pub fn solve_stoppable_with(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    played: &[Move],
    budget: SolveBudget,
    stop: &dyn Fn() -> bool,
) -> Report {
    report_from_with(variant, seed, options, played, budget, stop)
}

fn never_stop() -> bool {
    false
}

pub(in crate::solver) fn report_from_with(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    played: &[Move],
    budget: SolveBudget,
    stop: &dyn Fn() -> bool,
) -> Report {
    let options = options.for_variant(variant);
    let at_once = |verdict| Report {
        verdict,
        nodes: 0,
        stopped: false,
    };
    if !variant
        .rules()
        .solver()
        .is_some_and(|recipe| recipe.covers(options))
    {
        return at_once(Verdict::Unknown);
    }
    let Some(game) = replayed_with(variant, seed, options, played) else {
        return at_once(Verdict::Unknown);
    };
    if game.is_won() {
        return at_once(Verdict::Winnable { moves: Vec::new() });
    }
    let finish = |moves: &[Move]| finishing_tail(variant, seed, options, played, moves);
    let hooks = Hooks {
        finish: &finish,
        stop,
    };
    let searched = search_from_piles(
        variant,
        options,
        &game.piles(),
        game.stock_status(),
        budget,
        hooks,
    );
    let stopped = matches!(searched.outcome, Outcome::Stopped);
    let verdict = match searched.outcome {
        Outcome::Won(moves)
            if replays_to_win_with(variant, seed, options, played.iter().chain(&moves)) =>
        {
            Verdict::Winnable { moves }
        }
        Outcome::Exhausted(_) => Verdict::Unwinnable,
        Outcome::Won(_) | Outcome::OutOfBudget | Outcome::Stopped => Verdict::Unknown,
    };
    Report {
        verdict,
        nodes: searched.nodes,
        stopped,
    }
}

/// A fresh deal after `moves`, or `None` when one of them is not legal.
fn replayed_with<'a>(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    moves: impl IntoIterator<Item = &'a Move>,
) -> Option<Box<dyn Game>> {
    let mut game = deal_with(variant, seed, options);
    for &mv in moves {
        game.apply(mv).ok()?;
    }
    Some(game)
}

/// The engine's own finishing moves after `played` and `moves`, when it knows a certain win.
fn finishing_tail(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    played: &[Move],
    moves: &[Move],
) -> Option<Vec<Move>> {
    replayed_with(variant, seed, options, played.iter().chain(moves))?.forced_finish()
}

/// Whether `moves` are all legal on a fresh deal and the last one wins.
#[cfg(test)]
pub(crate) fn replays_to_win<'a>(
    variant: Variant,
    seed: u64,
    moves: impl IntoIterator<Item = &'a Move>,
) -> bool {
    replays_to_win_with(variant, seed, GameOptions::DEFAULT, moves)
}

pub(crate) fn replays_to_win_with<'a>(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    moves: impl IntoIterator<Item = &'a Move>,
) -> bool {
    replayed_with(variant, seed, options, moves).is_some_and(|game| game.is_won())
}
