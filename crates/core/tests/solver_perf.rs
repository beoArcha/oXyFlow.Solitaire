//! The solver benchmark covering every family with a solver:
//! `cargo test -p oxysol-core --release --test solver_perf -- --ignored --nocapture --test-threads=1`
//! (or pass one family name such as `klondike`, `spider`, `freecell`, `pyramid`, `yukon`, `golf`,
//! `tripeaks`). Solves 50 seeds per variant at its default budget and prints verdict shares and
//! timings. `OXYSOL_SOLVER_NODES` overrides the node budget and `OXYSOL_SOLVER_ONLY` filters by
//! substring of the variant debug name.

mod perf_support;

use oxysol_core::solver::{Report, SolveBudget, Verdict, default_budget, has_model, solve_report};
use oxysol_core::{DrawCount, FreeCellRules, PyramidRules, SuitCount, Variant, YukonRules, deal};
use perf_support::{Only, Timing, percent};
use std::collections::HashSet;
use std::time::{Duration, Instant};

const SEEDS: u32 = 50;
const NODES_VARIABLE: &str = "OXYSOL_SOLVER_NODES";
const ONLY_VARIABLE: &str = "OXYSOL_SOLVER_ONLY";

const KLONDIKE: &[Variant] = &[
    Variant::Klondike(DrawCount::One),
    Variant::Klondike(DrawCount::Three),
];
const SPIDER: &[Variant] = &[
    Variant::Spider(SuitCount::One),
    Variant::Spider(SuitCount::Two),
    Variant::Spider(SuitCount::Four),
];
const FREECELL: &[Variant] = &[
    Variant::FreeCell(FreeCellRules::Classic),
    Variant::FreeCell(FreeCellRules::BakersGame),
    Variant::FreeCell(FreeCellRules::EightOff),
    Variant::FreeCell(FreeCellRules::SeahavenTowers),
];
const PYRAMID: &[Variant] = &[
    Variant::Pyramid(PyramidRules::Relaxed),
    Variant::Pyramid(PyramidRules::Classic),
];
const YUKON: &[Variant] = &[
    Variant::Yukon(YukonRules::Classic),
    Variant::Yukon(YukonRules::Russian),
    Variant::Yukon(YukonRules::Alaska),
    Variant::Yukon(YukonRules::Moosehide),
    Variant::Yukon(YukonRules::Australian),
];
const GOLF: &[Variant] = &[Variant::Golf];
const TRIPEAKS: &[Variant] = &[Variant::TriPeaks];

const FAMILIES: &[&[Variant]] = &[KLONDIKE, SPIDER, FREECELL, PYRAMID, YUKON, GOLF, TRIPEAKS];

#[derive(Default)]
struct Tally {
    winnable: u32,
    unwinnable: u32,
    unknown: u32,
    nodes: u64,
    timing: Timing,
}

impl Tally {
    fn add(&mut self, report: &Report, took: Duration) {
        match report.verdict {
            Verdict::Winnable { .. } => self.winnable += 1,
            Verdict::Unwinnable => self.unwinnable += 1,
            Verdict::Unknown => self.unknown += 1,
        }
        self.nodes += report.nodes;
        self.timing.record(took);
    }

    fn line(&self, variant: Variant, budget: u64) -> String {
        format!(
            "{variant:?} budget {budget}: winnable {:.0}% unwinnable {:.0}% unknown {:.0}% | avg {:.1} ms, slowest {:.1} ms, avg {} nodes",
            percent(self.winnable, SEEDS),
            percent(self.unwinnable, SEEDS),
            percent(self.unknown, SEEDS),
            self.timing.total_ms() / f64::from(SEEDS),
            self.timing.slowest_ms(),
            self.nodes / u64::from(SEEDS),
        )
    }
}

fn budget_for(variant: Variant) -> u64 {
    std::env::var(NODES_VARIABLE)
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(SolveBudget::default_for(variant).nodes)
}

fn bench_variants(variants: &[Variant]) {
    let only = Only::from_env(ONLY_VARIABLE);
    for &variant in variants {
        if !has_model(variant) || !only.accepts(variant) {
            continue;
        }
        let budget = budget_for(variant);
        let mut tally = Tally::default();
        for seed in 0..u64::from(SEEDS) {
            let started = Instant::now();
            let report = solve_report(variant, seed, SolveBudget::nodes(budget));
            tally.add(&report, started.elapsed());
            if let Verdict::Winnable { moves } = &report.verdict {
                let mut game = deal(variant, seed);
                assert!(moves.iter().all(|&mv| game.apply(mv).is_ok()) && game.is_won());
            }
        }
        println!("{}", tally.line(variant, budget));
    }
}

#[test]
fn benchmark_families_cover_every_variant_with_a_solver() {
    let mut covered = HashSet::new();
    for family in FAMILIES {
        for &variant in *family {
            assert!(has_model(variant), "{variant:?} has no solver model");
            assert!(
                default_budget(variant).is_some(),
                "{variant:?} has no default budget"
            );
            assert!(
                covered.insert(variant),
                "{variant:?} is listed in more than one benchmark family"
            );
        }
    }
    let expected: HashSet<Variant> = Variant::ALL
        .into_iter()
        .filter(|&variant| has_model(variant))
        .collect();
    assert_eq!(covered, expected);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn klondike() {
    bench_variants(KLONDIKE);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn spider() {
    bench_variants(SPIDER);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn freecell() {
    bench_variants(FREECELL);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn pyramid() {
    bench_variants(PYRAMID);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn yukon() {
    bench_variants(YUKON);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn golf() {
    bench_variants(GOLF);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn tripeaks() {
    bench_variants(TRIPEAKS);
}
