//! Release timing benchmark for player-knowledge hints:
//! `cargo test -p oxysol-core --release --test sampled_hint_perf -- --ignored --nocapture`
//! Measures `Session::hint()` under `HintKnowledge::DEFAULT` on seeds 0..50 after 10 and 30
//! `rule_hint()` moves for every variant with a solver model, reporting p50, p90 and worst ms.

use oxysol_core::solver::has_model;
use oxysol_core::{HintKnowledge, Session, Variant};
use std::time::{Duration, Instant};

const SEEDS: u64 = 50;
const CHECKPOINTS: [usize; 2] = [10, 30];

fn advance_rule_hints(session: &mut Session, target: usize) -> bool {
    while session.moves_made() < target {
        if session.game().is_won() {
            return false;
        }
        let Some(mv) = session.rule_hint() else {
            return false;
        };
        if session.apply(mv).is_err() {
            return false;
        }
    }
    !session.game().is_won()
}

fn percentile(sorted_ms: &[f64], num: usize, den: usize) -> f64 {
    if sorted_ms.is_empty() {
        return 0.0;
    }
    let idx = (sorted_ms.len() - 1) * num / den;
    sorted_ms[idx]
}

fn measure_variant(variant: Variant) -> Vec<Duration> {
    let mut times = Vec::new();
    for seed in 0..SEEDS {
        let mut session = Session::new(variant, seed);
        assert_eq!(session.set_hint_knowledge(HintKnowledge::DEFAULT), Ok(()));
        for &cp in &CHECKPOINTS {
            if !advance_rule_hints(&mut session, cp) {
                break;
            }
            let t0 = Instant::now();
            let _ = session.hint();
            times.push(t0.elapsed());
        }
    }
    times
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn measure_player_hints_after_10_and_30_moves() {
    let mut all_ms = Vec::new();
    for variant in Variant::ALL {
        if !has_model(variant) {
            continue;
        }
        let mut ms: Vec<f64> = measure_variant(variant)
            .into_iter()
            .map(|d| d.as_secs_f64() * 1000.0)
            .collect();
        ms.sort_by(f64::total_cmp);
        all_ms.extend_from_slice(&ms);
        let p50 = percentile(&ms, 50, 100);
        let p90 = percentile(&ms, 90, 100);
        let worst = ms.last().copied().unwrap_or(0.0);
        println!(
            "{variant:?}: samples={}, p50={p50:.2} ms, p90={p90:.2} ms, worst={worst:.2} ms",
            ms.len()
        );
    }
    all_ms.sort_by(f64::total_cmp);
    println!(
        "OVERALL: samples={}, p50={:.2} ms, p90={:.2} ms, worst={:.2} ms",
        all_ms.len(),
        percentile(&all_ms, 50, 100),
        percentile(&all_ms, 90, 100),
        all_ms.last().copied().unwrap_or(0.0)
    );
}
