//! Random playouts of the real engine, and what several checks along them share.

use crate::game::{Game, GameOptions, Variant, deal_with};
use crate::moves::Move;
use crate::rng::SplitMix64;
use crate::solver_models::search::Hooks;
use std::collections::HashSet;
use std::fmt::{Debug, Display};
use std::hash::Hash;

const SEEDS: u64 = 25;
const STEPS: usize = 140;

/// Plays random legal moves on `SEEDS` deals and calls `check` with the game, the seed and the
/// moves played so far before each move.
pub(in crate::solver_models) fn walk(variant: Variant, check: impl FnMut(&dyn Game, u64, &[Move])) {
    walk_with(variant, GameOptions::DEFAULT, check);
}

/// Like [`walk`], dealing with `options`.
pub(in crate::solver_models) fn walk_with(
    variant: Variant,
    options: GameOptions,
    mut check: impl FnMut(&dyn Game, u64, &[Move]),
) {
    for seed in 0..SEEDS {
        let mut game = deal_with(variant, seed, options);
        let mut history = Vec::new();
        let mut rng = SplitMix64::new(seed);
        for _ in 0..STEPS {
            check(game.as_ref(), seed, &history);
            let moves = game.legal_moves();
            let bound = u64::try_from(moves.len()).unwrap();
            let Some(&mv) = moves.get(usize::try_from(rng.below(bound)).unwrap()) else {
                break;
            };
            game.apply(mv).unwrap();
            history.push(mv);
        }
    }
}

/// Fails when one of the two sides has a move that the other does not have.
#[track_caller]
pub(in crate::solver_models) fn same_moves<M: Eq + Hash + Debug>(
    model: Vec<M>,
    engine: Vec<M>,
    context: &dyn Display,
) {
    let model: HashSet<M> = model.into_iter().collect();
    let engine: HashSet<M> = engine.into_iter().collect();
    let missing: Vec<&M> = engine.difference(&model).collect();
    let extra: Vec<&M> = model.difference(&engine).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "{context}: the model misses {missing:?} and adds {extra:?}"
    );
}

/// A search without the engine's finishing moves and never stopped.
pub(in crate::solver_models) const NO_HOOKS: Hooks<'static> = Hooks {
    finish: &|_| None,
    stop: &|| false,
};
