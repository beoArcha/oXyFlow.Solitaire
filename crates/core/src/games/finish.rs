//! Shared machinery of the forced-win detection ([`crate::Game::forced_finish`]). Every sequence a
//! game returns is first replayed here on a clone through the game's own `apply`, so a bug in a
//! finishing rule can only produce `None`, never an illegal or insufficient suggestion.

use crate::game::Game;
use crate::moves::Move;
use crate::pile::PileRef;

/// The longest finishing sequence accepted; far above what any game needs (at most 104 cards).
const MAX_FINISH_MOVES: usize = 256;

/// Positions a [`bounded_finish_dfs`] may visit before it gives up.
pub(crate) const NODE_BUDGET: u32 = 5_000;

/// Builds a finishing sequence step by step: `next` proposes a move for the simulated position
/// until it is won. `None` when `game` is already won, when `next` has no move (the greedy rule
/// is stuck), when a proposed move is rejected, or when the sequence exceeds the bound.
pub(crate) fn greedy_finish<G: Game + Clone>(
    game: &G,
    next: impl Fn(&G) -> Option<Move>,
) -> Option<Vec<Move>> {
    if game.is_won() {
        return None;
    }
    let mut simulated = game.clone();
    let mut moves = Vec::new();
    while !simulated.is_won() {
        if moves.len() >= MAX_FINISH_MOVES {
            return None;
        }
        let mv = next(&simulated)?;
        simulated.apply(mv).ok()?;
        moves.push(mv);
    }
    Some(moves)
}

/// A depth-first search that tries the candidates of `next_moves` in order and returns the first
/// winning sequence, or `None` when the search finds none within `node_budget` candidates. Each
/// candidate is tried on a clone through the game's own `apply`, so a rejected proposal is skipped
/// instead of ending the search, and the sequence found is replayed by [`verified_finish`]: an
/// already won game gives `None`. The search remembers no visited positions; the budget bounds the
/// work instead.
pub(crate) fn bounded_finish_dfs<G: Game + Clone>(
    game: &G,
    node_budget: u32,
    next_moves: impl Fn(&G) -> Vec<Move>,
) -> Option<Vec<Move>> {
    let mut budget = node_budget;
    let mut path = Vec::new();
    if !descend(game, &mut budget, &mut path, &next_moves) {
        return None;
    }
    verified_finish(game, path)
}

/// The recursive half of [`bounded_finish_dfs`]: extends `path` into the first winning sequence and
/// answers whether one was found.
fn descend<G: Game + Clone>(
    game: &G,
    budget: &mut u32,
    path: &mut Vec<Move>,
    next_moves: &impl Fn(&G) -> Vec<Move>,
) -> bool {
    if game.is_won() {
        return true;
    }
    for mv in next_moves(game) {
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        let mut next = game.clone();
        if next.apply(mv).is_err() {
            continue;
        }
        path.push(mv);
        if descend(&next, budget, path, next_moves) {
            return true;
        }
        path.pop();
    }
    false
}

/// `moves` itself when it applies cleanly to a clone of `game` and the last move wins; otherwise
/// `None`. An already won game and an empty sequence give `None`.
pub(crate) fn verified_finish<G: Game + Clone>(game: &G, moves: Vec<Move>) -> Option<Vec<Move>> {
    if game.is_won() || moves.is_empty() || moves.len() > MAX_FINISH_MOVES {
        return None;
    }
    let mut simulated = game.clone();
    for &mv in &moves {
        simulated.apply(mv).ok()?;
    }
    simulated.is_won().then_some(moves)
}

/// The first move in `moves` that puts a card onto a foundation.
pub(crate) fn first_to_foundation(moves: &[Move]) -> Option<Move> {
    moves.iter().copied().find(|mv| {
        matches!(
            mv,
            Move::Transfer {
                to: PileRef::Foundation(_),
                ..
            }
        )
    })
}
