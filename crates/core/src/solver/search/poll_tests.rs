use super::Poll;
use crate::moves::Move;
use crate::solver::STOP_POLL_NODES;
use crate::solver::search::complete::{
    search_best_first_default as best_first, search_depth_first_default as depth_first,
};
use crate::solver::search::store::Whole;
use crate::solver::search::{
    BeamConfig, Finisher, Model, Outcome, Searched, StepBuf, WeightedConfig, beam_search,
    weighted_best_first_search,
};
use std::cell::Cell;

const DUPLICATES: u16 = 3 * STOP_POLL_NODES as u16;
const BUDGET: u64 = 1_000;

/// A position whose every step leads back to itself, so every candidate child is a duplicate and
/// no search ever counts a second node.
#[derive(Clone)]
struct Spin;

impl Model for Spin {
    type Step = u16;
    type Key = u8;

    fn is_won(&self) -> bool {
        false
    }

    fn key(&self) -> u8 {
        0
    }

    fn steps(&self, out: &mut StepBuf<u16>) {
        out.extend(0..DUPLICATES);
    }

    fn apply(&mut self, _: u16) {}

    fn replay(&mut self, _: u16, _: &mut Vec<Move>) {}

    fn pack_step(step: u16) -> Option<u16> {
        Some(step)
    }

    fn unpack_step(raw: u16) -> Option<u16> {
        Some(raw)
    }

    fn settle(&mut self, _: &mut Vec<Move>) {}
}

/// Runs `search` with a signal that says stop at its second question; the outcome and the number
/// of questions.
fn stopped_at_second_ask(search: impl FnOnce(Finisher) -> Searched) -> (Searched, u32) {
    let asked = Cell::new(0u32);
    let stop = || {
        asked.set(asked.get() + 1);
        asked.get() >= 2
    };
    let finisher = Finisher {
        finish: &|_| None,
        stop: &stop,
    };
    let searched = search(finisher);
    (searched, asked.get())
}

fn assert_stopped_among_duplicates(driver: &str, search: impl FnOnce(Finisher) -> Searched) {
    let (searched, asked) = stopped_at_second_ask(search);
    assert!(
        matches!(searched.outcome, Outcome::Stopped),
        "{driver} did not stop among duplicates"
    );
    assert_eq!(asked, 2, "{driver}");
    assert_eq!(searched.nodes, 1, "{driver}");
}

#[test]
fn a_poll_asks_at_its_first_candidate_and_then_once_per_interval() {
    let asked = Cell::new(0u32);
    let stop = || {
        asked.set(asked.get() + 1);
        false
    };
    let mut poll = Poll::new(&stop);
    for _ in 0..2 * STOP_POLL_NODES {
        assert!(!poll.stopped());
    }
    assert_eq!(asked.get(), 2);
    assert!(!poll.stopped());
    assert_eq!(asked.get(), 3);
}

#[test]
fn every_driver_stops_within_one_interval_when_every_candidate_is_a_duplicate() {
    assert_stopped_among_duplicates("depth-first", |finisher| {
        depth_first(&Spin, &[], BUDGET, finisher)
    });
    assert_stopped_among_duplicates("best-first", |finisher| {
        best_first(&Spin, &[], BUDGET, finisher)
    });
    let weighted = WeightedConfig {
        g_weight: 1,
        children: usize::from(DUPLICATES),
    };
    assert_stopped_among_duplicates("weighted best-first", |finisher| {
        weighted_best_first_search::<Spin, Whole>(&Spin, &[], None, 1, BUDGET, weighted, finisher)
            .into_searched()
    });
    let beam = BeamConfig {
        width: 1,
        children: usize::from(DUPLICATES),
        stratum: |_: &Spin| 0,
    };
    assert_stopped_among_duplicates("beam", |finisher| {
        beam_search::<Spin, Whole>(&Spin, &[], None, 1, BUDGET, beam, finisher).into_searched()
    });
}
