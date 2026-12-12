//! Beam search: every position of a level is expanded, and only the best `width` of each stratum
//! go on to the next level. Strata keep positions that differ in what is left to do (such as the
//! deals still in the stock) from crowding each other out. The steps come from
//! [`Model::ranked_steps`], which may leave some out, so giving up is always `OutOfBudget`.

use super::poll::Poll;
use super::step_buf::StepBuf;
use super::store::{NodeArena, StateCodec, Whole};
use super::{Finisher, Model, PrunedOutcome, PrunedSearched, solution};
use crate::moves::Move;
use crate::solver::hash::{Seen, seen_with_budget};

/// The width each stratum keeps, how many steps of a position are tried, and the key that puts a
/// position in its stratum.
pub(in crate::solver) struct BeamConfig<M: Model> {
    pub(in crate::solver) width: usize,
    pub(in crate::solver) children: usize,
    pub(in crate::solver) stratum: fn(&M) -> u32,
}

struct Candidate<C> {
    score: u32,
    stratum: u32,
    code: C,
    parent: u32,
    depth: u16,
    step: u16,
}

struct Beam<'a, M: Model, C: StateCodec<M>> {
    root: &'a M,
    prefix: &'a [Move],
    used: u64,
    limit: u64,
    config: BeamConfig<M>,
    finish: Finisher<'a>,
    poll: Poll<'a>,
    seen: Seen<M::Key>,
    arena: NodeArena<'a, M, C>,
    candidates: StepBuf<M::Step>,
}

/// Searches from `root` (settled and alive) with `used` positions already spent and `limit` as the
/// total, encoding stored positions with `codec` (or keeping whole positions when `None`).
pub(in crate::solver) fn search<M: Model, C: StateCodec<M>>(
    root: &M,
    prefix: &[Move],
    codec: Option<&C>,
    used: u64,
    limit: u64,
    config: BeamConfig<M>,
    finish: Finisher,
) -> PrunedSearched {
    match codec {
        Some(codec) => search_stored(root, prefix, codec, used, limit, config, finish),
        None => search_stored(root, prefix, &Whole, used, limit, config, finish),
    }
}

fn search_stored<M: Model, C: StateCodec<M>>(
    root: &M,
    prefix: &[Move],
    codec: &C,
    used: u64,
    limit: u64,
    config: BeamConfig<M>,
    finish: Finisher,
) -> PrunedSearched {
    let mut seen = seen_with_budget(limit.saturating_sub(used));
    seen.insert(root.key());
    let mut arena = NodeArena::new(codec);
    let Some(root_id) = arena.push_root(root) else {
        return PrunedSearched {
            outcome: PrunedOutcome::OutOfBudget,
            nodes: used,
        };
    };
    let mut search = Beam {
        root,
        prefix,
        used,
        limit,
        config,
        finish,
        poll: Poll::new(finish.stop),
        seen,
        arena,
        candidates: StepBuf::new(),
    };
    let mut beam = vec![root_id];
    while !beam.is_empty() {
        let mut next = Vec::new();
        for &id in &beam {
            if let Some(done) = search.expand(id, &mut next) {
                return done;
            }
        }
        next.sort_unstable_by_key(|candidate| (candidate.stratum, candidate.score));
        keep_best(&mut next, search.config.width);
        beam.clear();
        for candidate in next {
            let Some(id) = search.arena.push_encoded(
                candidate.code,
                candidate.parent,
                candidate.step,
                candidate.depth,
            ) else {
                return search.out_of_budget();
            };
            beam.push(id);
        }
    }
    search.out_of_budget()
}

impl<M: Model, C: StateCodec<M>> Beam<'_, M, C> {
    fn out_of_budget(&self) -> PrunedSearched {
        PrunedSearched {
            outcome: PrunedOutcome::OutOfBudget,
            nodes: self.used,
        }
    }

    fn expand(&mut self, id: u32, next: &mut Vec<Candidate<C::Code>>) -> Option<PrunedSearched> {
        let Some((parent, parent_depth)) = self.arena.restore(id) else {
            return Some(self.out_of_budget());
        };
        parent.ranked_steps(self.config.children, &mut self.candidates);
        for step in self.candidates.iter() {
            if self.poll.stopped() {
                return Some(PrunedSearched {
                    outcome: PrunedOutcome::Stopped,
                    nodes: self.used,
                });
            }
            let mut child = parent.clone();
            child.apply(step);
            if child.is_dead() || !self.seen.insert(child.key()) {
                continue;
            }
            if self.used >= self.limit {
                return Some(self.out_of_budget());
            }
            self.used += 1;
            if let Some(done) = self.finished(id, step, &child) {
                return Some(done);
            }
            let Some(depth) = parent_depth.checked_add(1) else {
                return Some(self.out_of_budget());
            };
            let Some(step_code) = M::pack_step(step) else {
                return Some(self.out_of_budget());
            };
            let Some(code) = self.arena.encode(&child) else {
                return Some(self.out_of_budget());
            };
            next.push(Candidate {
                score: child.score(),
                stratum: (self.config.stratum)(&child),
                code,
                parent: id,
                depth,
                step: step_code,
            });
        }
        None
    }

    fn finished(&self, parent: u32, step: M::Step, child: &M) -> Option<PrunedSearched> {
        if !child.is_won() && !child.may_finish() {
            return None;
        }
        let Some(mut path) = self.arena.path(parent) else {
            return Some(self.out_of_budget());
        };
        path.push(step);
        let moves = solution(self.root, self.prefix, &path, child, self.finish)?;
        Some(PrunedSearched {
            outcome: PrunedOutcome::Won(moves),
            nodes: self.used,
        })
    }
}

/// `candidates` must be sorted by stratum, then by score.
fn keep_best<C>(candidates: &mut Vec<Candidate<C>>, width: usize) {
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
