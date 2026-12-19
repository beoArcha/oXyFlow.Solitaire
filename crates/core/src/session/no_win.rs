//! Closed-circle search for the session hint: proves that no win is reachable from the current
//! position when every legal move stays inside a searched set with neither a win nor a move that
//! turns over a card the player has not seen.

use super::position::position_key;
use crate::game::Game;
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use std::collections::HashSet;

/// Maximum number of distinct positions the search may visit. Chosen from release timings of
/// `no_win_claims` over seeds 0..=19 of every variant: the measured worst answer is 24.3 ms,
/// under the 50 ms target with margin for slower machines. When a new position would exceed the
/// limit the search gives up as not proven.
pub(super) const NO_WIN_SEARCH_LIMIT: usize = 600;

struct Pending {
    game: Box<dyn Game>,
    unknown: usize,
}

/// Proves that no win is reachable when every legal move from `game` stays inside a searched set
/// without a win or a reveal. A starting position with no legal moves is left to `NoMove`, and a
/// won position is not this proof.
pub(super) fn no_win_possible(game: &dyn Game) -> bool {
    if game.is_won() || game.legal_moves().is_empty() {
        return false;
    }
    let root = game.fork();
    let piles = root.piles();
    let unknown = unknown_cards(&piles, stock_is_known(root.as_ref()));
    let mut visited = HashSet::new();
    visited.insert(position_key(&piles));
    let mut pending = vec![Pending {
        game: root,
        unknown,
    }];
    search(&mut pending, &mut visited)
}

fn search(pending: &mut Vec<Pending>, visited: &mut HashSet<u64>) -> bool {
    while let Some(node) = pending.pop() {
        for mv in node.game.legal_moves() {
            if !follow(node.game.as_ref(), mv, node.unknown, pending, visited) {
                return false;
            }
        }
    }
    true
}

fn follow(
    parent: &dyn Game,
    mv: Move,
    parent_unknown: usize,
    pending: &mut Vec<Pending>,
    visited: &mut HashSet<u64>,
) -> bool {
    let mut next = parent.fork();
    let Ok(()) = next.apply(mv) else {
        return false;
    };
    if next.is_won() {
        return false;
    }
    let piles = next.piles();
    let unknown = unknown_cards(&piles, stock_is_known(next.as_ref()));
    if unknown < parent_unknown {
        return false;
    }
    let key = position_key(&piles);
    if visited.contains(&key) {
        return true;
    }
    if visited.len() >= NO_WIN_SEARCH_LIMIT {
        return false;
    }
    visited.insert(key);
    pending.push(Pending {
        game: next,
        unknown,
    });
    true
}

fn unknown_cards(piles: &[PileSnapshot], stock_known: bool) -> usize {
    piles
        .iter()
        .map(|snapshot| unknown_in_pile(snapshot, stock_known))
        .sum()
}

fn unknown_in_pile(snapshot: &PileSnapshot, stock_known: bool) -> usize {
    if snapshot.pile == PileRef::Stock {
        if stock_known { 0 } else { snapshot.cards.len() }
    } else {
        snapshot.cards.iter().filter(|card| !card.face_up).count()
    }
}

fn stock_is_known(game: &dyn Game) -> bool {
    game.stock_status()
        .is_some_and(|status| status.recycles > 0)
}
