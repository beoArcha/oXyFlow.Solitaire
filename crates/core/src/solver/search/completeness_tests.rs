use super::store::Whole;
use super::{
    BeamConfig, Finisher, Model, Outcome, PrunedOutcome, StateCodec, StepBuf, Strategy,
    WeightedConfig, beam_search, run, run_pruned, run_stored, weighted_best_first_search,
};
use crate::moves::Move;
use std::cell::Cell;
use std::rc::Rc;

const NO_FINISH: Finisher<'static> = Finisher {
    finish: &|_| None,
    stop: &|| false,
};

#[derive(Clone)]
struct DeadRoot {
    key_calls: Rc<Cell<u32>>,
    steps_calls: Rc<Cell<u32>>,
}

impl DeadRoot {
    fn new() -> Self {
        Self {
            key_calls: Rc::new(Cell::new(0)),
            steps_calls: Rc::new(Cell::new(0)),
        }
    }
}

impl Model for DeadRoot {
    type Step = u8;
    type Key = u8;

    fn is_won(&self) -> bool {
        false
    }

    fn key(&self) -> u8 {
        self.key_calls.set(self.key_calls.get() + 1);
        0
    }

    fn steps(&self, out: &mut StepBuf<u8>) {
        self.steps_calls.set(self.steps_calls.get() + 1);
        out.push(1);
    }

    fn apply(&mut self, _: u8) {}

    fn replay(&mut self, _: u8, _: &mut Vec<Move>) {}

    fn pack_step(step: u8) -> Option<u16> {
        Some(u16::from(step))
    }

    fn unpack_step(raw: u16) -> Option<u8> {
        u8::try_from(raw).ok()
    }

    fn settle(&mut self, _: &mut Vec<Move>) {}

    fn is_dead(&self) -> bool {
        true
    }
}

struct CountingStore {
    keep_calls: Cell<u32>,
    dead_keep_calls: Cell<u32>,
}

impl CountingStore {
    fn new() -> Self {
        Self {
            keep_calls: Cell::new(0),
            dead_keep_calls: Cell::new(0),
        }
    }
}

struct ModelStore<'a> {
    counters: &'a CountingStore,
}

impl<M: Model> StateCodec<M> for ModelStore<'_> {
    type Code = M;

    fn encode(&self, position: &M) -> Option<M> {
        self.counters
            .keep_calls
            .set(self.counters.keep_calls.get() + 1);
        if position.is_dead() {
            self.counters
                .dead_keep_calls
                .set(self.counters.dead_keep_calls.get() + 1);
        }
        Some(position.clone())
    }

    fn decode(&self, code: &M) -> Option<M> {
        Some(code.clone())
    }
}

#[derive(Clone)]
struct DeadChildThenWin {
    id: u8,
    dead: bool,
    won: bool,
    dead_key_calls: Rc<Cell<u32>>,
}

impl DeadChildThenWin {
    fn root() -> Self {
        Self {
            id: 0,
            dead: false,
            won: false,
            dead_key_calls: Rc::new(Cell::new(0)),
        }
    }
}

impl Model for DeadChildThenWin {
    type Step = u8;
    type Key = u8;

    fn is_won(&self) -> bool {
        self.won
    }

    fn key(&self) -> u8 {
        if self.dead {
            self.dead_key_calls.set(self.dead_key_calls.get() + 1);
        }
        self.id
    }

    fn steps(&self, out: &mut StepBuf<u8>) {
        if self.id == 0 {
            out.push(1);
            out.push(2);
        }
    }

    fn apply(&mut self, step: u8) {
        self.id = step;
        self.dead = step == 1;
        self.won = step == 2;
    }

    fn replay(&mut self, step: u8, _: &mut Vec<Move>) {
        self.apply(step);
    }

    fn pack_step(step: u8) -> Option<u16> {
        Some(u16::from(step))
    }

    fn unpack_step(raw: u16) -> Option<u8> {
        u8::try_from(raw).ok()
    }

    fn settle(&mut self, _: &mut Vec<Move>) {}

    fn is_dead(&self) -> bool {
        self.dead
    }
}

#[derive(Clone)]
struct FiniteDeadEnd {
    id: u8,
}

impl Model for FiniteDeadEnd {
    type Step = u8;
    type Key = u8;

    fn is_won(&self) -> bool {
        false
    }

    fn key(&self) -> u8 {
        self.id
    }

    fn steps(&self, out: &mut StepBuf<u8>) {
        if self.id == 0 {
            out.push(1);
        }
    }

    fn apply(&mut self, step: u8) {
        self.id = step;
    }

    fn replay(&mut self, step: u8, _: &mut Vec<Move>) {
        self.apply(step);
    }

    fn pack_step(step: u8) -> Option<u16> {
        Some(u16::from(step))
    }

    fn unpack_step(raw: u16) -> Option<u8> {
        u8::try_from(raw).ok()
    }

    fn settle(&mut self, _: &mut Vec<Move>) {}
}

fn is_pruned_out_of_budget(outcome: &PrunedOutcome) -> bool {
    match outcome {
        PrunedOutcome::OutOfBudget => true,
        PrunedOutcome::Won(_) | PrunedOutcome::Stopped => false,
    }
}

#[test]
fn best_first_skips_dead_children_before_counting_storing_or_inserting() {
    let root = DeadChildThenWin::root();
    let counters = CountingStore::new();
    let searched = run_stored(
        &root,
        |_| {
            Some(ModelStore {
                counters: &counters,
            })
        },
        2,
        NO_FINISH,
    );
    assert!(matches!(searched.outcome, Outcome::Won(_)));
    assert_eq!(searched.nodes, 2);
    assert_eq!(root.dead_key_calls.get(), 0);
    assert_eq!(counters.dead_keep_calls.get(), 0);
    assert_eq!(counters.keep_calls.get(), 1);
}

#[test]
fn run_exhausts_dead_root_without_hashing_storing_or_expanding() {
    for strategy in [Strategy::DepthFirst, Strategy::BestFirst] {
        let root = DeadRoot::new();
        let searched = run(strategy, &root, 100, NO_FINISH);
        assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
        assert_eq!(searched.nodes, 1);
        assert_eq!(root.key_calls.get(), 0);
        assert_eq!(root.steps_calls.get(), 0);
    }
    let root = DeadRoot::new();
    let counters = CountingStore::new();
    let stored = run_stored(
        &root,
        |_| {
            Some(ModelStore {
                counters: &counters,
            })
        },
        100,
        NO_FINISH,
    );
    assert!(matches!(stored.outcome, Outcome::Exhausted(_)));
    assert_eq!(stored.nodes, 1);
    assert_eq!(root.key_calls.get(), 0);
    assert_eq!(root.steps_calls.get(), 0);
    assert_eq!(counters.keep_calls.get(), 0);
}

#[test]
fn run_pruned_exhausts_dead_root_without_calling_plan() {
    let root = DeadRoot::new();
    let searched = run_pruned(&root, 100, NO_FINISH, |_, _, _, _| {
        panic!("pruned plan must not run on a dead root");
    });
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
    assert_eq!(searched.nodes, 1);
    assert_eq!(root.key_calls.get(), 0);
    assert_eq!(root.steps_calls.get(), 0);
}

#[test]
fn run_pruned_keeps_zero_nodes_for_zero_budget_on_live_root() {
    let root = FiniteDeadEnd { id: 0 };
    let zero = run_pruned(&root, 0, NO_FINISH, |_, _, _, _| {
        panic!("plan must not run at budget 0");
    });
    assert!(matches!(zero.outcome, Outcome::OutOfBudget));
    assert_eq!(zero.nodes, 0);
    let one = run_pruned(&root, 1, NO_FINISH, |_, _, _, _| {
        panic!("plan must not run at budget 1");
    });
    assert!(matches!(one.outcome, Outcome::OutOfBudget));
    assert_eq!(one.nodes, 1);
}

#[test]
fn pruned_drivers_return_out_of_budget_when_live_space_is_exhausted() {
    let root = FiniteDeadEnd { id: 0 };
    let weighted = WeightedConfig {
        g_weight: 1,
        children: 4,
    };
    let beam = BeamConfig {
        width: 4,
        children: 4,
        stratum: |_: &FiniteDeadEnd| 0,
    };
    let weighted_direct = weighted_best_first_search::<FiniteDeadEnd, Whole>(
        &root,
        &[],
        None,
        1,
        100,
        weighted,
        NO_FINISH,
    );
    assert!(is_pruned_out_of_budget(&weighted_direct.outcome));
    assert_eq!(weighted_direct.nodes, 2);

    let beam_direct =
        beam_search::<FiniteDeadEnd, Whole>(&root, &[], None, 1, 100, beam, NO_FINISH);
    assert!(is_pruned_out_of_budget(&beam_direct.outcome));
    assert_eq!(beam_direct.nodes, 2);

    let via_weighted = run_pruned(&root, 100, NO_FINISH, |r, p, budget, finish| {
        weighted_best_first_search::<FiniteDeadEnd, Whole>(r, p, None, 1, budget, weighted, finish)
    });
    assert!(matches!(via_weighted.outcome, Outcome::OutOfBudget));
    assert_eq!(via_weighted.nodes, 2);

    let via_beam = run_pruned(&root, 100, NO_FINISH, |r, p, budget, finish| {
        beam_search::<FiniteDeadEnd, Whole>(
            r,
            p,
            None,
            1,
            budget,
            BeamConfig {
                width: 4,
                children: 4,
                stratum: |_: &FiniteDeadEnd| 0,
            },
            finish,
        )
    });
    assert!(matches!(via_beam.outcome, Outcome::OutOfBudget));
    assert_eq!(via_beam.nodes, 2);
}
