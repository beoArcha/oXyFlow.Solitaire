//! The stub solver: what it was asked and how it answers.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use crate::solver::{Answer, Proof, Query, Solver};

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
    /// Without it, every poll answers all pending queries; with it, only the released ones.
    pub held: bool,
    released: usize,
    pub cancels: u32,
}

impl StubState {
    /// Lets the next `count` pending queries be answered by the next poll (with `held`).
    pub fn release(&mut self, count: usize) {
        self.released += count;
    }

    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    fn verdict(&self, query: Query) -> Proof {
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
        state.submitted.push(query);
        state.pending.push_back(query);
    }

    fn cancel(&mut self) {
        let mut state = self.0.borrow_mut();
        state.pending.clear();
        state.cancels += 1;
    }

    fn poll(&mut self) -> Vec<Answer> {
        let mut state = self.0.borrow_mut();
        let count = if state.held {
            let count = state.released.min(state.pending.len());
            state.released -= count;
            count
        } else {
            state.pending.len()
        };
        let queries: Vec<Query> = state.pending.drain(..count).collect();
        queries
            .into_iter()
            .map(|query| Answer {
                id: query.id,
                proof: state.verdict(query),
            })
            .collect()
    }
}
