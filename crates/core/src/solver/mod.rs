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
pub(crate) mod yukon;

pub use recipe::SolverRecipe;

use crate::game::{
    DrawCount, FreeCellRules, Game, GameOptions, PyramidRules, ScorpionRules, SuitCount, Variant,
    YukonRules, deal_with,
};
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
    pub const fn default_for(variant: Variant) -> Self {
        match default_budget(variant) {
            Some(nodes) => Self::nodes(nodes),
            None => Self::nodes(0),
        }
    }
}

/// Default node budget for `variant`, or `None` when the solver has no model for it.
pub const fn default_budget(variant: Variant) -> Option<u64> {
    match variant {
        Variant::Klondike(DrawCount::One | DrawCount::Three) => Some(DEFAULT_KLONDIKE_NODES),
        Variant::FreeCell(
            FreeCellRules::Classic
            | FreeCellRules::BakersGame
            | FreeCellRules::EightOff
            | FreeCellRules::SeahavenTowers,
        ) => Some(DEFAULT_FREECELL_NODES),
        Variant::Spider(SuitCount::One) => Some(DEFAULT_SPIDER_NODES),
        Variant::Spider(SuitCount::Two | SuitCount::Four) => Some(DEFAULT_SPIDER_MULTI_NODES),
        Variant::Pyramid(PyramidRules::Relaxed | PyramidRules::Classic) => {
            Some(DEFAULT_PYRAMID_NODES)
        }
        Variant::Yukon(
            YukonRules::Classic | YukonRules::Russian | YukonRules::Alaska | YukonRules::Moosehide,
        ) => Some(DEFAULT_YUKON_NODES),
        Variant::Yukon(YukonRules::Australian) => Some(DEFAULT_AUSTRALIAN_NODES),
        Variant::Scorpion(
            ScorpionRules::Classic | ScorpionRules::Wasp | ScorpionRules::ThreeBlindMice,
        ) => None,
        Variant::Golf => Some(DEFAULT_GOLF_NODES),
        Variant::TriPeaks => Some(DEFAULT_TRIPEAKS_NODES),
    }
}

/// Whether the solver has a model of `variant`. Without one, [`solve`] answers `Unknown` at once,
/// so a search for a winnable deal of that variant cannot succeed.
pub const fn has_model(variant: Variant) -> bool {
    default_budget(variant).is_some()
}

pub const DEFAULT_KLONDIKE_NODES: u64 = 100_000;
pub const DEFAULT_FREECELL_NODES: u64 = 100_000;
pub const DEFAULT_SPIDER_NODES: u64 = 60_000;
pub const DEFAULT_SPIDER_MULTI_NODES: u64 = 150_000;
pub const DEFAULT_PYRAMID_NODES: u64 = 500_000;
pub const DEFAULT_YUKON_NODES: u64 = 100_000;
pub const DEFAULT_AUSTRALIAN_NODES: u64 = 300_000;
pub const DEFAULT_GOLF_NODES: u64 = 1_600_000;
pub const DEFAULT_TRIPEAKS_NODES: u64 = 600_000;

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
    solve_from(variant, seed, &[], budget)
}

/// Like [`solve`], and also reports how many positions were generated (at most `budget.nodes`
/// unless the deal is won at once).
pub fn solve_report(variant: Variant, seed: u64, budget: SolveBudget) -> Report {
    report_from(variant, seed, &[], budget)
}

/// Solves the position reached by `played` on the deal of `variant` and `seed`, with the default
/// rules. The moves of `Winnable` start at that position, so there are none when it is already won.
/// A move of `played` that is not legal gives `Unknown`.
pub fn solve_from(variant: Variant, seed: u64, played: &[Move], budget: SolveBudget) -> Verdict {
    report_from(variant, seed, played, budget).verdict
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
    report_from_with(variant, seed, GameOptions::DEFAULT, played, budget, stop)
}

fn report_from(variant: Variant, seed: u64, played: &[Move], budget: SolveBudget) -> Report {
    report_from_with(
        variant,
        seed,
        GameOptions::DEFAULT,
        played,
        budget,
        &never_stop,
    )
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
    let at_once = |verdict| Report {
        verdict,
        nodes: 0,
        stopped: false,
    };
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
    let searched = search_from_piles(variant, &game.piles(), game.stock_status(), budget, hooks);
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

fn replays_to_win_with<'a>(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    moves: impl IntoIterator<Item = &'a Move>,
) -> bool {
    replayed_with(variant, seed, options, moves).is_some_and(|game| game.is_won())
}
