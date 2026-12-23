//! The contract of a [`StateCodec`]. The layouts are private to their families, so each family runs
//! these checks on its own layout and adds the positions that reach the limits of its fields. The
//! check bits are a check of their own ([`CodecContract::refuses_flipped_bits`]), because a codec
//! may have none.

use super::super::walk::{NO_HOOKS, walk};
use crate::game::Game;
use crate::game::Variant;
use crate::moves::Move;
use crate::rng::SplitMix64;
use crate::solver_models::search::{
    Model, Outcome, Searched, StateCodec, StepBuf, run_best_first_whole, run_stored,
};
use std::cell::Cell;
use std::mem::discriminant;

/// How often a walk takes the position it is in as the root of a new codec.
const STEPS_PER_ROOT: usize = 20;
/// More calls than any search here makes.
const NEVER: u32 = u32::MAX;

/// A walk along the model: at most `steps` steps, each picked among the `choices` best ones.
#[derive(Clone, Copy)]
pub(in crate::solver_models) struct Picks {
    pub(in crate::solver_models) steps: usize,
    pub(in crate::solver_models) choices: usize,
}

/// When a [`Faulty`] codec fails, and how: it damages the code it restores after each of `restores`
/// good ones, and loses the position it should keep after each of `keeps` good ones.
pub(in crate::solver_models) struct Faults<'a, Code> {
    pub(in crate::solver_models) damage: fn(&Code) -> Code,
    pub(in crate::solver_models) restores: &'a [u32],
    pub(in crate::solver_models) keeps: &'a [u32],
}

/// The checks of the codec that `codec_of` makes for a root. `same` compares every pile in its
/// place, which [`Model::key`] does not.
pub(in crate::solver_models) struct CodecContract<M, F> {
    pub(in crate::solver_models) codec_of: F,
    pub(in crate::solver_models) same: fn(&M, &M) -> bool,
}

impl<M: Model, C: StateCodec<M>, F: Fn(&M) -> Option<C>> CodecContract<M, F> {
    #[track_caller]
    pub(in crate::solver_models) fn assert_comes_back(&self, codec: &C, position: &M) {
        let code = codec.encode(position).unwrap();
        assert!((self.same)(&codec.decode(&code).unwrap(), position));
    }

    /// Every position of a walk from `root` comes back from the codec of `root` and from that of a
    /// position on the way. `observe` sees the position before and after each step.
    pub(in crate::solver_models) fn check_walk(
        &self,
        root: &M,
        seed: u64,
        picks: Picks,
        mut observe: impl FnMut(&M, &M),
    ) {
        let mut rng = SplitMix64::new(seed);
        let from_root = (self.codec_of)(root).unwrap();
        let mut from_middle = (self.codec_of)(root).unwrap();
        let mut position = root.clone();
        let mut steps = StepBuf::new();
        for played in 1..=picks.steps {
            steps.clear();
            position.steps(&mut steps);
            let choices = u64::try_from(steps.len().min(picks.choices)).unwrap();
            let Some(step) = steps.get(usize::try_from(rng.below(choices)).unwrap()) else {
                break;
            };
            let before = position.clone();
            position.apply(step);
            observe(&before, &position);
            self.assert_comes_back(&from_root, &position);
            self.assert_comes_back(&from_middle, &position);
            if played % STEPS_PER_ROOT == 0 {
                from_middle = (self.codec_of)(&position).unwrap();
            }
        }
    }

    /// Every position of random games has a codec, and every step from there comes back from it.
    pub(in crate::solver_models) fn check_random_games(
        &self,
        variant: Variant,
        root_of: impl Fn(&dyn Game) -> M,
    ) {
        walk(variant, |game, _, _| {
            let root = root_of(game);
            let codec = (self.codec_of)(&root).unwrap();
            let mut steps = StepBuf::new();
            root.steps(&mut steps);
            for step in steps.iter() {
                let mut child = root.clone();
                child.apply(step);
                self.assert_comes_back(&codec, &child);
            }
        });
    }

    /// No single flipped bit of the code of `position` is taken for a position.
    pub(in crate::solver_models) fn refuses_flipped_bits(
        &self,
        codec: &C,
        position: &M,
        bits: u32,
        flip: fn(C::Code, u32) -> C::Code,
    ) {
        for bit in 0..bits {
            let flipped = flip(codec.encode(position).unwrap(), bit);
            assert!(codec.decode(&flipped).is_none(), "bit {bit}");
        }
    }

    /// `search` from `root`, which decides it with a codec that works, ends without a proof and
    /// without a win as soon as the codec fails.
    pub(in crate::solver_models) fn check_faults(
        &self,
        root: &M,
        faults: &Faults<C::Code>,
        search: impl Fn(&Faulty<C, C::Code>) -> Searched,
    ) {
        let with_fault = |restores_left, keeps_left| {
            search(&Faulty {
                codec: (self.codec_of)(root).unwrap(),
                damage: faults.damage,
                restores_left: Cell::new(restores_left),
                keeps_left: Cell::new(keeps_left),
            })
        };
        let sound = with_fault(NEVER, NEVER);
        assert!(matches!(
            sound.outcome,
            Outcome::Won(_) | Outcome::Exhausted(_)
        ));
        for &restores in faults.restores {
            let searched = with_fault(restores, NEVER);
            assert!(matches!(searched.outcome, Outcome::OutOfBudget));
            assert!(searched.nodes <= sound.nodes, "{restores} restored");
        }
        for &keeps in faults.keeps {
            let searched = with_fault(NEVER, keeps);
            assert!(matches!(searched.outcome, Outcome::OutOfBudget));
            let nodes = u64::from(keeps).max(1);
            assert_eq!(searched.nodes.max(1), nodes, "{keeps} kept");
        }
    }

    /// The best-first search with this codec and the one with whole positions are the same search.
    /// Returns how it ended. Every position the codec keeps is checked on the way.
    #[track_caller]
    pub(in crate::solver_models) fn assert_same_best_first(
        &self,
        root: &M,
        budget: u64,
        context: &str,
    ) -> Searched {
        let whole = run_best_first_whole(root, budget, NO_HOOKS);
        let checking = |root: &M| Checking::of((self.codec_of)(root), self.same);
        assert!(checking(root).is_some(), "{context}: no codec");
        let packed = run_stored(root, checking, budget, NO_HOOKS);
        assert_same_search(&packed, &whole, context);
        packed
    }
}

/// The same verdict, winning moves and number of positions.
#[track_caller]
pub(in crate::solver_models) fn assert_same_search(
    packed: &Searched,
    whole: &Searched,
    context: &str,
) {
    fn won_moves(searched: &Searched) -> Option<&[Move]> {
        match &searched.outcome {
            Outcome::Won(moves) => Some(moves),
            Outcome::Exhausted(_) | Outcome::OutOfBudget | Outcome::Stopped => None,
        }
    }
    assert_eq!(packed.nodes, whole.nodes, "{context}");
    assert_eq!(won_moves(packed), won_moves(whole), "{context}");
    let (packed, whole) = (discriminant(&packed.outcome), discriminant(&whole.outcome));
    assert_eq!(packed, whole, "{context}");
}

/// Asserts that every position its codec keeps comes back unchanged.
pub(in crate::solver_models) struct Checking<M, C> {
    codec: C,
    same: fn(&M, &M) -> bool,
}

impl<M, C> Checking<M, C> {
    pub(in crate::solver_models) fn of(codec: Option<C>, same: fn(&M, &M) -> bool) -> Option<Self> {
        codec.map(|codec| Self { codec, same })
    }
}

impl<M, C: StateCodec<M>> StateCodec<M> for Checking<M, C> {
    type Code = C::Code;

    fn encode(&self, position: &M) -> Option<C::Code> {
        let code = self.codec.encode(position)?;
        assert!((self.same)(&self.codec.decode(&code)?, position));
        Some(code)
    }

    fn decode(&self, code: &C::Code) -> Option<M> {
        self.codec.decode(code)
    }
}

/// A codec that fails once, see [`Faults`].
pub(in crate::solver_models) struct Faulty<C, Code> {
    codec: C,
    damage: fn(&Code) -> Code,
    restores_left: Cell<u32>,
    keeps_left: Cell<u32>,
}

fn is_the_last(left: &Cell<u32>) -> bool {
    let before = left.get();
    left.set(before.wrapping_sub(1));
    before == 0
}

impl<M, C: StateCodec<M>> StateCodec<M> for &Faulty<C, C::Code> {
    type Code = C::Code;

    fn encode(&self, position: &M) -> Option<C::Code> {
        if is_the_last(&self.keeps_left) {
            return None;
        }
        self.codec.encode(position)
    }

    fn decode(&self, code: &C::Code) -> Option<M> {
        if is_the_last(&self.restores_left) {
            return self.codec.decode(&(self.damage)(code));
        }
        self.codec.decode(code)
    }
}
