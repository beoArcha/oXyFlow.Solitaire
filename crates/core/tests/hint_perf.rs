//! Hint playout benchmark: `cargo test -p oxysol-core --release --test hint_perf -- --ignored
//! --nocapture`. Plays a range of seeds per variant using hints only and applies every hint
//! through the session, so a hint that would return to a position the game already had is
//! skipped. Prints wins, losses/stalls, repeated-position loops, and timing.
//! `OXYSOL_HINT_ONLY` filters by substring of the variant debug name, `OXYSOL_HINT_MODE` selects
//! `rules` (the default: `Session::rule_hint()` only), `player` (`Session::hint()` with player
//! knowledge and stock memory 3) or `full` (`Session::hint()` with full knowledge), and
//! `OXYSOL_HINT_SEEDS` sets the inclusive seed range (`start..=end`, default `0..=199`).

mod perf_support;

use oxysol_core::{HintKnowledge, Move, PileSnapshot, Session, Variant};
use perf_support::{Only, Timing, percent};
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::ops::RangeInclusive;
use std::time::Instant;

const DEFAULT_SEED_START: u32 = 0;
const DEFAULT_SEED_END: u32 = 199;
const STEP_CAP: usize = 2_000;
const MODE_VARIABLE: &str = "OXYSOL_HINT_MODE";
const SEEDS_VARIABLE: &str = "OXYSOL_HINT_SEEDS";
const ONLY_VARIABLE: &str = "OXYSOL_HINT_ONLY";
const RULES_MODE: &str = "rules";
const PLAYER_MODE: &str = "player";
const FULL_MODE: &str = "full";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HintMode {
    Rules,
    Player,
    Full,
}

impl HintMode {
    fn from_env(variable: &str) -> Self {
        match std::env::var(variable).unwrap_or_default().as_str() {
            PLAYER_MODE => Self::Player,
            FULL_MODE => Self::Full,
            _ => Self::Rules,
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Rules => RULES_MODE,
            Self::Player => PLAYER_MODE,
            Self::Full => FULL_MODE,
        }
    }

    fn configure(self, session: &mut Session) {
        if let Some(knowledge) = self.knowledge() {
            assert_eq!(session.set_hint_knowledge(knowledge), Ok(()));
        }
    }

    fn hint(self, session: &Session) -> Option<Move> {
        match self {
            Self::Rules => session.rule_hint(),
            Self::Player | Self::Full => session.hint(),
        }
    }

    fn knowledge(self) -> Option<HintKnowledge> {
        match self {
            Self::Rules => None,
            Self::Player => Some(HintKnowledge::DEFAULT),
            Self::Full => Some(HintKnowledge::Full),
        }
    }
}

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
    hints: u32,
    timing: Timing,
}

impl Tally {
    fn line(&self, variant: Variant, seeds: u32) -> String {
        let mean_ms = if self.hints == 0 {
            0.0
        } else {
            self.timing.total_ms() / f64::from(self.hints)
        };
        format!(
            "{variant:?}: won {}/{} ({:.1}%), stuck {}, repeated {}, capped {} | avg steps {}, total {:.0} ms, mean {:.3} ms/hint, slowest hint {:.2} ms",
            self.won,
            seeds,
            percent(self.won, seeds),
            self.stuck,
            self.repeated,
            self.capped,
            self.total_steps / u64::from(seeds),
            self.timing.total_ms(),
            mean_ms,
            self.timing.slowest_ms(),
        )
    }
}

fn play_seed(variant: Variant, seed: u32, mode: HintMode, tally: &mut Tally) {
    let mut session = Session::new(variant, u64::from(seed));
    mode.configure(&mut session);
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
        let hint = mode.hint(&session);
        tally.timing.record(t0.elapsed());
        tally.hints += 1;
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

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn play_two_hundred_seeds_by_hints_only() {
    let only = Only::from_env(ONLY_VARIABLE);
    let mode = HintMode::from_env(MODE_VARIABLE);
    let range = seed_range();
    let seeds = range.end().saturating_sub(*range.start()).saturating_add(1);
    println!(
        "hint_perf mode={} seeds={}..={}",
        mode.id(),
        range.start(),
        range.end()
    );
    for variant in Variant::ALL {
        if !only.accepts(variant) {
            continue;
        }
        let mut tally = Tally::default();
        for seed in range.clone() {
            play_seed(variant, seed, mode, &mut tally);
        }
        println!("{}", tally.line(variant, seeds));
    }
}
