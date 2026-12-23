//! Unit tests for the unified node store: Node sizes, step-code failure handling, depth bounds,
//! beam codec integration, beam limits and back links, and non-'static borrowed models.

use super::store::{Node, NodeArena, StateCodec, Trail, Whole};
use super::{
    BeamConfig, Hooks, Model, Outcome, PrunedOutcome, StepBuf, Strategy, WeightedConfig,
    beam_search, run, run_stored, weighted_best_first_search,
};
use crate::moves::Move;
use crate::solver_models::packed::Packed;
use std::cell::Cell;
use std::mem::size_of;

const NO_HOOKS: Hooks<'static> = Hooks {
    finish: &|_| None,
    stop: &|| false,
};

#[derive(Clone)]
struct LineModel {
    at: u8,
    goal: u8,
    reject_pack: bool,
    reject_unpack: bool,
}

impl LineModel {
    fn new(goal: u8, reject_pack: bool, reject_unpack: bool) -> Self {
        Self {
            at: 0,
            goal,
            reject_pack,
            reject_unpack,
        }
    }
}

#[derive(Clone, Copy)]
struct LineStep {
    delta: u8,
    reject_pack: bool,
    reject_unpack: bool,
}

impl Model for LineModel {
    type Step = LineStep;
    type Key = u32;

    fn is_won(&self) -> bool {
        self.at >= self.goal
    }

    fn key(&self) -> u32 {
        u32::from(self.at)
    }

    fn steps(&self, out: &mut StepBuf<LineStep>) {
        if self.at < self.goal {
            out.push(LineStep {
                delta: 1,
                reject_pack: self.reject_pack,
                reject_unpack: self.reject_unpack,
            });
        }
    }

    fn apply(&mut self, step: LineStep) {
        self.at = self.at.saturating_add(step.delta);
    }

    fn replay(&mut self, step: LineStep, moves: &mut Vec<Move>) {
        self.apply(step);
        moves.push(Move::Stock);
    }

    fn pack_step(step: LineStep) -> Option<u16> {
        if step.reject_pack {
            return None;
        }
        let flag = u16::from(step.reject_unpack) << 8;
        Some(flag | u16::from(step.delta))
    }

    fn unpack_step(raw: u16) -> Option<LineStep> {
        if (raw >> 8) != 0 {
            return None;
        }
        Some(LineStep {
            delta: (raw & 0xff) as u8,
            reject_pack: false,
            reject_unpack: false,
        })
    }

    fn settle(&mut self, _: &mut Vec<Move>) {}
}

struct CompactLineCodec {
    goal: u8,
    encodes: Cell<u32>,
    decodes: Cell<u32>,
    fail_encode: bool,
}

impl CompactLineCodec {
    fn new(goal: u8, fail_encode: bool) -> Self {
        Self {
            goal,
            encodes: Cell::new(0),
            decodes: Cell::new(0),
            fail_encode,
        }
    }
}

impl StateCodec<LineModel> for CompactLineCodec {
    type Code = u8;

    fn encode(&self, position: &LineModel) -> Option<u8> {
        self.encodes.set(self.encodes.get() + 1);
        if self.fail_encode {
            return None;
        }
        Some(position.at)
    }

    fn decode(&self, code: &u8) -> Option<LineModel> {
        self.decodes.set(self.decodes.get() + 1);
        Some(LineModel {
            at: *code,
            goal: self.goal,
            reject_pack: false,
            reject_unpack: false,
        })
    }
}

#[derive(Clone)]
struct Borrowed<'a> {
    target: &'a [u8],
    at: usize,
}

impl Model for Borrowed<'_> {
    type Step = u8;
    type Key = u64;

    fn is_won(&self) -> bool {
        self.at >= self.target.len()
    }

    fn key(&self) -> u64 {
        u64::try_from(self.at).unwrap()
    }

    fn steps(&self, out: &mut StepBuf<u8>) {
        if let Some(&step) = self.target.get(self.at) {
            out.push(step);
        }
    }

    fn apply(&mut self, _: u8) {
        self.at += 1;
    }

    fn replay(&mut self, _: u8, moves: &mut Vec<Move>) {
        self.at += 1;
        moves.push(Move::Stock);
    }

    fn pack_step(step: u8) -> Option<u16> {
        Some(u16::from(step))
    }

    fn unpack_step(raw: u16) -> Option<u8> {
        u8::try_from(raw).ok()
    }

    fn settle(&mut self, _: &mut Vec<Move>) {}
}

struct BorrowedCodec<'a> {
    target: &'a [u8],
}

impl<'a> StateCodec<Borrowed<'a>> for BorrowedCodec<'a> {
    type Code = u8;

    fn encode(&self, position: &Borrowed<'a>) -> Option<u8> {
        u8::try_from(position.at).ok()
    }

    fn decode(&self, code: &u8) -> Option<Borrowed<'a>> {
        Some(Borrowed {
            target: self.target,
            at: usize::from(*code),
        })
    }
}

#[test]
fn node_sizes_match_packed_targets() {
    assert_eq!(size_of::<Node<u64>>(), 16);
    assert_eq!(size_of::<Node<Packed<[u64; 2]>>>(), 24);
    assert_eq!(size_of::<Node<Packed<[u64; 3]>>>(), 32);
    assert_eq!(size_of::<Node<[u8; 96]>>(), 104);
}

#[test]
fn pack_step_failure_ends_search_as_out_of_budget_without_panicking() {
    let root = LineModel::new(2, true, false);
    let best = run(Strategy::BestFirst, &root, 20, NO_HOOKS);
    assert!(matches!(best.outcome, Outcome::OutOfBudget));

    let weighted = weighted_best_first_search::<LineModel, Whole>(
        &root,
        &[],
        None,
        1,
        20,
        WeightedConfig {
            g_weight: 1,
            children: 4,
        },
        NO_HOOKS,
    );
    assert!(matches!(weighted.outcome, PrunedOutcome::OutOfBudget));

    let beam = beam_search::<LineModel, Whole>(
        &root,
        &[],
        None,
        1,
        20,
        BeamConfig {
            width: 4,
            children: 4,
            stratum: |_: &LineModel| 0,
        },
        NO_HOOKS,
    );
    assert!(matches!(beam.outcome, PrunedOutcome::OutOfBudget));
}

#[test]
fn unpack_step_failure_on_stored_history_ends_search_as_out_of_budget() {
    let root = LineModel::new(2, false, true);
    let best = run(Strategy::BestFirst, &root, 20, NO_HOOKS);
    assert!(matches!(best.outcome, Outcome::OutOfBudget));

    let weighted = weighted_best_first_search::<LineModel, Whole>(
        &root,
        &[],
        None,
        1,
        20,
        WeightedConfig {
            g_weight: 1,
            children: 4,
        },
        NO_HOOKS,
    );
    assert!(matches!(weighted.outcome, PrunedOutcome::OutOfBudget));

    let beam = beam_search::<LineModel, Whole>(
        &root,
        &[],
        None,
        1,
        20,
        BeamConfig {
            width: 4,
            children: 4,
            stratum: |_: &LineModel| 0,
        },
        NO_HOOKS,
    );
    assert!(matches!(beam.outcome, PrunedOutcome::OutOfBudget));
}

#[test]
fn depth_bound_at_u16_max_stops_without_wrapping() {
    let root = LineModel::new(3, false, false);
    let mut arena = NodeArena::new(&Whole);
    let root_id = arena.push_root(&root).unwrap();
    let step = LineStep {
        delta: 1,
        reject_pack: false,
        reject_unpack: false,
    };
    let (at_max, depth) = arena
        .push_child(&root, root_id, step, u16::MAX - 1)
        .unwrap();
    assert_eq!(depth, u16::MAX);
    assert_eq!(arena.len(), 2);
    assert!(arena.push_child(&root, at_max, step, u16::MAX).is_none());
    assert_eq!(arena.len(), 2);
}

#[test]
fn beam_search_uses_state_codec_for_winning_paths_and_failures() {
    let root = LineModel::new(3, false, false);
    let codec = CompactLineCodec::new(3, false);
    let config = BeamConfig {
        width: 4,
        children: 4,
        stratum: |_: &LineModel| 0,
    };
    let won = beam_search(&root, &[], Some(&codec), 1, 20, config, NO_HOOKS);
    let PrunedOutcome::Won(moves) = won.outcome else {
        panic!("expected beam win");
    };
    assert_eq!(moves.len(), 3);
    assert!(codec.encodes.get() >= 3);
    assert!(codec.decodes.get() >= 3);

    let broken = CompactLineCodec::new(3, true);
    let failed = beam_search(
        &root,
        &[],
        Some(&broken),
        1,
        20,
        BeamConfig {
            width: 4,
            children: 4,
            stratum: |_: &LineModel| 0,
        },
        NO_HOOKS,
    );
    assert!(matches!(failed.outcome, PrunedOutcome::OutOfBudget));
}

#[test]
fn borrowed_non_static_model_solves_through_every_driver() {
    let deal = [1_u8, 2, 3];
    let root = Borrowed {
        target: &deal,
        at: 0,
    };
    let codec = BorrowedCodec { target: &deal };

    for strategy in [Strategy::DepthFirst, Strategy::BestFirst] {
        let searched = run(strategy, &root, 20, NO_HOOKS);
        let Outcome::Won(moves) = searched.outcome else {
            panic!("expected win");
        };
        assert_eq!(moves.len(), 3);
    }

    let stored = run_stored(
        &root,
        |_| Some(BorrowedCodec { target: &deal }),
        20,
        NO_HOOKS,
    );
    assert!(matches!(stored.outcome, Outcome::Won(moves) if moves.len() == 3));

    let weighted = weighted_best_first_search(
        &root,
        &[],
        Some(&codec),
        1,
        20,
        WeightedConfig {
            g_weight: 1,
            children: 4,
        },
        NO_HOOKS,
    );
    assert!(matches!(weighted.outcome, PrunedOutcome::Won(moves) if moves.len() == 3));

    let beam = beam_search(
        &root,
        &[],
        Some(&codec),
        1,
        20,
        BeamConfig {
            width: 4,
            children: 4,
            stratum: |_: &Borrowed<'_>| 0,
        },
        NO_HOOKS,
    );
    assert!(matches!(beam.outcome, PrunedOutcome::Won(moves) if moves.len() == 3));
}

/// A binary tree of distinct positions, won only at depth `goal`.
#[derive(Clone)]
struct Fan {
    path: u32,
    depth: u8,
    goal: u8,
}

impl Fan {
    fn new(goal: u8) -> Self {
        Self {
            path: 0,
            depth: 0,
            goal,
        }
    }
}

impl Model for Fan {
    type Step = u8;
    type Key = u32;

    fn is_won(&self) -> bool {
        self.depth >= self.goal
    }

    fn key(&self) -> u32 {
        (1 << self.depth) | self.path
    }

    fn steps(&self, out: &mut StepBuf<u8>) {
        if self.depth < self.goal {
            out.push(0);
            out.push(1);
        }
    }

    fn apply(&mut self, step: u8) {
        self.path |= u32::from(step) << self.depth;
        self.depth += 1;
    }

    fn replay(&mut self, step: u8, moves: &mut Vec<Move>) {
        self.apply(step);
        moves.push(Move::Stock);
    }

    fn pack_step(step: u8) -> Option<u16> {
        Some(u16::from(step))
    }

    fn unpack_step(raw: u16) -> Option<u8> {
        u8::try_from(raw).ok()
    }

    fn settle(&mut self, _: &mut Vec<Move>) {}
}

fn fan_beam(width: usize) -> BeamConfig<Fan> {
    BeamConfig {
        width,
        children: 2,
        stratum: |_: &Fan| 0,
    }
}

#[test]
fn beam_at_its_limit_stops_with_exactly_the_limit_counted() {
    let root = Fan::new(16);

    let beam = beam_search::<Fan, Whole>(&root, &[], None, 1, 20, fan_beam(4), NO_HOOKS);

    assert!(matches!(beam.outcome, PrunedOutcome::OutOfBudget));
    assert_eq!(beam.nodes, 20);
}

#[test]
fn beam_win_follows_back_links_through_every_level() {
    let root = Fan::new(6);

    let beam = beam_search::<Fan, Whole>(&root, &[], None, 1, 1_000, fan_beam(1), NO_HOOKS);

    assert!(matches!(beam.outcome, PrunedOutcome::Won(moves) if moves.len() == 6));
}

#[test]
fn trail_path_reads_steps_back_to_the_root_and_rejects_forward_links() {
    let mut trail = Trail::new();
    let first = trail.push(0, 1).unwrap();
    let second = trail.push(first, 0).unwrap();
    let forward = trail.push(9, 1).unwrap();

    let path = trail.path::<Fan>(second);
    let broken = trail.path::<Fan>(forward);

    assert_eq!(path, Some(vec![1, 0]));
    assert_eq!(broken, None);
}
