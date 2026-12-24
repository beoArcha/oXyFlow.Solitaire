//! A solver that works until the test answers for it, under the contract of the solver port as the
//! solver of the binary keeps it: one query at a time in each lane, answered in the order they
//! were asked; a cancelled lane forgets its queries and the answers nobody read. One race stays: a
//! worker that has just finished a query can hand its answer in after that query was cancelled.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use oxysol_core::curated::Difficulty;
use oxysol_core::{Move, Session};

use oxysol_tui::{Answer, Lane, Proof, Query, Solver};

/// What the solver found out about a query.
#[derive(Debug, Clone)]
pub(crate) enum Finding {
    /// The moves from the position asked about to a won game, and the level of that win.
    Win(Vec<Move>, Option<Difficulty>),
    NoWin,
    Unknown,
}

#[derive(Default)]
struct LaneState {
    /// The query the lane works on, then the ones that wait behind it.
    queries: VecDeque<Query>,
    unread: Vec<Answer>,
    /// The query the lane worked on when it was cancelled last.
    overtaken: Option<Query>,
}

#[derive(Default)]
struct Desk {
    deals: LaneState,
    position: LaneState,
    asked: usize,
}

impl Desk {
    fn lane(&mut self, lane: Lane) -> &mut LaneState {
        match lane {
            Lane::Deals => &mut self.deals,
            Lane::Position => &mut self.position,
        }
    }
}

/// The test's side of the solver: it sees what was asked and hands in the answers, which the
/// application reads at its next input or tick.
#[derive(Clone, Default)]
pub(crate) struct SolverDesk(Rc<RefCell<Desk>>);

impl SolverDesk {
    /// How many queries were asked so far.
    pub(crate) fn asked(&self) -> usize {
        self.0.borrow().asked
    }

    /// The query `lane` works on.
    pub(crate) fn running(&self, lane: Lane) -> Option<Query> {
        self.0.borrow_mut().lane(lane).queries.front().cloned()
    }

    /// Answers the query `lane` works on.
    pub(crate) fn answer(&self, lane: Lane, finding: Finding) {
        let mut desk = self.0.borrow_mut();
        let state = desk.lane(lane);
        let query = state
            .queries
            .pop_front()
            .expect("the lane works on a query");
        state.unread.push(answer_to(&query, finding));
    }

    /// Hands in the answer to the query that `lane` worked on when it was cancelled.
    pub(crate) fn answer_too_late(&self, lane: Lane, finding: Finding) {
        let mut desk = self.0.borrow_mut();
        let state = desk.lane(lane);
        let query = state.overtaken.take().expect("a query was cancelled");
        state.unread.push(answer_to(&query, finding));
    }
}

fn answer_to(query: &Query, finding: Finding) -> Answer {
    let (proof, moves, level) = match finding {
        Finding::Win(moves, level) => (Proof::Winnable, moves, level),
        Finding::NoWin => (Proof::Unwinnable, Vec::new(), None),
        Finding::Unknown => (Proof::Unknown, Vec::new(), None),
    };
    assert_eq!(wins(query, &moves), proof == Proof::Winnable, "{query:?}");
    Answer {
        proof,
        moves,
        level,
        ..Answer::unknown(query.id)
    }
}

fn wins(query: &Query, moves: &[Move]) -> bool {
    let mut session = Session::with_options(query.variant, query.seed, query.options);
    for mv in query.played.iter().chain(moves) {
        assert_eq!(session.apply(*mv), Ok(()), "{query:?}: {mv:?}");
    }
    session.game().is_won()
}

impl Solver for SolverDesk {
    fn submit(&mut self, query: Query) {
        let mut desk = self.0.borrow_mut();
        desk.asked += 1;
        desk.lane(query.lane()).queries.push_back(query);
    }

    fn cancel(&mut self, lane: Lane) {
        let mut desk = self.0.borrow_mut();
        let state = desk.lane(lane);
        state.overtaken = state.queries.pop_front();
        state.queries.clear();
        state.unread.clear();
    }

    fn poll(&mut self) -> Vec<Answer> {
        let mut desk = self.0.borrow_mut();
        let mut answers = std::mem::take(&mut desk.deals.unread);
        answers.append(&mut desk.position.unread);
        answers
    }
}
