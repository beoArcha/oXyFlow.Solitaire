//! Weighted best-first search: the open position with the lowest `g_weight * depth + score` is
//! expanded next, the newest first among equals. Every generated position stays in memory, so the
//! limit bounds the memory too. The steps come from [`Model::ranked_steps`], which may leave some
//! out, so giving up is always `OutOfBudget`, never `Exhausted`.

use super::{Finisher, Model, Outcome, Searched, path_to, solution};
use crate::solver::hash::seen_with_budget;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// How much one level of depth weighs against the model's estimate, and how many steps of a
/// position are tried.
#[derive(Clone, Copy)]
pub(in crate::solver) struct WeightedConfig {
    pub(in crate::solver) g_weight: u32,
    pub(in crate::solver) children: usize,
}

struct Node<M: Model> {
    state: M,
    parent: usize,
    step: Option<M::Step>,
    depth: u32,
}

type Open = BinaryHeap<Reverse<(u32, Reverse<usize>)>>;

/// Searches from `root` with `used` positions already spent and `limit` as the total.
pub(in crate::solver) fn search<M: Model>(
    root: &M,
    used: u64,
    limit: u64,
    config: WeightedConfig,
    finish: Finisher,
) -> Searched {
    let mut used = used;
    let mut seen = seen_with_budget(limit.saturating_sub(used));
    seen.insert(root.key());
    let mut nodes = vec![Node {
        state: root.clone(),
        parent: 0,
        step: None,
        depth: 0,
    }];
    let mut open = Open::new();
    open.push(Reverse((root.score(), Reverse(0))));
    let mut sink = Vec::new();
    let mut candidates = Vec::new();
    while let Some(Reverse((_, Reverse(id)))) = open.pop() {
        let Some(parent_depth) = nodes.get(id).map(|node| node.depth) else {
            continue;
        };
        let parent = nodes[id].state.clone();
        parent.ranked_steps(config.children, &mut candidates);
        for &(_, step) in &candidates {
            let mut child = parent.clone();
            sink.clear();
            child.apply(step, &mut sink);
            if child.is_dead() || !seen.insert(child.key()) {
                continue;
            }
            if used >= limit {
                return Searched {
                    outcome: Outcome::OutOfBudget,
                    nodes: used,
                };
            }
            used += 1;
            if child.is_won() || child.may_finish() {
                let mut path = path_to(id, |at| nodes.get(at).map(|node| (node.parent, node.step)));
                path.push(step);
                if let Some(moves) = solution(root, &[], &path, &child, finish) {
                    return Searched {
                        outcome: Outcome::Won(moves),
                        nodes: used,
                    };
                }
            }
            let child_depth = parent_depth + 1;
            let priority = child_depth
                .saturating_mul(config.g_weight)
                .saturating_add(child.score());
            open.push(Reverse((priority, Reverse(nodes.len()))));
            nodes.push(Node {
                state: child,
                parent: id,
                step: Some(step),
                depth: child_depth,
            });
        }
    }
    Searched {
        outcome: Outcome::OutOfBudget,
        nodes: used,
    }
}
