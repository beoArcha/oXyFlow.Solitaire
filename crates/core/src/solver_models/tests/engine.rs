//! A fork of a game of the real engine, so that a check tries a move without replaying the game
//! from its deal.

use crate::game::Game;
use crate::moves::Move;

/// A fork of `game` after `moves`, all of which must be legal.
#[track_caller]
pub(in crate::solver_models) fn advanced(game: &dyn Game, moves: &[Move]) -> Box<dyn Game> {
    let mut next = game.fork();
    for &mv in moves {
        next.apply(mv).unwrap();
    }
    next
}
