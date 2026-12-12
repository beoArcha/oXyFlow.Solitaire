//! Beam search: every position of a level is expanded, and only the best `width` of each stratum
//! go on to the next level. Strata keep positions that differ in what is left to do (such as the
//! deals still in the stock) from crowding each other out. The steps come from
//! [`Model::ranked_steps`], which may leave some out, so giving up is always `OutOfBudget`.

use super::poll::Poll;
use super::step_buf::StepBuf;
use super::{Finisher, Model, PrunedOutcome, PrunedSearched, path_to, solution};
use crate::moves::Move;
use crate::solver::hash::{Seen, seen_with_budget};

/// The width each stratum keeps, how many steps of a position are tried, and the key that puts a
/// position in its stratum.
pub(in crate::solver) struct BeamConfig<M: Model> {
    pub(in crate::solver) width: usize,
    pub(in crate::solver) children: usize,
    pub(in crate::solver) stratum: fn(&M) -> u32,
}

struct BeamItem<M: Model> {
    state: M,
    history_id: usize,
}

struct HistoryEntry<S> {
    parent: usize,
    step: Option<S>,
}

struct Candidate<M: Model> {
    score: u32,
    stratum: u32,
    state: M,
    parent: usize,
    step: M::Step,
}

struct Beam<'a, M: Model> {
    root: &'a M,
    prefix: &'a [Move],
    used: u64,
    limit: u64,
    config: BeamConfig<M>,
    finish: Finisher<'a>,
    poll: Poll<'a>,
    seen: Seen<M::Key>,
    history: Vec<HistoryEntry<M::Step>>,
    candidates: StepBuf<M::Step>,
    sink: Vec<Move>,
}

/// Searches from `root` (settled and alive) with `used` positions already spent and `limit` as the
/// total.
pub(in crate::solver) fn search<M: Model>(
    root: &M,
    prefix: &[Move],
    used: u64,
    limit: u64,
    config: BeamConfig<M>,
    finish: Finisher,
) -> PrunedSearched {
    let mut seen = seen_with_budget(limit.saturating_sub(used));
    seen.insert(root.key());
    let mut search = Beam {
        root,
        prefix,
        used,
        limit,
        config,
        finish,
        poll: Poll::new(finish.stop),
        seen,
        history: vec![HistoryEntry {
            parent: 0,
            step: None,
        }],
        candidates: StepBuf::new(),
        sink: Vec::new(),
    };
    let mut beam = vec![BeamItem {
        state: root.clone(),
        history_id: 0,
    }];
    while !beam.is_empty() {
        let mut next = Vec::new();
        for item in &beam {
            if let Some(done) = search.expand(item, &mut next) {
                return done;
            }
        }
        next.sort_unstable_by_key(|candidate| (candidate.stratum, candidate.score));
        keep_best(&mut next, search.config.width);
        beam.clear();
        for candidate in next {
            let history_id = search.history.len();
            search.history.push(HistoryEntry {
                parent: candidate.parent,
                step: Some(candidate.step),
            });
            beam.push(BeamItem {
                state: candidate.state,
                history_id,
            });
        }
    }
    PrunedSearched {
        outcome: PrunedOutcome::OutOfBudget,
        nodes: search.used,
    }
}

impl<M: Model> Beam<'_, M> {
    fn expand(
        &mut self,
        item: &BeamItem<M>,
        next: &mut Vec<Candidate<M>>,
    ) -> Option<PrunedSearched> {
        item.state
            .ranked_steps(self.config.children, &mut self.candidates);
        for step in self.candidates.iter() {
            if self.poll.stopped() {
                return Some(PrunedSearched {
                    outcome: PrunedOutcome::Stopped,
                    nodes: self.used,
                });
            }
            let mut child = item.state.clone();
            self.sink.clear();
            child.apply(step, &mut self.sink);
            if child.is_dead() || !self.seen.insert(child.key()) {
                continue;
            }
            if self.used >= self.limit {
                return Some(PrunedSearched {
                    outcome: PrunedOutcome::OutOfBudget,
                    nodes: self.used,
                });
            }
            self.used += 1;
            if let Some(done) = self.finished(item.history_id, step, &child) {
                return Some(done);
            }
            next.push(Candidate {
                score: child.score(),
                stratum: (self.config.stratum)(&child),
                state: child,
                parent: item.history_id,
                step,
            });
        }
        None
    }

    fn finished(&self, parent: usize, step: M::Step, child: &M) -> Option<PrunedSearched> {
        if !child.is_won() && !child.may_finish() {
            return None;
        }
        let mut path = path_to(parent, |at| {
            self.history.get(at).map(|entry| (entry.parent, entry.step))
        });
        path.push(step);
        let moves = solution(self.root, self.prefix, &path, child, self.finish)?;
        Some(PrunedSearched {
            outcome: PrunedOutcome::Won(moves),
            nodes: self.used,
        })
    }
}

/// `candidates` must be sorted by stratum, then by score.
fn keep_best<M: Model>(candidates: &mut Vec<Candidate<M>>, width: usize) {
    let mut stratum = None;
    let mut taken = 0usize;
    candidates.retain(|candidate| {
        if stratum != Some(candidate.stratum) {
            stratum = Some(candidate.stratum);
            taken = 0;
        }
        taken += 1;
        taken <= width
    });
}
