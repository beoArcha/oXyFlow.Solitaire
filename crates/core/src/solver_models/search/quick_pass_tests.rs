use super::{Hooks, Model, Outcome, QuickPass, Searched, StepBuf, run_quick_then_complete};
use crate::moves::Move;
use std::cell::Cell;

/// A line of positions walked one by one. The quick search sees only the first `quick_end` of them,
/// the complete one all up to `end`.
#[derive(Clone)]
struct Line {
    at: u64,
    end: u64,
    quick_end: Option<u64>,
    win: Option<u64>,
}

impl Model for Line {
    type Step = u8;
    type Key = u64;

    fn is_won(&self) -> bool {
        self.win == Some(self.at)
    }

    fn key(&self) -> u64 {
        self.at
    }

    fn steps(&self, out: &mut StepBuf<u8>) {
        if self.at < self.end {
            out.push(1);
        }
    }

    fn apply(&mut self, _: u8) {
        self.at += 1;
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

impl QuickPass for Line {
    fn quick(&self) -> Option<Self> {
        self.quick_end.map(|end| Self {
            end,
            ..self.clone()
        })
    }
}

/// Positions 0 to 4 for the quick search, 0 to 9 for the complete one.
const QUICK_POSITIONS: u64 = 5;
const ALL_POSITIONS: u64 = 10;
const AMPLE: u64 = 100;

fn line(win: Option<u64>) -> Line {
    Line {
        at: 0,
        end: ALL_POSITIONS - 1,
        quick_end: Some(QUICK_POSITIONS - 1),
        win,
    }
}

fn search(line: &Line, budget: u64, stop: &dyn Fn() -> bool) -> Searched {
    let hooks = Hooks {
        finish: &|_| None,
        stop,
    };
    run_quick_then_complete(line, budget, hooks)
}

fn never() -> bool {
    false
}

#[test]
fn a_win_of_the_quick_search_stands_without_a_second_search() {
    let searched = search(&line(Some(3)), AMPLE, &never);
    assert!(matches!(searched.outcome, Outcome::Won(moves) if moves.len() == 3));
    assert_eq!(searched.nodes, 4);
}

#[test]
fn an_exhausted_quick_search_is_followed_by_the_complete_one() {
    let searched = search(&line(Some(7)), AMPLE, &never);
    assert!(matches!(searched.outcome, Outcome::Won(moves) if moves.len() == 7));
    assert_eq!(searched.nodes, QUICK_POSITIONS + 8);
}

#[test]
fn a_loss_is_proved_only_by_the_complete_search() {
    let searched = search(&line(None), AMPLE, &never);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
    assert_eq!(searched.nodes, QUICK_POSITIONS + ALL_POSITIONS);
}

#[test]
fn a_position_without_a_quick_form_is_searched_once() {
    let line = Line {
        quick_end: None,
        ..line(None)
    };
    let searched = search(&line, AMPLE, &never);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
    assert_eq!(searched.nodes, ALL_POSITIONS);
}

/// Every budget below the cost of both searches: also one that ends inside the first, exactly
/// with it, or inside the second.
#[test]
fn both_searches_share_one_budget() {
    for budget in 1..QUICK_POSITIONS + ALL_POSITIONS {
        let searched = search(&line(None), budget, &never);
        assert!(matches!(searched.outcome, Outcome::OutOfBudget), "{budget}");
        assert_eq!(searched.nodes, budget);
    }
}

/// The budget counts the first position, so a search always has at least that one.
#[test]
fn a_budget_of_nothing_leaves_the_position_undecided() {
    let searched = search(&line(None), 0, &never);
    assert!(matches!(searched.outcome, Outcome::OutOfBudget));
    assert_eq!(searched.nodes, 1);
}

/// Searches a lost line with a signal that says stop at its question `last`, and checks that it is
/// not asked again; the positions searched until then.
fn nodes_when_stopped_at(last: u32) -> u64 {
    let asked = Cell::new(0);
    let stop = || {
        asked.set(asked.get() + 1);
        asked.get() >= last
    };
    let searched = search(&line(None), AMPLE, &stop);
    assert!(matches!(searched.outcome, Outcome::Stopped));
    assert_eq!(asked.get(), last);
    searched.nodes
}

#[test]
fn a_stop_in_the_quick_search_starts_no_second_one() {
    assert_eq!(nodes_when_stopped_at(1), 1);
}

#[test]
fn a_stop_between_the_two_searches_starts_no_second_one() {
    assert_eq!(nodes_when_stopped_at(2), QUICK_POSITIONS);
}

#[test]
fn a_stop_in_the_complete_search_ends_it_and_proves_nothing() {
    assert_eq!(nodes_when_stopped_at(3), QUICK_POSITIONS + 1);
}
