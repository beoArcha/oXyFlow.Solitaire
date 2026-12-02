//! Temporary measuring harness for P6-14; never committed.
#![allow(unsafe_code, reason = "temporary measuring harness")]

use crate::game::{DrawCount, Variant};
use crate::solver::{SolveBudget, Verdict, replays_to_win, solve_report};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::Instant;

struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: forwards to the system allocator and only counts.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = LIVE.fetch_add(layout.size(), SeqCst) + layout.size();
        PEAK.fetch_max(now, SeqCst);
        // SAFETY: same contract as the caller's.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), SeqCst);
        // SAFETY: same contract as the caller's.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
#[ignore = "measurement: release build"]
fn measure_klondike() {
    let seeds: u64 = std::env::var("SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(200);
    for draw in [DrawCount::One, DrawCount::Three] {
        let variant = Variant::Klondike(draw);
        let budget = SolveBudget::default_for(variant);
        let name = if draw == DrawCount::One { "draw1" } else { "draw3" };
        let mut rows = Vec::new();
        for seed in 0..seeds {
            let base = LIVE.load(SeqCst);
            PEAK.store(base, SeqCst);
            let started = Instant::now();
            let report = solve_report(variant, seed, budget);
            let ms = started.elapsed().as_secs_f64() * 1000.0;
            let peak = PEAK.load(SeqCst) - base;
            let (tag, moves) = match &report.verdict {
                Verdict::Winnable { moves } => {
                    assert!(replays_to_win(variant, seed, moves), "{name} {seed}");
                    ('W', moves.len())
                }
                Verdict::Unwinnable => ('U', 0),
                Verdict::Unknown => ('?', 0),
            };
            println!("ROW {name} {seed} {tag} {} {ms:.1} {peak} {moves}", report.nodes);
            rows.push((tag, report.nodes, ms, peak, moves));
        }
        for count in [50, seeds as usize] {
            let part = &rows[..count.min(rows.len())];
            let n = part.len() as f64;
            let of = |t| part.iter().filter(|r| r.0 == t).count();
            let nodes: u64 = part.iter().map(|r| r.1).sum();
            let ms: f64 = part.iter().map(|r| r.2).sum();
            let slow = part.iter().map(|r| r.2).fold(0.0, f64::max);
            let mem = part.iter().map(|r| r.3).max().unwrap_or(0);
            let wins: Vec<usize> = part.iter().filter(|r| r.0 == 'W').map(|r| r.4).collect();
            println!(
                "SUM {name} 0-{} W {} U {} ? {} nodes {nodes} avgnodes {:.0} avg {:.1}ms slow {:.0}ms peak {:.1}MiB avgmoves {:.0}",
                part.len() - 1,
                of('W'),
                of('U'),
                of('?'),
                nodes as f64 / n,
                ms / n,
                slow,
                mem as f64 / 1048576.0,
                wins.iter().sum::<usize>() as f64 / wins.len().max(1) as f64,
            );
        }
    }
}
