use std::sync::Mutex;
use std::time::{Duration, Instant};

use oxysol_core::{
    DrawCount, Move, PyramidRules, SolveBudget, Variant, Verdict, YukonRules, solve,
};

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
