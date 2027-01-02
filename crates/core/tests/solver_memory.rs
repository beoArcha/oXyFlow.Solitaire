//! Checks the static solver memory formula against measured peak heap bytes for every
//! variant with a model, and verifies that the worst pair of lanes stays within 32 MiB.
//!
//! Runs with `harness = false` so tests execute sequentially and no other thread pollutes the
//! global byte counter.

#[path = "support/lost_spider_table.rs"]
mod lost_spider_table;
#[path = "support/peak_alloc.rs"]
mod peak_alloc;

use lost_spider_table::lost_spider_table;
use oxysol_core::solver::{
    HEAVY_THRESHOLD_BYTES, SolveBudget, Verdict, default_budget_with, has_model, is_heavy_search,
    solve_from_piles, solve_report_with,
};
use oxysol_core::{
    DrawCount, FreeCellRules, GameOptions, MonteCarloRules, PyramidRules, ScorpionRules,
    StockPasses, SuitCount, Variant, YukonRules,
};
use peak_alloc::{PeakAllocator, measure_peak};
use std::process::ExitCode;

#[global_allocator]
static ALLOCATOR: PeakAllocator = PeakAllocator;

const MIB: usize = 1024 * 1024;
const LANE_PAIR_LIMIT_BYTES: usize = 32 * MIB;
const CHUNK_NODES: u64 = 4096;
const HEAP_ENTRY_BYTES: usize = 8;
const VISITED_LOAD_NUM: u64 = 7;
const VISITED_LOAD_DEN: u64 = 10;
const VISITED_MIN_SLOTS: u64 = 4;
const HASH_RESERVE_CAP: u64 = 1 << 18;
const HASH_LOAD_NUM: u64 = 7;
const HASH_LOAD_DEN: u64 = 8;
const HASH_GROUP_BYTES: usize = 16;
/// Bytes of one beam back link: parent index and step code, padded.
const TRAIL_LINK_BYTES: usize = 8;
/// Visited-table key bytes of a beam phase, which folds position keys to 64 bits.
const BEAM_KEY_BYTES: usize = 8;
/// Bounded allowance for step buffers, DFS recursion stack, root layout and chunk metadata.
const OVERHEAD_BYTES: usize = 512 * 1024;

#[derive(Clone, Copy)]
enum VisitedKind {
    Table,
    HashSet,
}

#[derive(Clone, Copy)]
struct MemorySpec {
    node_bytes: usize,
    key_bytes: usize,
    visited: VisitedKind,
    has_heap: bool,
    seed: u64,
    phased: Option<PhasedSpec>,
}

/// A search in phases that each free their memory: best-first phases capped at
/// `best_first_cap` positions and beam phases with back links and a 64-bit visited table over
/// the whole budget. A beam reserves one level up front: `width` live positions (`live_bytes`
/// each) and `width * (children + 1)` candidates (`candidate_bytes` each, code included), the
/// extra child being the deal Spider adds after its ranked moves. This holds for one stratum,
/// which Spider uses; with more strata a level could outgrow its reservation.
#[derive(Clone, Copy)]
struct PhasedSpec {
    best_first_cap: u64,
    width: usize,
    children: usize,
    candidate_bytes: usize,
    live_bytes: usize,
}

impl PhasedSpec {
    const fn beam_peak(self, budget: u64) -> usize {
        let trail = (budget.div_ceil(CHUNK_NODES) * CHUNK_NODES) as usize * TRAIL_LINK_BYTES;
        let visited = table_slots(budget) as usize * BEAM_KEY_BYTES;
        let level =
            self.width * (self.children + 1) * self.candidate_bytes + self.width * self.live_bytes;
        trail + visited + level + OVERHEAD_BYTES
    }
}

const fn table_slots(budget: u64) -> u64 {
    let slots = ((budget + 1) * VISITED_LOAD_DEN).div_ceil(VISITED_LOAD_NUM);
    if slots < VISITED_MIN_SLOTS {
        VISITED_MIN_SLOTS
    } else {
        slots
    }
}

impl MemorySpec {
    const fn calculated_peak(self, budget: u64) -> usize {
        let Some(phased) = self.phased else {
            return self.single_phase_peak(budget);
        };
        let best_first_budget = if budget < phased.best_first_cap {
            budget
        } else {
            phased.best_first_cap
        };
        let best_first = self.single_phase_peak(best_first_budget);
        let beam = phased.beam_peak(budget);
        if best_first > beam { best_first } else { beam }
    }

    const fn single_phase_peak(self, budget: u64) -> usize {
        let arena = if self.node_bytes == 0 {
            0
        } else {
            let chunks = budget.div_ceil(CHUNK_NODES);
            (chunks * CHUNK_NODES) as usize * self.node_bytes
        };
        let visited = match self.visited {
            VisitedKind::Table => table_slots(budget) as usize * self.key_bytes,
            VisitedKind::HashSet => {
                let reserve = if budget < HASH_RESERVE_CAP {
                    budget
                } else {
                    HASH_RESERVE_CAP
                };
                let needed = (reserve * HASH_LOAD_DEN) / HASH_LOAD_NUM + 1;
                let buckets = needed.next_power_of_two() as usize;
                buckets * (self.key_bytes + 1) + HASH_GROUP_BYTES
            }
        };
        let heap = if self.has_heap {
            budget as usize * HEAP_ENTRY_BYTES
        } else {
            0
        };
        arena + visited + heap + OVERHEAD_BYTES
    }
}

/// The 2- and 4-suit Spider search (`solver_models/spider/multi.rs`): best-first phases capped at
/// 120,000 positions, the widest beam 1,000 wide with 10 children, 96-byte codes. No deal of seeds
/// 0-199 fills a beam to the budget (the beam limit is unit-tested in `search/store_tests.rs`), so
/// the measured seeds are the real peaks: 4-suit seed 44 is `Unknown` and runs the last phase to
/// its cap (17.36 MiB, more than seed 173's 943,661 beam positions at 13.48 MiB); no 2-suit deal is
/// `Unknown`, so seed 78 is the one with the most positions.
const SPIDER_PHASES: PhasedSpec = PhasedSpec {
    best_first_cap: 120_000,
    width: 1000,
    children: 10,
    candidate_bytes: 112,
    live_bytes: 104,
};

const fn spec_for(variant: Variant) -> Option<MemorySpec> {
    match variant {
        Variant::Klondike(DrawCount::One) => Some(MemorySpec {
            node_bytes: 24,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 47,
            phased: None,
        }),
        Variant::Klondike(DrawCount::Three) => Some(MemorySpec {
            node_bytes: 24,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 159,
            phased: None,
        }),
        Variant::FreeCell(FreeCellRules::Classic) => Some(MemorySpec {
            node_bytes: 32,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 10,
            phased: None,
        }),
        Variant::FreeCell(FreeCellRules::BakersGame) => Some(MemorySpec {
            node_bytes: 32,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 78,
            phased: None,
        }),
        Variant::FreeCell(FreeCellRules::EightOff) => Some(MemorySpec {
            node_bytes: 32,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 115,
            phased: None,
        }),
        Variant::FreeCell(FreeCellRules::SeahavenTowers) => Some(MemorySpec {
            node_bytes: 32,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 86,
            phased: None,
        }),
        Variant::Spider(SuitCount::One) => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: false,
            seed: 160,
            phased: None,
        }),
        Variant::Spider(SuitCount::Two) => Some(MemorySpec {
            node_bytes: 104,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 78,
            phased: Some(SPIDER_PHASES),
        }),
        Variant::Spider(SuitCount::Four) => Some(MemorySpec {
            node_bytes: 104,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 44,
            phased: Some(SPIDER_PHASES),
        }),
        Variant::Pyramid(PyramidRules::Relaxed) => Some(MemorySpec {
            node_bytes: 16,
            key_bytes: 8,
            visited: VisitedKind::Table,
            has_heap: true,
            seed: 7,
            phased: None,
        }),
        Variant::Pyramid(PyramidRules::Classic) => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 8,
            visited: VisitedKind::Table,
            has_heap: false,
            seed: 7,
            phased: None,
        }),
        Variant::Yukon(YukonRules::Classic) => Some(MemorySpec {
            node_bytes: 32,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 5,
            phased: None,
        }),
        Variant::Yukon(YukonRules::Russian) => Some(MemorySpec {
            node_bytes: 24,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 31,
            phased: None,
        }),
        Variant::Yukon(YukonRules::Alaska) => Some(MemorySpec {
            node_bytes: 32,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 4,
            phased: None,
        }),
        Variant::Yukon(YukonRules::Moosehide) => Some(MemorySpec {
            node_bytes: 32,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 86,
            phased: None,
        }),
        Variant::Yukon(YukonRules::Australian) => Some(MemorySpec {
            node_bytes: 24,
            key_bytes: 16,
            visited: VisitedKind::Table,
            has_heap: true,
            seed: 4,
            phased: None,
        }),
        Variant::Scorpion(ScorpionRules::Classic) => Some(MemorySpec {
            node_bytes: 24,
            key_bytes: 16,
            visited: VisitedKind::Table,
            has_heap: true,
            seed: 19,
            phased: None,
        }),
        Variant::Scorpion(ScorpionRules::Wasp) => Some(MemorySpec {
            node_bytes: 24,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 88,
            phased: None,
        }),
        Variant::Scorpion(ScorpionRules::ThreeBlindMice) => Some(MemorySpec {
            node_bytes: 24,
            key_bytes: 16,
            visited: VisitedKind::Table,
            has_heap: true,
            seed: 13,
            phased: None,
        }),
        Variant::Canfield => Some(MemorySpec {
            node_bytes: 24,
            key_bytes: 16,
            visited: VisitedKind::Table,
            has_heap: true,
            seed: 6,
            phased: None,
        }),
        Variant::MonteCarlo(rules) => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 16,
            visited: VisitedKind::Table,
            has_heap: false,
            seed: match rules {
                MonteCarloRules::Classic => 9379,
                MonteCarloRules::Thirteens => 20_321,
            },
            phased: None,
        }),
        Variant::Nestor => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 4,
            visited: VisitedKind::Table,
            has_heap: false,
            seed: 144,
            phased: None,
        }),
        Variant::BelleLucie => None,
        Variant::Golf => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 4,
            visited: VisitedKind::Table,
            has_heap: false,
            seed: 7,
            phased: None,
        }),
        Variant::TriPeaks => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 8,
            visited: VisitedKind::Table,
            has_heap: false,
            seed: 0,
            phased: None,
        }),
    }
}

fn mib(bytes: usize) -> f64 {
    bytes as f64 / MIB as f64
}

fn verdict_label(verdict: &Verdict) -> &'static str {
    match verdict {
        Verdict::Winnable { .. } => "Winnable",
        Verdict::Unwinnable => "Unwinnable",
        Verdict::Unknown => "Unknown",
    }
}

struct LanePeaks {
    heavy_calc: usize,
    heavy_meas: usize,
    light_calc: usize,
    light_meas: usize,
}

impl LanePeaks {
    fn new() -> Self {
        Self {
            heavy_calc: 0,
            heavy_meas: 0,
            light_calc: 0,
            light_meas: 0,
        }
    }

    fn record(&mut self, calculated: usize, measured: usize) {
        if calculated > HEAVY_THRESHOLD_BYTES {
            self.heavy_calc = self.heavy_calc.max(calculated);
            self.heavy_meas = self.heavy_meas.max(measured);
        } else {
            self.light_calc = self.light_calc.max(calculated);
            self.light_meas = self.light_meas.max(measured);
        }
    }
}

const KLONDIKE_LIMITED_PASSES_CASES: [(Variant, GameOptions, MemorySpec, &str); 2] = [
    (
        Variant::Klondike(DrawCount::One),
        GameOptions {
            klondike_passes: StockPasses::Three,
            klondike_any_empty: true,
            ..GameOptions::DEFAULT
        },
        MemorySpec {
            node_bytes: 32,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 27,
            phased: None,
        },
        "Klondike(One, passes=Three, any_empty)",
    ),
    (
        Variant::Klondike(DrawCount::Three),
        GameOptions {
            klondike_passes: StockPasses::Three,
            klondike_any_empty: true,
            ..GameOptions::DEFAULT
        },
        MemorySpec {
            node_bytes: 32,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 16,
            phased: None,
        },
        "Klondike(Three, passes=Three, any_empty)",
    ),
];

fn check_case(
    label: &str,
    variant: Variant,
    options: GameOptions,
    spec: MemorySpec,
    peaks: &mut LanePeaks,
    failures: &mut Vec<String>,
) {
    let Some(budget) = default_budget_with(variant, options) else {
        failures.push(format!("{label}: has spec but no default budget"));
        return;
    };
    let calculated = spec.calculated_peak(budget);
    let (measured, report) =
        measure_peak(|| solve_report_with(variant, spec.seed, options, SolveBudget::nodes(budget)));
    peaks.record(calculated, measured);
    println!(
        "{label} (seed {}, budget {budget}, {} nodes, {}): calc {:.2} MiB, meas {:.2} MiB",
        spec.seed,
        report.nodes,
        verdict_label(&report.verdict),
        mib(calculated),
        mib(measured),
    );
    if calculated > LANE_PAIR_LIMIT_BYTES {
        failures.push(format!(
            "{label}: calculated {:.2} MiB exceeds 32 MiB",
            mib(calculated)
        ));
    }
    if measured > calculated {
        failures.push(format!(
            "{label}: measured {:.2} MiB ({measured} B) exceeds calculated {:.2} MiB ({calculated} B)",
            mib(measured),
            mib(calculated),
        ));
    }
    let recipe_heavy = is_heavy_search(variant, options);
    let exceeds_heavy = calculated > HEAVY_THRESHOLD_BYTES || measured > HEAVY_THRESHOLD_BYTES;
    if exceeds_heavy && !recipe_heavy {
        failures.push(format!(
            "{label}: calc {:.2} MiB / meas {:.2} MiB exceeds {:.2} MiB, but recipe is not heavy",
            mib(calculated),
            mib(measured),
            mib(HEAVY_THRESHOLD_BYTES),
        ));
    } else if recipe_heavy && !exceeds_heavy {
        println!(
            "NOTE: {label}: recipe is heavy, but calc {:.2} MiB and meas {:.2} MiB stay within {:.2} MiB",
            mib(calculated),
            mib(measured),
            mib(HEAVY_THRESHOLD_BYTES),
        );
    }
}

fn check_variant(variant: Variant, peaks: &mut LanePeaks, failures: &mut Vec<String>) {
    let Some(spec) = spec_for(variant) else {
        if has_model(variant) {
            failures.push(format!("{variant:?}: missing memory spec"));
        }
        return;
    };
    let label = format!("{variant:?}");
    check_case(&label, variant, GameOptions::DEFAULT, spec, peaks, failures);
}

/// Spider with one suit searches twice when its quick search finds no win. Only the second search
/// answers "unwinnable", so that verdict shows that both ran; together they must stay within the
/// limit of one.
fn check_second_search(peaks: &mut LanePeaks, failures: &mut Vec<String>) {
    let variant = Variant::Spider(SuitCount::One);
    let options = GameOptions::DEFAULT;
    let Some(spec) = spec_for(variant) else {
        failures.push(format!("{variant:?}: missing memory spec"));
        return;
    };
    let budget = SolveBudget::default_for(variant);
    let calculated = spec.calculated_peak(budget.nodes);
    let piles = lost_spider_table();
    let (measured, verdict) =
        measure_peak(|| solve_from_piles(variant, options, &piles, None, budget));
    peaks.record(calculated, measured);
    println!(
        "{variant:?} (two searches, {}): calc {:.2} MiB, meas {:.2} MiB",
        verdict_label(&verdict),
        mib(calculated),
        mib(measured),
    );
    if verdict != Verdict::Unwinnable {
        failures.push(format!("{variant:?}: the second search did not run"));
    }
    if measured > calculated {
        failures.push(format!(
            "{variant:?}: two searches measured {:.2} MiB, above the {:.2} MiB of one",
            mib(measured),
            mib(calculated),
        ));
    }
}

fn main() -> ExitCode {
    let mut peaks = LanePeaks::new();
    let mut failures = Vec::new();
    for variant in Variant::ALL {
        check_variant(variant, &mut peaks, &mut failures);
    }
    for (variant, options, spec, label) in KLONDIKE_LIMITED_PASSES_CASES {
        check_case(label, variant, options, spec, &mut peaks, &mut failures);
    }
    check_second_search(&mut peaks, &mut failures);
    let pair_calc = peaks.heavy_calc + peaks.light_calc;
    let pair_meas = peaks.heavy_meas + peaks.light_meas;
    println!(
        "worst lane pair (1 heavy + 1 light): calc {:.2} MiB, meas {:.2} MiB (limit 32.00 MiB)",
        mib(pair_calc),
        mib(pair_meas),
    );
    if pair_calc > LANE_PAIR_LIMIT_BYTES {
        failures.push(format!(
            "worst lane pair calculated {:.2} MiB exceeds 32 MiB",
            mib(pair_calc)
        ));
    }
    if pair_meas > LANE_PAIR_LIMIT_BYTES {
        failures.push(format!(
            "worst lane pair measured {:.2} MiB exceeds 32 MiB",
            mib(pair_meas)
        ));
    }
    if failures.is_empty() {
        return ExitCode::SUCCESS;
    }
    for failure in failures {
        eprintln!("FAIL: {failure}");
    }
    ExitCode::FAILURE
}
