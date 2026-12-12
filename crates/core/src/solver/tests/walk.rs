//! Checks of a solver model against the real engine along random playouts.

use super::naive::{Naive, NaiveRules};
use crate::game::{Game, Variant, deal};
use crate::moves::Move;
use crate::rng::SplitMix64;
use crate::solver::search::{Finisher, Model, StepBuf};
use std::collections::HashSet;

const SEEDS: u64 = 25;
const STEPS: usize = 140;
const STEPS_CHECKED: usize = 10;

/// Plays random legal moves on `SEEDS` deals and calls `check` with the game, the seed and the
/// moves played so far before each move.
pub(in crate::solver) fn walk(variant: Variant, mut check: impl FnMut(&dyn Game, u64, &[Move])) {
    for seed in 0..SEEDS {
        let mut game = deal(variant, seed);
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

pub(in crate::solver) fn same_moves(model: Vec<Move>, engine: Vec<Move>, context: &str) {
    let model: HashSet<Move> = model.into_iter().collect();
    let engine: HashSet<Move> = engine.into_iter().collect();
    assert_eq!(model, engine, "{context}");
}

/// A search without the engine's finishing moves and never stopped.
pub(in crate::solver) const NO_FINISH: Finisher<'static> = Finisher {
    finish: &|_| None,
    stop: &|| false,
};

/// Along random playouts of `variant`: every step of the model round-trips through
/// [`Model::pack_step`]/[`Model::unpack_step`], gives the same state via hot [`Model::apply`] and
/// cold [`Model::replay`], and the replayed moves are legal on the engine and lead to the position
/// the model computed.
pub(in crate::solver) fn check_steps<M: Model>(
    variant: Variant,
    make: impl Fn(&dyn Game) -> Option<M>,
) where
    M::Step: std::fmt::Debug + Eq,
{
    walk(variant, |game, seed, history| {
        let position = make(game).unwrap();
        let mut steps = StepBuf::new();
        position.steps(&mut steps);
        for step in steps.iter().take(STEPS_CHECKED) {
            let code = M::pack_step(step).unwrap_or_else(|| {
                panic!("{variant:?} seed {seed}: step {step:?} did not pack into u16")
            });
            assert_eq!(
                M::unpack_step(code),
                Some(step),
                "{variant:?} seed {seed}: step {step:?} failed u16 round-trip"
            );
            let mut hot = position.clone();
            hot.apply(step);
            let mut child = position.clone();
            let mut moves = Vec::new();
            child.replay(step, &mut moves);
            assert!(
                hot.key() == child.key()
                    && hot.is_won() == child.is_won()
                    && hot.is_dead() == child.is_dead()
                    && hot.score() == child.score()
                    && hot.may_finish() == child.may_finish(),
                "{variant:?} seed {seed} after {} moves: apply diverged from replay",
                history.len()
            );
            let mut fresh = deal(variant, seed);
            for &mv in history.iter().chain(&moves) {
                fresh.apply(mv).unwrap();
            }
            assert_eq!(child.is_won(), fresh.is_won(), "{variant:?} seed {seed}");
            assert!(
                child.key() == make(fresh.as_ref()).unwrap().key(),
                "{variant:?} seed {seed} after {} moves",
                history.len()
            );
        }
    });
}

/// Along random playouts of `variant`: the naive search has exactly the moves of the engine.
pub(in crate::solver) fn check_naive_rules(variant: Variant, rules: NaiveRules) {
    walk(variant, |game, seed, history| {
        let naive: HashSet<Naive> = Naive::from_piles(&game.piles())
            .successors(rules)
            .into_iter()
            .collect();
        let engine: HashSet<Naive> = game
            .legal_moves()
            .into_iter()
            .map(|mv| {
                let mut next = deal(variant, seed);
                for &played in history.iter().chain(std::iter::once::<&Move>(&mv)) {
                    next.apply(played).unwrap();
                }
                Naive::from_piles(&next.piles())
            })
            .collect();
        assert!(naive == engine, "{variant:?} seed {seed}");
    });
}
