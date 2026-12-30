//! How hard a win is: the five levels of the curated deals for any deal or position that the
//! solver has just won, from what that search already knows. No second search runs.
//!
//! Three measures give a score: the positions the search generated, the length of the win it
//! found, and whether the game's own rule hints win alone from there. The first two are read on
//! the [`Scale`] of the rules in play, because their size differs by orders of magnitude between
//! games and also between the rule options of one game.
//!
//! A position is read on the scale of whole deals. What is left of a game is shorter and searched
//! faster than the whole, so its level says how hard the rest is in the same terms.

use std::collections::HashSet;

use super::{Difficulty, limits};
use crate::game::{Game, GameOptions, HintKnowledge, Variant, deal_with};
use crate::moves::Move;
use crate::session::position_key;
use crate::solver::{Report, Verdict};

/// Points of a [`Scale`]: the smallest value of the measured deals, each twentieth part, the largest.
pub const SCALE_POINTS: usize = 21;

/// Limits between the five levels.
pub const LEVEL_LIMITS: usize = Difficulty::ALL.len() - 1;

/// The place of the largest value on a scale; the smallest is at 0.
const FULL_SCALE: u64 = 1000;
/// Tenths of the score that come from the positions searched.
const EFFORT_WEIGHT: u64 = 6;
/// Tenths of the score that come from the length of the win.
const LENGTH_WEIGHT: u64 = 4;
const WEIGHT_SUM: u64 = EFFORT_WEIGHT + LENGTH_WEIGHT;
/// What a win by the hints alone takes off the score.
const HINT_BONUS: i64 = 300;
/// Moves after which playing by the hints alone is given up.
const HINT_STEP_CAP: usize = 2_000;

/// What is known about one win.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measures {
    /// Positions the solver generated.
    pub effort: u64,
    /// Moves of the win it found, which need not be the shortest one.
    pub length: u64,
    /// Whether the rule hints alone win.
    pub hints_win: bool,
}

/// How the two counted measures are spread over the measured deals of one set of rules, each as
/// rising values at equal steps through the deals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scale {
    pub effort: [u64; SCALE_POINTS],
    pub length: [u64; SCALE_POINTS],
}

impl Scale {
    /// The score of a win on this scale, higher for a harder one.
    pub fn score(&self, measures: &Measures) -> i64 {
        let counted = EFFORT_WEIGHT * place(&self.effort, measures.effort)
            + LENGTH_WEIGHT * place(&self.length, measures.length);
        let score = i64::try_from(counted / WEIGHT_SUM).unwrap_or(i64::MAX);
        if measures.hints_win {
            score - HINT_BONUS
        } else {
            score
        }
    }
}

/// The scale of one set of rules and the lowest score of every level but the easiest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub scale: Scale,
    pub levels: [i64; LEVEL_LIMITS],
}

impl Limits {
    /// The limits measured for `variant` under `options`, or `None` when these rules were not
    /// measured: a variant without a solver, or rules under which the wins are too few or too much
    /// alike for five levels. Limits of other rules are never used instead.
    pub fn of(variant: Variant, options: GameOptions) -> Option<Self> {
        limits::find(variant.rules().key(), &changed_options(variant, options))
    }

    /// The level of a win.
    pub fn level(&self, measures: &Measures) -> Difficulty {
        self.level_of_score(self.scale.score(measures))
    }

    fn level_of_score(&self, score: i64) -> Difficulty {
        Difficulty::ALL
            .into_iter()
            .skip(1)
            .zip(self.levels)
            .take_while(|(_, limit)| *limit <= score)
            .last()
            .map_or(Difficulty::VeryEasy, |(level, _)| level)
    }
}

/// Where `value` lies among rising `points`, from 0 to [`FULL_SCALE`]. Between two points the place
/// is interpolated; a value that several points share lies in the middle of them, so a measure that
/// hardly varies does not split its deals into easy and hard ones.
fn place(points: &[u64; SCALE_POINTS], value: u64) -> u64 {
    let steps = (SCALE_POINTS - 1) as u64;
    let below = points.partition_point(|&point| point < value);
    let up_to = points.partition_point(|&point| point <= value);
    if up_to > below {
        return (below + up_to - 1) as u64 * FULL_SCALE / (2 * steps);
    }
    match (
        below.checked_sub(1).and_then(|index| points.get(index)),
        points.get(below),
    ) {
        (Some(&low), Some(&high)) => {
            let part = u128::from(value - low) * u128::from(FULL_SCALE) / u128::from(high - low);
            let whole = (below as u64 - 1) * FULL_SCALE;
            (whole + u64::try_from(part).unwrap_or(FULL_SCALE)) / steps
        }
        (None, _) => 0,
        (Some(_), None) => FULL_SCALE,
    }
}

/// The rule options of `variant` that differ from the default in `options`, by their saved names
/// and values, sorted by name. Together with the key of the variant they name a set of rules.
pub fn changed_options(
    variant: Variant,
    options: GameOptions,
) -> Vec<(&'static str, &'static str)> {
    let mut changed: Vec<_> = variant
        .rules()
        .options()
        .iter()
        .filter(|option| !option.is_default(&options))
        .filter_map(|option| Some((option.name, option.value_str(&options)?)))
        .collect();
    changed.sort_unstable();
    changed
}

/// The level of the win in `report`, which the solver found from the position after `played` on
/// the deal of `variant` and `seed` under `options`. `None` for any other verdict and for rules
/// without measured limits.
///
/// The only work beyond the search is one game played by the rule hints, a few milliseconds in a
/// release build, and it is skipped when it could not change the level. `stop` ends that game early,
/// so after a stop the level means nothing and has to be thrown away.
pub fn level_of_win(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    played: &[Move],
    report: &Report,
    stop: &dyn Fn() -> bool,
) -> Option<Difficulty> {
    let Verdict::Winnable { moves } = &report.verdict else {
        return None;
    };
    let limits = Limits::of(variant, options)?;
    let counted = Measures {
        effort: report.nodes,
        length: u64::try_from(moves.len()).unwrap_or(u64::MAX),
        hints_win: false,
    };
    let without_hints = limits.level(&counted);
    if without_hints == Difficulty::VeryEasy {
        return Some(without_hints);
    }
    Some(limits.level(&Measures {
        hints_win: hints_win(variant, seed, options, played, stop),
        ..counted
    }))
}

/// Whether the first rule hint of every position wins the game from the position after `played`.
/// It gives up without a hint, at a repeated position, after [`HINT_STEP_CAP`] moves and once `stop`,
/// asked before every move, answers yes. A move that the game refuses is no win either.
pub fn hints_win(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    played: &[Move],
    stop: &dyn Fn() -> bool,
) -> bool {
    let mut game = deal_with(variant, seed, options);
    played.iter().all(|&mv| game.apply(mv).is_ok()) && follow_hints(game.as_mut(), stop)
}

fn follow_hints(game: &mut dyn Game, stop: &dyn Fn() -> bool) -> bool {
    let mut seen = HashSet::from([position_key(&game.piles())]);
    for _ in 0..HINT_STEP_CAP {
        if game.is_won() {
            return true;
        }
        if stop() {
            return false;
        }
        let moved = game
            .hint(HintKnowledge::DEFAULT)
            .is_some_and(|mv| game.apply(mv).is_ok());
        if !moved || !seen.insert(position_key(&game.piles())) {
            return false;
        }
    }
    game.is_won()
}

#[cfg(test)]
#[path = "rating_tests.rs"]
mod tests;
