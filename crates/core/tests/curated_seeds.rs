//! Every curated seed is proven winnable at `SolveBudget::default_for` and its move list wins the
//! deal when replayed; on that winning line the first forced finish is replayed from the record at
//! that point. The win also gets the level the deal is listed under. Solving every curated deal is slow, so it runs in release only; the first very easy
//! deal of every variant runs in the normal suite.

#[path = "support/forced_finish.rs"]
mod forced_finish;

use oxysol_core::curated::rating::level_of_win;
use oxysol_core::curated::{Difficulty, seeds};
use oxysol_core::solver::{SolveBudget, Verdict, has_model, solve_report};
use oxysol_core::{GameOptions, Move, Session, Variant};
use std::time::{Duration, Instant};

/// The variants whose winning lines are expected to present no forced finish: a game whose
/// `finishing_moves` is a bounded search that never turns a stock card can miss it. No variant does
/// today, so a new one fails the assertion and needs a look at its `finishing_moves` before it is
/// added here.
const NO_FORCED_FINISH: &[Variant] = &[];

/// The variants whose first very easy deal alone is won without a forced finish. The finish of
/// Canfield waits until the stock and the waste are empty, and the line of that deal ends with a
/// card from the waste; lines of its other curated deals do reach a finish.
const FIRST_DEAL_WITHOUT_FORCED_FINISH: &[Variant] = &[Variant::Canfield];

fn winning_moves(verdict: Verdict) -> Option<Vec<Move>> {
    match verdict {
        Verdict::Winnable { moves } => Some(moves),
        Verdict::Unwinnable | Verdict::Unknown => None,
    }
}

/// What the winning line of one solved deal gave.
struct Solved {
    moves: usize,
    /// The 0-based index of the move after which `forced_finish()` first answered, if it did.
    forced_at: Option<usize>,
}

impl Solved {
    /// The moves of the winning line still to play after the first forced finish.
    fn remaining(&self) -> Option<usize> {
        self.forced_at.map(|at| self.moves - 1 - at)
    }
}

/// The remaining moves as the printed text.
fn before_the_end(left: usize) -> String {
    if left == 1 {
        "1 move before the end".to_owned()
    } else {
        format!("{left} moves before the end")
    }
}

/// Solves `seed` of `variant` at `SolveBudget::default_for`, replays the winning line through a
/// [`Session`] and requires a win of the listed `level`. On the way it asks `forced_finish()` after every move but the
/// last and replays the first answer from a session restored from the record at that point.
fn solve_and_replay(variant: Variant, level: Difficulty, seed: u64) -> Solved {
    let report = solve_report(variant, seed, SolveBudget::default_for(variant));
    let rated = level_of_win(variant, seed, GameOptions::DEFAULT, &[], &report, &|| false);
    let moves = winning_moves(report.verdict);
    assert!(
        moves.is_some(),
        "{variant:?} {level:?} seed {seed} is not proven winnable"
    );
    assert_eq!(rated, Some(level), "{variant:?} seed {seed}");
    let moves = moves.unwrap_or_default();
    let mut session = Session::new(variant, seed);
    let mut forced_at = None;
    let last = moves.len().saturating_sub(1);
    for (index, mv) in moves.iter().copied().enumerate() {
        assert_eq!(
            session.apply(mv),
            Ok(()),
            "{variant:?} {level:?} seed {seed}: move {index} {mv:?} was rejected"
        );
        if forced_at.is_none()
            && index < last
            && let Some(finish) = session.forced_finish()
        {
            forced_finish::replay(&session, &finish, &format!("{variant:?} seed {seed}"));
            forced_at = Some(index);
        }
    }
    assert!(
        session.game().is_won(),
        "{variant:?} {level:?} seed {seed} does not win"
    );
    Solved {
        moves: moves.len(),
        forced_at,
    }
}

#[test]
fn one_very_easy_deal_per_variant_is_winnable_and_replays() {
    let mut slowest = Duration::ZERO;
    let mut without_finish = Vec::new();
    for variant in Variant::ALL
        .into_iter()
        .filter(|&variant| has_model(variant))
    {
        let Some(&seed) = seeds(variant, Difficulty::VeryEasy).first() else {
            panic!("{variant:?} has a solver but no very easy curated seed");
        };
        let started = Instant::now();
        let solved = solve_and_replay(variant, Difficulty::VeryEasy, seed);
        let took = started.elapsed();
        slowest = slowest.max(took);
        let finish = solved.remaining();
        println!(
            "{variant:?} seed {seed}: {} moves, {:.0} ms, forced finish {}",
            solved.moves,
            took.as_secs_f64() * 1000.0,
            finish.map_or_else(|| "never".to_owned(), before_the_end),
        );
        if solved.forced_at.is_none() {
            without_finish.push(variant);
        }
    }
    println!(
        "slowest variant {:.0} ms, without a forced finish {without_finish:?}",
        slowest.as_secs_f64() * 1000.0
    );
    assert_eq!(without_finish, FIRST_DEAL_WITHOUT_FORCED_FINISH);
}

#[test]
#[ignore = "slow in debug: solves every curated deal; a release run takes 12-17 s"]
fn every_curated_seed_is_winnable_and_replays() {
    let mut without_finish = Vec::new();
    for variant in Variant::ALL
        .into_iter()
        .filter(|&variant| has_model(variant))
    {
        let mut finishes = 0u32;
        let mut deals = 0u32;
        for level in Difficulty::ALL {
            for &seed in seeds(variant, level) {
                let solved = solve_and_replay(variant, level, seed);
                deals += 1;
                if solved.forced_at.is_some() {
                    finishes += 1;
                }
            }
        }
        println!("{variant:?}: {finishes} of {deals} deals reach a forced finish");
        if finishes == 0 {
            without_finish.push(variant);
        }
    }
    assert_eq!(without_finish, NO_FORCED_FINISH);
}
