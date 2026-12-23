use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use oxysol_core::{
    DrawCount, FreeCellRules, GameOptions, Move, PyramidRules, SolveBudget, StockPasses, SuitCount,
    Variant, Verdict, YukonRules, solve, solve_with,
};
use oxysol_tui::Proof;

use super::*;
use crate::priority::fake_tests::{Answer as FakeAnswer, FakeNative};
use crate::priority::{Flavour, PriorityError};

const WAIT: Duration = Duration::from_secs(120);
const BATCH: u64 = 30;

fn query(id: u64, variant: Variant, seed: u64) -> Query {
    Query::deal(id, variant, seed)
}

fn collect(solver: &mut ThreadSolver, count: usize) -> Vec<Answer> {
    let started = Instant::now();
    let mut answers = Vec::new();
    while answers.len() < count && started.elapsed() < WAIT {
        answers.extend(solver.poll());
        thread::sleep(Duration::from_millis(5));
    }
    answers
}

fn near_the_win(id: u64) -> Query {
    let variant = Variant::Klondike(DrawCount::One);
    let Verdict::Winnable { moves } = solve(variant, 0, SolveBudget::default_for(variant)) else {
        panic!("Klondike deal 0 is winnable");
    };
    let played: Vec<Move> = moves.iter().copied().take(moves.len() - 1).collect();
    Query {
        played,
        ..query(id, variant, 0)
    }
}

/// Holds the thread of the deals lane at its start until the sender of `release` is dropped, so
/// that no deal can be answered before then.
struct HeldDeals {
    release: Mutex<Receiver<()>>,
}

impl Native for HeldDeals {
    fn flavour(&self) -> Flavour {
        Flavour::Unix
    }

    fn set_process(&self, _value: i32) -> Result<(), PriorityError> {
        Ok(())
    }

    fn lower_current_thread(&self) -> Result<(), PriorityError> {
        if thread::current().name() == Some(DEALS_THREAD)
            && let Ok(release) = self.release.lock()
        {
            while release.recv().is_ok() {}
        }
        Ok(())
    }
}

fn with_deals_held() -> (Sender<()>, ThreadSolver) {
    let (gate, release) = channel();
    let native = Arc::new(HeldDeals {
        release: Mutex::new(release),
    });
    let Ok(solver) = ThreadSolver::spawn_with(native) else {
        panic!("the solver thread must start");
    };
    (gate, solver)
}

fn busy_with_deals(solver: &mut ThreadSolver) {
    for seed in 0..BATCH {
        solver.submit(query(seed, Variant::Pyramid(PyramidRules::Classic), seed));
    }
}

#[test]
fn deals_are_answered_in_order_and_some_freecell_deal_is_proven_winnable() {
    let Ok(mut solver) = ThreadSolver::spawn() else {
        panic!("the solver thread must start");
    };
    for seed in 0..4 {
        solver.submit(query(
            seed + 1,
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            seed,
        ));
    }
    let answers = collect(&mut solver, 4);
    let ids: Vec<u64> = answers.iter().map(|answer| answer.id).collect();
    assert_eq!(ids, vec![1, 2, 3, 4]);
    assert!(answers.iter().any(|answer| answer.proof == Proof::Winnable));
}

#[test]
fn a_yukon_deal_gets_a_real_answer() {
    let Ok(mut solver) = ThreadSolver::spawn() else {
        panic!("the solver thread must start");
    };
    let yukon = Variant::Yukon(YukonRules::Classic);
    solver.submit(query(1, yukon, 1));
    solver.submit(query(2, yukon, 24));
    let proofs: Vec<Proof> = collect(&mut solver, 2)
        .iter()
        .map(|answer| answer.proof)
        .collect();
    assert_eq!(proofs, vec![Proof::Winnable, Proof::Unwinnable]);
}

#[test]
fn cancelling_drops_queued_jobs_and_keeps_the_worker_usable() {
    let Ok(mut solver) = ThreadSolver::spawn() else {
        panic!("the solver thread must start");
    };
    busy_with_deals(&mut solver);
    solver.cancel(Lane::Deals);
    solver.submit(query(
        99,
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        0,
    ));
    let answers = collect(&mut solver, 1);
    assert!(!answers.is_empty());
    assert!(answers.iter().all(|answer| answer.id == 99), "{answers:?}");
}

#[test]
fn a_position_query_does_not_wait_behind_a_batch_of_deals() {
    let position = near_the_win(1000);
    let (gate, mut solver) = with_deals_held();
    busy_with_deals(&mut solver);
    solver.submit(position);
    let answers = collect(&mut solver, 1);
    solver.cancel(Lane::Deals);
    drop(gate);
    let ids: Vec<u64> = answers.iter().map(|answer| answer.id).collect();
    assert_eq!(ids, vec![1000]);
    assert_eq!(answers[0].proof, Proof::Winnable);
}

#[test]
fn cancelling_the_deals_leaves_a_position_query_alone() {
    let position = near_the_win(1000);
    let (gate, mut solver) = with_deals_held();
    busy_with_deals(&mut solver);
    solver.submit(position);
    solver.cancel(Lane::Deals);
    drop(gate);
    let answers = collect(&mut solver, 1);
    assert_eq!(answers.first().map(|answer| answer.id), Some(1000));
}

#[test]
fn cancelling_the_position_leaves_the_deals_alone() {
    let Ok(mut solver) = ThreadSolver::spawn() else {
        panic!("the solver thread must start");
    };
    solver.submit(query(
        1,
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        0,
    ));
    solver.cancel(Lane::Position);
    let answers = collect(&mut solver, 1);
    assert_eq!(answers.first().map(|answer| answer.id), Some(1));
}

#[test]
fn each_worker_lowers_its_own_priority_before_it_answers() {
    let fake = Arc::new(FakeNative::new(Flavour::Windows, FakeAnswer::Accept));
    let Ok(mut solver) = ThreadSolver::spawn_with(fake.clone()) else {
        panic!("the solver threads must start");
    };
    solver.submit(query(
        1,
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        0,
    ));
    solver.submit(near_the_win(2));
    assert_eq!(collect(&mut solver, 2).len(), 2);
    assert_eq!(fake.thread_calls(), 2);
    assert!(fake.process_calls().is_empty());
}

#[test]
fn a_search_ends_when_the_solver_thread_panics() {
    let solve: Arc<TestSolve> = Arc::new(|_, _| panic!("the solver blows up"));
    let (_events, mut solver) = spawn_observed_with(Some(solve));
    solver.submit(query(
        41,
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        0,
    ));
    solver.submit(query(
        42,
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        1,
    ));
    let started = Instant::now();
    let mut answers = Vec::new();
    while answers.len() < 2 && started.elapsed() < Duration::from_secs(15) {
        answers.extend(solver.poll());
        thread::sleep(Duration::from_millis(5));
    }
    let mut ids: Vec<(u64, Proof)> = answers
        .iter()
        .map(|answer| (answer.id, answer.proof))
        .collect();
    ids.sort_by_key(|(id, _)| *id);
    assert_eq!(ids, vec![(41, Proof::Unknown), (42, Proof::Unknown)]);
}

#[test]
fn a_stopped_worker_answers_unknown_instead_of_hanging_the_search() {
    let mut solver = ThreadSolver::without_worker();
    solver.submit(query(
        7,
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        1,
    ));
    solver.submit(near_the_win(8));
    let mut ids: Vec<(u64, Proof)> = solver
        .poll()
        .iter()
        .map(|answer| (answer.id, answer.proof))
        .collect();
    ids.sort_by_key(|(id, _)| *id);
    assert_eq!(ids, vec![(7, Proof::Unknown), (8, Proof::Unknown)]);
}

fn spawn_observed_with(solve: Option<Arc<TestSolve>>) -> (Receiver<WorkEvent>, ThreadSolver) {
    let (tx, rx) = channel();
    let solver = ThreadSolver::spawn_inner(Arc::new(SystemPriority), Some(tx), solve)
        .expect("the solver thread must start");
    (rx, solver)
}

fn spawn_observed() -> (Receiver<WorkEvent>, ThreadSolver) {
    spawn_observed_with(None)
}

fn wait_for_event(
    rx: &Receiver<WorkEvent>,
    mut pred: impl FnMut(&WorkEvent) -> bool,
) -> Vec<WorkEvent> {
    let started = Instant::now();
    let mut seen = Vec::new();
    while started.elapsed() < WAIT {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(event) => {
                let matched = pred(&event);
                seen.push(event);
                if matched {
                    return seen;
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => thread::yield_now(),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    panic!("timed out waiting for solver work event; seen={seen:?}");
}

fn heavy_klondike_near_win(id: u64) -> Query {
    let variant = Variant::Klondike(DrawCount::One);
    let options = GameOptions {
        klondike_passes: StockPasses::Three,
        ..GameOptions::DEFAULT
    };
    let Verdict::Winnable { moves } = solve_with(
        variant,
        14,
        options,
        SolveBudget::default_for_with(variant, options),
    ) else {
        panic!("Klondike limited-passes deal 14 is winnable");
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
fn cancelling_stops_an_in_flight_search_and_starts_the_next_question_at_once() {
    let (events, mut solver) = spawn_observed();
    solver.submit(query(1, Variant::Spider(SuitCount::Four), 44));
    wait_for_event(&events, |event| {
        *event == WorkEvent::Started(Lane::Deals, 1)
    });
    solver.cancel(Lane::Deals);
    solver.submit(query(2, Variant::FreeCell(FreeCellRules::Classic), 0));
    let answers = collect(&mut solver, 1);
    let after = wait_for_event(&events, |event| {
        matches!(
            event,
            WorkEvent::Finished {
                lane: Lane::Deals,
                id: 2,
                ..
            }
        )
    });
    assert!(
        after.contains(&WorkEvent::Finished {
            lane: Lane::Deals,
            id: 1,
            stopped: true,
        }),
        "expected deal 1 to stop in flight; events={after:?}"
    );
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].id, 2);
    assert_eq!(answers[0].proof, Proof::Winnable);
    assert!(!answers[0].stopped);
}

#[test]
fn a_heavy_position_search_stops_a_heavy_deals_search_and_re_asks_it_afterwards() {
    let calls = AtomicUsize::new(0);
    let solve: Arc<TestSolve> = Arc::new(move |query, stop| {
        if calls.fetch_add(1, Ordering::SeqCst) == 0 {
            while !stop() {
                thread::yield_now();
            }
            return Answer {
                id: query.id,
                stopped: true,
                ..Answer::unknown(query.id)
            };
        }
        solve_query(query, stop)
    });
    let (events, mut solver) = spawn_observed_with(Some(solve));
    let deals_query = query(1, Variant::Pyramid(PyramidRules::Relaxed), 7);
    let position_query = heavy_klondike_near_win(2);
    assert!(deals_query.is_heavy());
    assert!(position_query.is_heavy());

    solver.submit(deals_query.clone());
    let mut log = wait_for_event(&events, |event| {
        *event == WorkEvent::Started(Lane::Deals, 1)
    });
    solver.submit(position_query);

    let answers = collect(&mut solver, 2);
    while let Ok(event) = events.try_recv() {
        log.push(event);
    }
    assert_eq!(answers.len(), 2);
    assert!(answers.iter().all(|answer| !answer.stopped));
    let position = answers
        .iter()
        .find(|answer| answer.id == 2)
        .expect("the position query is answered");
    let deal = answers
        .iter()
        .find(|answer| answer.id == 1)
        .expect("the deals query is answered");
    assert_eq!(position.proof, Proof::Winnable);
    assert_eq!(deal.proof, oxysol_tui::prove(&deals_query));

    let deals_stopped = log
        .iter()
        .position(|e| {
            *e == WorkEvent::Finished {
                lane: Lane::Deals,
                id: 1,
                stopped: true,
            }
        })
        .expect("heavy deals search should have stopped for heavy position");
    let pos_started = log
        .iter()
        .position(|e| *e == WorkEvent::Started(Lane::Position, 2))
        .expect("heavy position search should have started");
    let pos_finished = log
        .iter()
        .position(|e| {
            *e == WorkEvent::Finished {
                lane: Lane::Position,
                id: 2,
                stopped: false,
            }
        })
        .expect("heavy position search should have finished");
    let deals_restarted = log
        .iter()
        .rposition(|e| *e == WorkEvent::Started(Lane::Deals, 1))
        .expect("heavy deals search should have restarted");
    assert!(deals_stopped < pos_started, "{log:?}");
    assert!(pos_finished < deals_restarted, "{log:?}");
}

#[test]
fn cancelling_a_stopped_heavy_deals_search_does_not_re_ask_it() {
    let (events, mut solver) = spawn_observed();
    solver.submit(query(1, Variant::Spider(SuitCount::Four), 44));
    wait_for_event(&events, |event| {
        *event == WorkEvent::Started(Lane::Deals, 1)
    });
    solver.submit(heavy_klondike_near_win(2));
    solver.cancel(Lane::Deals);
    let pos = collect(&mut solver, 1);
    assert_eq!(pos.len(), 1);
    assert_eq!(pos[0].id, 2);

    solver.submit(query(3, Variant::FreeCell(FreeCellRules::Classic), 0));
    let next = collect(&mut solver, 1);
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].id, 3);
}

#[test]
fn a_light_position_query_does_not_stop_a_heavy_deals_search() {
    let (events, mut solver) = spawn_observed();
    solver.submit(query(1, Variant::Pyramid(PyramidRules::Relaxed), 7));
    let mut log = wait_for_event(&events, |event| {
        *event == WorkEvent::Started(Lane::Deals, 1)
    });
    solver.submit(near_the_win(2));
    let answers = collect(&mut solver, 2);
    while let Ok(event) = events.try_recv() {
        log.push(event);
    }
    assert_eq!(answers.iter().filter(|a| a.id == 2).count(), 1);
    assert_eq!(answers.iter().filter(|a| a.id == 1).count(), 1);
    assert!(
        !log.contains(&WorkEvent::Finished {
            lane: Lane::Deals,
            id: 1,
            stopped: true,
        }),
        "light position query should not stop heavy deals search; log={log:?}"
    );
}

fn capture_solver_logs(level: tracing::Level, f: impl FnOnce()) -> String {
    use std::io;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Buf(Arc<Mutex<Vec<u8>>>);
    struct Guard(Arc<Mutex<Vec<u8>>>);

    impl io::Write for Guard {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if let Ok(mut guard) = self.0.lock() {
                guard.extend_from_slice(buf);
            }
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Buf {
        type Writer = Guard;
        fn make_writer(&'a self) -> Self::Writer {
            Guard(Arc::clone(&self.0))
        }
    }

    let buffer = Buf::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(buffer.clone())
        .with_ansi(false)
        .with_max_level(level)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        tracing::callsite::rebuild_interest_cache();
        f();
    });
    let bytes = buffer.0.lock().map(|g| g.clone()).unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn slow_solve_logs_warning_at_limit_and_fast_solve_logs_debug() {
    let q = query(42, Variant::FreeCell(FreeCellRules::Classic), 7);
    let answer = Answer {
        proof: Proof::Winnable,
        nodes: 123,
        ..Answer::unknown(42)
    };

    let warn_log = capture_solver_logs(tracing::Level::INFO, || {
        log_solve(
            Lane::Deals,
            &q,
            &answer,
            Duration::from_millis(SLOW_SOLVE_WARN_MS),
        );
        log_solve(
            Lane::Deals,
            &q,
            &answer,
            Duration::from_millis(SLOW_SOLVE_WARN_MS - 1),
        );
    });
    let debug_log = capture_solver_logs(tracing::Level::DEBUG, || {
        log_solve(Lane::Deals, &q, &answer, Duration::from_millis(12));
    });

    assert!(warn_log.contains("WARN"), "{warn_log}");
    assert!(
        warn_log.contains("solver query took unusually long"),
        "{warn_log}"
    );
    assert!(warn_log.contains("elapsed_ms=10000"), "{warn_log}");
    assert!(!warn_log.contains("solver query finished"), "{warn_log}");
    assert!(debug_log.contains("DEBUG"), "{debug_log}");
    assert!(debug_log.contains("solver query finished"), "{debug_log}");
    assert!(debug_log.contains("elapsed_ms=12"), "{debug_log}");
}
