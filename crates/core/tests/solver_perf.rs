//! The solver benchmark covering every family with a solver:
//! `cargo test -p oxysol-core --release --test solver_perf -- --ignored --nocapture --test-threads=1`
//! (or pass one family name such as `klondike`, `spider`, `freecell`, `pyramid`, `yukon`, `golf`,
//! `tripeaks`, `scorpion`, `canfield`). Solves 50 seeds per variant at its default budget and prints verdict shares and
//! timings. `OXYSOL_SOLVER_NODES` overrides the node budget and `OXYSOL_SOLVER_ONLY` filters by
//! substring of the variant debug name.

mod perf_support;

use oxysol_core::solver::{Report, SolveBudget, Verdict, default_budget, has_model, solve_report};
use oxysol_core::{Catalog, GameFamily, Variant, deal};
use perf_support::{Only, Timing, percent};
use std::time::{Duration, Instant};

const SEEDS: u32 = 50;
const NODES_VARIABLE: &str = "OXYSOL_SOLVER_NODES";
const ONLY_VARIABLE: &str = "OXYSOL_SOLVER_ONLY";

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

fn bench_family(family: GameFamily) {
    let variants: Vec<Variant> = Catalog::STANDARD.variants_of(family).collect();
    bench_variants(&variants);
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
fn every_variant_with_a_solver_has_a_default_budget() {
    for variant in Catalog::STANDARD.variants() {
        if has_model(variant) {
            assert!(
                default_budget(variant).is_some(),
                "{variant:?} has no default budget"
            );
        }
    }
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn klondike() {
    bench_family(GameFamily::Klondike);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn spider() {
    bench_family(GameFamily::Spider);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn freecell() {
    bench_family(GameFamily::FreeCell);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn pyramid() {
    bench_family(GameFamily::Pyramid);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn yukon() {
    bench_family(GameFamily::Yukon);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn golf() {
    bench_family(GameFamily::Golf);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn tripeaks() {
    bench_family(GameFamily::TriPeaks);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn scorpion() {
    bench_family(GameFamily::Scorpion);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn canfield() {
    bench_family(GameFamily::Canfield);
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn monte_carlo() {
    bench_family(GameFamily::MonteCarlo);
}
