//! Release benchmark for the cooperative solver stop (P8-31):
//! `cargo test --release --test solver_stop_perf -- --ignored --nocapture --test-threads=1`
//!
//! Measures how quickly an in-flight search stops and lets the next question answer, both after
//! `Solver::cancel` and when a heavy `Lane::Position` question preempts a heavy `Lane::Deals`
//! search.

use std::thread;
use std::time::{Duration, Instant};

use oxysol::solver::ThreadSolver;
use oxysol_core::{
    DrawCount, GameOptions, Move, PyramidRules, SolveBudget, StockPasses, SuitCount, Variant,
    Verdict, YukonRules, solve_with,
};
use oxysol_tui::{Answer, Lane, Proof, Query, Solver};

const MAX_STOP_LATENCY: Duration = Duration::from_millis(100);
const WARMUP_SLEEP: Duration = Duration::from_millis(20);
const WAIT_TIMEOUT: Duration = Duration::from_secs(10);

fn wait_for_answer(solver: &mut ThreadSolver, target_id: u64) -> Option<(Answer, Duration)> {
    let started = Instant::now();
    while started.elapsed() < WAIT_TIMEOUT {
        for answer in solver.poll() {
            if answer.id == target_id {
                return Some((answer, started.elapsed()));
            }
        }
        thread::sleep(Duration::from_millis(1));
    }
    None
}

fn heavy_klondike_near_win(id: u64) -> Query {
    let variant = Variant::Klondike(DrawCount::One);
    let options = GameOptions {
        klondike_passes: StockPasses::Three,
        ..GameOptions::DEFAULT
    };
    let verdict = solve_with(
        variant,
        14,
        options,
        SolveBudget::default_for_with(variant, options),
    );
    let Verdict::Winnable { moves } = verdict else {
        return Query::deal_with(id, variant, 14, options);
    };
    let played: Vec<Move> = moves.iter().copied().take(moves.len() - 1).collect();
    Query {
        id,
        variant,
        seed: 14,
        options,
        played,
    }
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture --test-threads=1"]
fn cancelling_an_in_flight_heavy_search_answers_the_next_question_within_100ms() {
    let cases = [
        (
            "Spider(Four)",
            Query::deal(1, Variant::Spider(SuitCount::Four), 44),
        ),
        (
            "Pyramid(Relaxed)",
            Query::deal(1, Variant::Pyramid(PyramidRules::Relaxed), 7),
        ),
        (
            "Yukon(Australian)",
            Query::deal(1, Variant::Yukon(YukonRules::Australian), 4),
        ),
        (
            "Klondike(Three, passes=Three)",
            Query::deal_with(
                1,
                Variant::Klondike(DrawCount::Three),
                16,
                GameOptions {
                    klondike_passes: StockPasses::Three,
                    ..GameOptions::DEFAULT
                },
            ),
        ),
    ];

    let fast_query = Query::deal(2, Variant::Klondike(DrawCount::One), 0);

    for (label, slow_query) in cases {
        let spawned = ThreadSolver::spawn();
        assert!(spawned.is_ok(), "failed to spawn ThreadSolver");
        let Ok(mut solver) = spawned else {
            return;
        };
        solver.submit(slow_query);
        thread::sleep(WARMUP_SLEEP);

        let started = Instant::now();
        solver.cancel(Lane::Deals);
        solver.submit(fast_query.clone());
        let result = wait_for_answer(&mut solver, 2);
        let elapsed = started.elapsed();
        assert!(
            result.is_some(),
            "{label}: timed out waiting for next answer"
        );
        let Some((answer, _)) = result else {
            return;
        };
        assert_eq!(answer.proof, Proof::Winnable);
        assert!(!answer.stopped);
        println!(
            "cancel stop ({label}): next question answered in {:.2} ms",
            elapsed.as_secs_f64() * 1000.0
        );
        assert!(
            elapsed <= MAX_STOP_LATENCY,
            "{label}: stop + next answer took {elapsed:?} (limit {MAX_STOP_LATENCY:?})"
        );
    }
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture --test-threads=1"]
fn heavy_position_preempts_heavy_deals_within_100ms() {
    let position_query = heavy_klondike_near_win(2);
    let spawned = ThreadSolver::spawn();
    assert!(spawned.is_ok(), "failed to spawn ThreadSolver");
    let Ok(mut solver) = spawned else {
        return;
    };
    solver.submit(Query::deal(1, Variant::Spider(SuitCount::Four), 44));
    thread::sleep(WARMUP_SLEEP);

    let started = Instant::now();
    solver.submit(position_query);
    let result = wait_for_answer(&mut solver, 2);
    let elapsed = started.elapsed();
    assert!(
        result.is_some(),
        "timed out waiting for preempting position answer"
    );
    let Some((answer, _)) = result else {
        return;
    };
    assert_eq!(answer.proof, Proof::Winnable);
    assert!(!answer.stopped);
    println!(
        "heavy position preemption: answered in {:.2} ms",
        elapsed.as_secs_f64() * 1000.0
    );
    assert!(
        elapsed <= MAX_STOP_LATENCY,
        "preemption took {elapsed:?} (limit {MAX_STOP_LATENCY:?})"
    );
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture --test-threads=1"]
fn solve_stoppable_with_stops_within_100ms_across_heavy_variants() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    let cases = [
        (
            "Spider(Four)",
            Variant::Spider(SuitCount::Four),
            44,
            GameOptions::DEFAULT,
        ),
        (
            "Pyramid(Relaxed)",
            Variant::Pyramid(PyramidRules::Relaxed),
            7,
            GameOptions::DEFAULT,
        ),
        (
            "Yukon(Australian)",
            Variant::Yukon(YukonRules::Australian),
            4,
            GameOptions::DEFAULT,
        ),
        (
            "Klondike(Three, passes=Three)",
            Variant::Klondike(DrawCount::Three),
            16,
            GameOptions {
                klondike_passes: StockPasses::Three,
                ..GameOptions::DEFAULT
            },
        ),
    ];

    for (label, variant, seed, options) in cases {
        let stop = Arc::new(AtomicBool::new(false));
        let trigger = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            thread::sleep(WARMUP_SLEEP);
            trigger.store(true, Ordering::Release);
            Instant::now()
        });
        let budget = SolveBudget::default_for_with(variant, options);
        let report =
            oxysol_core::solve_stoppable_with(variant, seed, options, &[], budget, &|| {
                stop.load(Ordering::Acquire)
            });
        let joined = handle.join();
        assert!(joined.is_ok(), "{label}: timer thread panicked");
        let Ok(fired_at) = joined else {
            return;
        };
        let lag = fired_at.elapsed();
        assert!(report.stopped, "{label}: search finished before stop fired");
        println!(
            "direct stop ({label}): stopped in {:.2} ms ({} nodes)",
            lag.as_secs_f64() * 1000.0,
            report.nodes
        );
        assert!(
            lag <= MAX_STOP_LATENCY,
            "{label}: direct stop lag {lag:?} exceeded {MAX_STOP_LATENCY:?}"
        );
    }
}
