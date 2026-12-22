//! The scan of one variant: the pool of winnable seeds and the replay check.

use oxysol_core::curated::PER_LEVEL;
use oxysol_core::curated::rating::hints_win;
use oxysol_core::solver::{SolveBudget, Verdict, solve_report_with};
use oxysol_core::{GameOptions, Move, Variant, deal};

use super::CuratedSeedsError;
use super::score::{Candidate, LEVELS, Scored, name, pick, score_pool};

const POOL_TARGET: usize = 60;
const FIRST_SCAN_END: u64 = 999;
const LAST_SEED: u64 = 4999;

/// The result of scanning one variant: the sorted pool and the picked seeds per level.
pub struct VariantScan {
    pub variant: Variant,
    pub scanned_to: u64,
    pub sorted: Vec<Scored>,
    pub picks: [[usize; PER_LEVEL]; LEVELS],
}

impl VariantScan {
    pub fn pick(&self, level: usize, slot: usize) -> &Scored {
        &self.sorted[self.picks[level][slot]]
    }
}

/// The winnable deals of one set of rules, in seed order, and the last seed that was tried.
pub struct Pool {
    pub deals: Vec<Candidate>,
    pub scanned_to: u64,
}

/// Fewest winnable deals of a pool: three for each of the five levels.
pub const POOL_MINIMUM: usize = LEVELS * PER_LEVEL;

/// Scans seeds from 0 until the pool holds 60 winnable seeds, or seed 999 has passed with at least
/// 15, or seed 4999 is reached.
pub fn pool(variant: Variant, options: GameOptions) -> Pool {
    let budget = SolveBudget::default_for_with(variant, options);
    let mut deals = Vec::new();
    let mut scanned_to = 0;
    for seed in 0..=LAST_SEED {
        let enough = deals.len() >= POOL_TARGET;
        let enough_after_first_scan = seed > FIRST_SCAN_END && deals.len() >= POOL_MINIMUM;
        if enough || enough_after_first_scan {
            break;
        }
        scanned_to = seed;
        let report = solve_report_with(variant, seed, options, budget);
        if let Verdict::Winnable { moves } = report.verdict {
            deals.push(Candidate {
                seed,
                effort: report.nodes,
                length: u64::try_from(moves.len()).unwrap_or(u64::MAX),
                hint_win: hints_win(variant, seed, options, &[], &|| false),
                moves,
            });
        }
    }
    Pool { deals, scanned_to }
}

/// Measures the pool of `variant` with the default rules, then picks and re-verifies the seeds of
/// every level.
pub fn variant(variant: Variant) -> Result<VariantScan, CuratedSeedsError> {
    let Pool {
        deals: pool,
        scanned_to,
    } = pool(variant, GameOptions::DEFAULT);
    let found = pool.len();
    let sorted = score_pool(pool);
    let picks = pick(&sorted).ok_or_else(|| CuratedSeedsError::TooFewWinnable {
        variant: name(variant),
        found,
        last: scanned_to,
        needed: POOL_MINIMUM,
    })?;
    let scan = VariantScan {
        variant,
        scanned_to,
        sorted,
        picks,
    };
    for level in 0..LEVELS {
        for slot in 0..PER_LEVEL {
            let chosen = &scan.pick(level, slot).candidate;
            if !replays(variant, chosen.seed, &chosen.moves) {
                return Err(CuratedSeedsError::NotReplayable {
                    variant: name(variant),
                    seed: chosen.seed,
                });
            }
        }
    }
    Ok(scan)
}

/// Whether the move list wins the deal of `variant` and `seed` when applied in order.
pub fn replays(variant: Variant, seed: u64, moves: &[Move]) -> bool {
    let mut game = deal(variant, seed);
    moves.iter().all(|&mv| game.apply(mv).is_ok()) && game.is_won()
}
