//! Checks the static solver memory formula (T-70) against measured peak heap bytes for every
//! variant with a model, and verifies that the worst pair of lanes stays within 32 MiB.
//!
//! Runs with `harness = false` so tests execute sequentially and no other thread pollutes the
//! global byte counter.

use oxysol_core::solver::{SolveBudget, Verdict, default_budget, has_model, solve_report};
use oxysol_core::{
    DrawCount, FreeCellRules, PyramidRules, ScorpionRules, SuitCount, Variant, YukonRules,
};
use std::alloc::{GlobalAlloc, Layout, System};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};

const MIB: usize = 1024 * 1024;
const LANE_PAIR_LIMIT_BYTES: usize = 32 * MIB;
const HEAVY_THRESHOLD_BYTES: usize = 10 * MIB;
const CHUNK_NODES: u64 = 4096;
const HEAP_ENTRY_BYTES: usize = 8;
const VISITED_LOAD_NUM: u64 = 7;
const VISITED_LOAD_DEN: u64 = 10;
const VISITED_MIN_SLOTS: u64 = 4;
const HASH_RESERVE_CAP: u64 = 1 << 18;
const HASH_LOAD_NUM: u64 = 7;
const HASH_LOAD_DEN: u64 = 8;
const HASH_GROUP_BYTES: usize = 16;
/// Bounded allowance for step buffers, DFS recursion stack, root layout and chunk metadata.
const OVERHEAD_BYTES: usize = 512 * 1024;

struct PeakAllocator;

#[global_allocator]
static ALLOCATOR: PeakAllocator = PeakAllocator;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn record_alloc(size: usize) {
    let live = LIVE.fetch_add(size, Ordering::Relaxed).saturating_add(size);
    PEAK.fetch_max(live, Ordering::Relaxed);
}

fn record_dealloc(size: usize) {
    LIVE.fetch_sub(size, Ordering::Relaxed);
}

#[allow(
    unsafe_code,
    reason = "GlobalAlloc is an unsafe trait required to measure peak solver heap bytes"
)]
// SAFETY: every method delegates directly to `std::alloc::System` with identical arguments.
unsafe impl GlobalAlloc for PeakAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: delegated to `std::alloc::System::alloc` with the caller's `layout`.
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            record_alloc(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        record_dealloc(layout.size());
        // SAFETY: delegated to `std::alloc::System::dealloc` with the caller's `ptr` and `layout`.
        unsafe { System.dealloc(ptr, layout) };
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: delegated to `std::alloc::System::alloc_zeroed` with the caller's `layout`.
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            record_alloc(layout.size());
        }
        ptr
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: delegated to `std::alloc::System::realloc` with the caller's arguments.
        let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            record_alloc(new_size);
            record_dealloc(layout.size());
        }
        new_ptr
    }
}

fn measure_peak<R>(work: impl FnOnce() -> R) -> (usize, R) {
    let baseline = LIVE.load(Ordering::SeqCst);
    PEAK.store(baseline, Ordering::SeqCst);
    let result = work();
    let peak = PEAK.load(Ordering::SeqCst).saturating_sub(baseline);
    (peak, result)
}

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
}

impl MemorySpec {
    const fn calculated_peak(self, budget: u64) -> usize {
        let arena = if self.node_bytes == 0 {
            0
        } else {
            let chunks = budget.div_ceil(CHUNK_NODES);
            (chunks * CHUNK_NODES) as usize * self.node_bytes
        };
        let visited = match self.visited {
            VisitedKind::Table => {
                let entries = budget + 1;
                let slots = (entries * VISITED_LOAD_DEN).div_ceil(VISITED_LOAD_NUM);
                let slots = if slots < VISITED_MIN_SLOTS {
                    VISITED_MIN_SLOTS
                } else {
                    slots
                };
                slots as usize * self.key_bytes
            }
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

const fn spec_for(variant: Variant) -> Option<MemorySpec> {
    match variant {
        Variant::Klondike(DrawCount::One) => Some(MemorySpec {
            node_bytes: 32,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 47,
        }),
        Variant::Klondike(DrawCount::Three) => Some(MemorySpec {
            node_bytes: 32,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 159,
        }),
        Variant::FreeCell(FreeCellRules::Classic) => Some(MemorySpec {
            node_bytes: 40,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 10,
        }),
        Variant::FreeCell(FreeCellRules::BakersGame) => Some(MemorySpec {
            node_bytes: 40,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 78,
        }),
        Variant::FreeCell(FreeCellRules::EightOff) => Some(MemorySpec {
            node_bytes: 40,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 115,
        }),
        Variant::FreeCell(FreeCellRules::SeahavenTowers) => Some(MemorySpec {
            node_bytes: 40,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 86,
        }),
        Variant::Spider(SuitCount::One) => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: false,
            seed: 160,
        }),
        Variant::Spider(SuitCount::Two) => Some(MemorySpec {
            node_bytes: 108,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 119,
        }),
        Variant::Spider(SuitCount::Four) => Some(MemorySpec {
            node_bytes: 108,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: true,
            seed: 44,
        }),
        Variant::Pyramid(PyramidRules::Relaxed) => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 16,
            visited: VisitedKind::Table,
            has_heap: false,
            seed: 113,
        }),
        Variant::Pyramid(PyramidRules::Classic) => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 16,
            visited: VisitedKind::Table,
            has_heap: false,
            seed: 113,
        }),
        Variant::Yukon(YukonRules::Classic) => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: false,
            seed: 1,
        }),
        Variant::Yukon(YukonRules::Russian) => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: false,
            seed: 18,
        }),
        Variant::Yukon(YukonRules::Alaska) => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: false,
            seed: 13,
        }),
        Variant::Yukon(YukonRules::Moosehide) => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: false,
            seed: 4,
        }),
        Variant::Yukon(YukonRules::Australian) => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 16,
            visited: VisitedKind::HashSet,
            has_heap: false,
            seed: 22,
        }),
        Variant::Scorpion(
            ScorpionRules::Classic | ScorpionRules::Wasp | ScorpionRules::ThreeBlindMice,
        ) => None,
        Variant::Golf => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 4,
            visited: VisitedKind::Table,
            has_heap: false,
            seed: 7,
        }),
        Variant::TriPeaks => Some(MemorySpec {
            node_bytes: 0,
            key_bytes: 8,
            visited: VisitedKind::Table,
            has_heap: false,
            seed: 0,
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

fn check_variant(variant: Variant, peaks: &mut LanePeaks, failures: &mut Vec<String>) {
    let Some(spec) = spec_for(variant) else {
        if has_model(variant) {
            failures.push(format!("{variant:?}: missing memory spec"));
        }
        return;
    };
    let Some(budget) = default_budget(variant) else {
        failures.push(format!("{variant:?}: has spec but no default budget"));
        return;
    };
    let calculated = spec.calculated_peak(budget);
    let (measured, report) =
        measure_peak(|| solve_report(variant, spec.seed, SolveBudget::nodes(budget)));
    peaks.record(calculated, measured);
    println!(
        "{variant:?} (seed {}, budget {budget}, {} nodes, {}): calc {:.2} MiB, meas {:.2} MiB",
        spec.seed,
        report.nodes,
        verdict_label(&report.verdict),
        mib(calculated),
        mib(measured),
    );
    if calculated > LANE_PAIR_LIMIT_BYTES {
        failures.push(format!(
            "{variant:?}: calculated {:.2} MiB exceeds 32 MiB",
            mib(calculated)
        ));
    }
    if measured > calculated {
        failures.push(format!(
            "{variant:?}: measured {:.2} MiB ({measured} B) exceeds calculated {:.2} MiB ({calculated} B)",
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
