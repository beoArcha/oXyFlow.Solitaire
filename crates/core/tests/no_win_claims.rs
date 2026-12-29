//! No-win claims audit: `cargo test -p oxysol-core --release --test no_win_claims -- --ignored
//! --nocapture`. Plays rule hints through `Session` for every variant and seed in
//! `OXYSOL_NO_WIN_SEEDS` (default `0..=19`), checks every `HintAnswer::NoWinPossible` against the
//! full-knowledge `solve_from_with` of that position, and prints claims and search timing per
//! variant. `OXYSOL_NO_WIN_ONLY` filters by substring of the variant debug name.

use oxysol_core::{
    HintAnswer, HintKnowledge, Session, SolveBudget, Variant, Verdict, solve_from_with,
};
use std::ops::RangeInclusive;
use std::time::{Duration, Instant};

const DEFAULT_SEED_START: u32 = 0;
const DEFAULT_SEED_END: u32 = 19;
const STEP_CAP: usize = 2_000;
const SEEDS_VARIABLE: &str = "OXYSOL_NO_WIN_SEEDS";
const ONLY_VARIABLE: &str = "OXYSOL_NO_WIN_ONLY";

fn seed_range() -> RangeInclusive<u32> {
    std::env::var(SEEDS_VARIABLE)
        .ok()
        .and_then(|text| parse_seed_range(&text))
        .unwrap_or(DEFAULT_SEED_START..=DEFAULT_SEED_END)
}

fn parse_seed_range(text: &str) -> Option<RangeInclusive<u32>> {
    let (start, end) = text.split_once("..=")?;
    let start = start.parse().ok()?;
    let end = end.parse().ok()?;
    (start <= end).then_some(start..=end)
}

fn only_accepts(variant: Variant) -> bool {
    let text = std::env::var(ONLY_VARIABLE).unwrap_or_default();
    text.is_empty() || format!("{variant:?}").contains(&text)
}

#[derive(Default)]
struct Tally {
    claims: u32,
    lost: u32,
    unknown: u32,
    won: u32,
    searches: u32,
    total: Duration,
    worst: Duration,
}

impl Tally {
    fn record(&mut self, took: Duration) {
        self.searches += 1;
        self.total += took;
        self.worst = self.worst.max(took);
    }

    fn mean_ms(&self) -> f64 {
        if self.searches == 0 {
            0.0
        } else {
            self.total.as_secs_f64() * 1000.0 / f64::from(self.searches)
        }
    }

    fn worst_ms(&self) -> f64 {
        self.worst.as_secs_f64() * 1000.0
    }

    fn line(&self, variant: Variant, seeds: u32) -> String {
        format!(
            "{variant:?}: games {}, claims {}, lost {}, unknown {}, won {}, searches {}, mean {:.3} ms, worst {:.2} ms",
            seeds,
            self.claims,
            self.lost,
            self.unknown,
            self.won,
            self.searches,
            self.mean_ms(),
            self.worst_ms()
        )
    }
}

fn claim_no_win(session: &Session, variant: Variant, seed: u32, tally: &mut Tally) {
    tally.claims += 1;
    let options = session.options();
    let played = session.played();
    let budget = SolveBudget::default_for_with(variant, options);
    let verdict = solve_from_with(variant, u64::from(seed), options, played, budget);
    let winner = match verdict {
        Verdict::Unwinnable => {
            tally.lost += 1;
            None
        }
        Verdict::Unknown => {
            tally.unknown += 1;
            None
        }
        Verdict::Winnable { moves } => {
            tally.won += 1;
            Some(moves)
        }
    };
    let piles = session.game().piles();
    assert!(
        winner.is_none(),
        "{variant:?} seed {seed}: no-win claimed after {} moves but the solver wins with {winner:?}; piles: {piles:?}",
        played.len()
    );
}

fn check_stall(session: &mut Session, variant: Variant, seed: u32, tally: &mut Tally) {
    let started = Instant::now();
    let answer = session.hint_answer();
    let took = started.elapsed();
    tally.record(took);
    let stalled = matches!(answer, HintAnswer::NoMove | HintAnswer::NoWinPossible);
    assert!(
        stalled,
        "{variant:?} seed {seed}: stall answered with {answer:?}"
    );
    if matches!(answer, HintAnswer::NoWinPossible) {
        claim_no_win(session, variant, seed, tally);
    }
}

fn play_seed(variant: Variant, seed: u32, tally: &mut Tally) {
    let mut session = Session::new(variant, u64::from(seed));
    assert_eq!(session.set_hint_knowledge(HintKnowledge::Rules), Ok(()));
    let mut steps = 0usize;
    loop {
        if session.game().is_won() || steps >= STEP_CAP {
            break;
        }
        let Some(mv) = session.rule_hint() else {
            check_stall(&mut session, variant, seed, tally);
            break;
        };
        assert_eq!(session.apply(mv), Ok(()), "{variant:?} seed {seed}: {mv:?}");
        steps += 1;
    }
}

#[test]
#[ignore = "audit/benchmark: run with --release -- --ignored --nocapture"]
fn no_win_claims_never_disagree_with_the_solver() {
    let range = seed_range();
    let seeds = range.end().saturating_sub(*range.start()).saturating_add(1);
    println!("no_win_claims seeds={}..={}", range.start(), range.end());
    for variant in Variant::ALL {
        if !only_accepts(variant) {
            continue;
        }
        let mut tally = Tally::default();
        for seed in range.clone() {
            play_seed(variant, seed, &mut tally);
        }
        println!("{}", tally.line(variant, seeds));
    }
}
