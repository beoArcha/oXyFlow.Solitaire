//! The stub solver: what it was asked and how it answers.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use oxysol_core::Move;
use oxysol_core::curated::Difficulty;

use crate::solver::{Answer, Lane, Proof, Query, Solver};

/// What the stub solver is told to do and what it was asked.
#[derive(Debug, Default)]
pub struct StubState {
    /// Every query ever submitted, in order.
    pub submitted: Vec<Query>,
    pending: VecDeque<Query>,
    /// The n-th submitted query (counting from 1) is proven winnable.
    pub accept_nth: Option<usize>,
    /// Verdicts by seed, which win over `accept_nth`.
    pub verdicts: HashMap<u64, Proof>,
    /// Winning lines returned by seed for deal queries.
    pub deal_moves: HashMap<u64, Vec<Move>>,
    /// Without it, every poll answers all pending queries; with it, only the released ones.
    pub held: bool,
    released: usize,
    pub cancels: u32,
    /// The lanes cancelled so far, in order.
    pub cancelled: Vec<Lane>,
    /// The verdict for every query of a position in play; without it they are unknown.
    pub position_proof: Option<Proof>,
    /// Winning line returned for position queries when `position_proof` is winnable.
    pub position_moves: Option<Vec<Move>>,
    /// The level of every win of a deal.
    pub deal_level: Option<Difficulty>,
    /// The level of every win from a position in play.
    pub position_level: Option<Difficulty>,
    late: Vec<Answer>,
}

impl StubState {
    /// Lets the next `count` pending queries be answered by the next poll (with `held`).
    pub fn release(&mut self, count: usize) {
        self.released += count;
    }

    /// An answer the next poll returns whatever was cancelled, as a worker that was already busy
    /// with the query does.
    pub fn deliver(&mut self, answer: Answer) {
        self.late.push(answer);
    }

    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    fn verdict(&self, query: &Query) -> Proof {
        if query.lane() == Lane::Position {
            return self.position_proof.unwrap_or(Proof::Unknown);
        }
        if let Some(proof) = self.verdicts.get(&query.seed) {
            return *proof;
        }
        let number = self
            .submitted
            .iter()
            .position(|sent| sent.id == query.id)
            .map(|index| index + 1);
        if number.is_some() && number == self.accept_nth {
            Proof::Winnable
        } else {
            Proof::Unknown
        }
    }
}

/// Solver double driven by [`StubState`].
pub struct StubSolver(pub Rc<RefCell<StubState>>);

impl Solver for StubSolver {
    fn submit(&mut self, query: Query) {
        let mut state = self.0.borrow_mut();
        state.submitted.push(query.clone());
        state.pending.push_back(query);
    }

    fn cancel(&mut self, lane: Lane) {
        let mut state = self.0.borrow_mut();
        state.pending.retain(|query| query.lane() != lane);
        state.cancels += 1;
        state.cancelled.push(lane);
    }

    fn poll(&mut self) -> Vec<Answer> {
        let mut state = self.0.borrow_mut();
        let late = std::mem::take(&mut state.late);
        let count = if state.held {
            let count = state.released.min(state.pending.len());
            state.released -= count;
            count
        } else {
            state.pending.len()
        };
        let queries: Vec<Query> = state.pending.drain(..count).collect();
        let answered = queries.into_iter().map(|query| {
            let proof = state.verdict(&query);
            let moves = if proof == Proof::Winnable {
                if query.lane() == Lane::Position {
                    state.position_moves.clone().unwrap_or_default()
                } else {
                    state
                        .deal_moves
                        .get(&query.seed)
                        .cloned()
                        .unwrap_or_default()
                }
            } else {
                Vec::new()
            };
            let level = match query.lane() {
                Lane::Deals => state.deal_level,
                Lane::Position => state.position_level,
            };
            Answer {
                proof,
                moves,
                level,
                ..Answer::unknown(query.id)
            }
        });
        late.into_iter().chain(answered).collect()
    }
}
