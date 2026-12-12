//! Hint playout benchmark: `cargo test -p oxysol-core --release --test hint_perf -- --ignored
//! --nocapture`. Plays seeds 0..=199 per variant using `Session::hint()` only and applies every
//! hint through the session, so a hint that would return to a position the game already had is
//! skipped. Prints wins, losses/stalls, repeated-position loops, and timing. `OXYSOL_HINT_ONLY`
//! filters by substring of the variant debug name.

mod perf_support;

use oxysol_core::{PileSnapshot, Session, Variant};
use perf_support::{Only, Timing, percent};
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::time::Instant;

const SEEDS: u32 = 200;
const STEP_CAP: usize = 2_000;
const ONLY_VARIABLE: &str = "OXYSOL_HINT_ONLY";

fn hash_piles(piles: &[PileSnapshot]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for pile in piles {
        pile.pile.hash(&mut hasher);
        pile.cards.len().hash(&mut hasher);
        for card in &pile.cards {
            card.card.id.0.hash(&mut hasher);
            card.face_up.hash(&mut hasher);
        }
    }
    hasher.finish()
}

#[derive(Default)]
struct Tally {
    won: u32,
    stuck: u32,
    repeated: u32,
    capped: u32,
    total_steps: u64,
    timing: Timing,
}

impl Tally {
    fn line(&self, variant: Variant) -> String {
        format!(
            "{variant:?}: won {}/{} ({:.1}%), stuck {}, repeated {}, capped {} | avg steps {}, total {:.0} ms, slowest hint {:.2} ms",
            self.won,
            SEEDS,
            percent(self.won, SEEDS),
            self.stuck,
            self.repeated,
            self.capped,
            self.total_steps / u64::from(SEEDS),
            self.timing.total_ms(),
            self.timing.slowest_ms(),
        )
    }
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn play_two_hundred_seeds_by_hints_only() {
    let only = Only::from_env(ONLY_VARIABLE);
    for variant in Variant::ALL {
        if !only.accepts(variant) {
            continue;
        }
        let mut tally = Tally::default();
        for seed in 0..u64::from(SEEDS) {
            let mut session = Session::new(variant, seed);
            let mut seen = HashSet::new();
            seen.insert(hash_piles(&session.game().piles()));
            let mut steps = 0usize;
            loop {
                if session.game().is_won() {
                    tally.won += 1;
                    break;
                }
                if steps >= STEP_CAP {
                    tally.capped += 1;
                    break;
                }
                let t0 = Instant::now();
                let hint = session.hint();
                let took = t0.elapsed();
                tally.timing.record(took);
                let Some(mv) = hint else {
                    tally.stuck += 1;
                    break;
                };
                assert_eq!(session.apply(mv), Ok(()), "{variant:?} seed {seed}: {mv:?}");
                steps += 1;
                if !seen.insert(hash_piles(&session.game().piles())) {
                    tally.repeated += 1;
                    break;
                }
            }
            tally.total_steps += u64::try_from(steps).unwrap_or(0);
        }
        println!("{}", tally.line(variant));
    }
}
