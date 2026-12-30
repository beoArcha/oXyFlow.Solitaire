//! The exhaustive search that judges the solver. It walks a [`Table`], which is the real engine or a
//! naive copy of the rules and never a solver model, forces no move and prunes none, so that a
//! mistake in a model cannot hide in both. Each family keeps its own tables and positions.

use super::engine::advanced;
use super::walk::walk_with;
use crate::game::{Game, GameOptions, Variant};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver::Verdict;
use crate::solver_models::search::{Model, Outcome};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::hash::Hash;

/// One position of a game under its full rules.
pub(in crate::solver_models) trait Table: Sized {
    /// Equal only for positions that can both be won or both be lost.
    type Key: Eq + Hash;

    fn is_won(&self) -> bool;
    /// The position after each legal move.
    fn successors(&self) -> impl Iterator<Item = Self>;
    /// The key and the number of cards left. The positions with the fewest are searched first,
    /// which only finds a win sooner.
    fn key_and_cards_left(&self) -> (Self::Key, usize);
}

/// Whether `start` can be won. `None` when more than `limit` positions would be needed.
pub(in crate::solver_models) fn can_win<T: Table>(start: T, limit: usize) -> Option<bool> {
    if start.is_won() {
        return Some(true);
    }
    let (key, left) = start.key_and_cards_left();
    let mut seen = HashSet::from([key]);
    let mut open = BinaryHeap::from([(Reverse(left), 0)]);
    let mut kept = vec![start];
    while let Some((_, at)) = open.pop() {
        let mut found = Vec::new();
        for next in kept[at].successors() {
            if next.is_won() {
                return Some(true);
            }
            let (key, left) = next.key_and_cards_left();
            if seen.insert(key) {
                open.push((Reverse(left), kept.len() + found.len()));
                found.push(next);
            }
        }
        kept.append(&mut found);
        if seen.len() > limit {
            return None;
        }
    }
    Some(false)
}

/// Along random playouts of `variant`: the moves of a naive table lead exactly where those of the
/// engine do. `read` makes the table from the piles of a game.
pub(in crate::solver_models) fn check_table_rules<T: Table>(
    variant: Variant,
    read: impl Fn(&[PileSnapshot]) -> T,
) {
    check_table_rules_with(variant, GameOptions::DEFAULT, read);
}

/// Like [`check_table_rules`], dealing with `options`.
pub(in crate::solver_models) fn check_table_rules_with<T: Table>(
    variant: Variant,
    options: GameOptions,
    read: impl Fn(&[PileSnapshot]) -> T,
) {
    let key = |table: T| table.key_and_cards_left().0;
    walk_with(variant, options, |game, seed, history| {
        let naive: HashSet<T::Key> = read(&game.piles()).successors().map(key).collect();
        let engine: HashSet<T::Key> = game
            .legal_moves()
            .into_iter()
            .map(|mv| key(read(&advanced(game, &[mv]).piles())))
            .collect();
        assert!(
            naive == engine,
            "{variant:?} {options:?} seed {seed} after {} moves",
            history.len()
        );
    });
}

/// The cards of one pile with a bit for the side that is up, the bottom card first.
type PileCode = Vec<u16>;

/// The piles that keep their place in order, then the cells, foundations and columns that are
/// interchangeable, each kind sorted on its own, and the recycles left.
type EngineKey = ([Vec<PileCode>; 4], Option<u32>);

impl Table for Box<dyn Game> {
    type Key = EngineKey;

    fn is_won(&self) -> bool {
        Game::is_won(self.as_ref())
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        let moves = self.legal_moves().into_iter();
        moves.map(|mv| advanced(self.as_ref(), &[mv]))
    }

    /// Cells, foundations and columns are interchangeable, except the columns of a Spider stock,
    /// which deals onto them in order.
    fn key_and_cards_left(&self) -> (EngineKey, usize) {
        let stock = self.stock_status();
        let columns_alike = !stock.is_some_and(|status| status.deals_left > Some(0));
        let mut kinds: [Vec<PileCode>; 4] = Default::default();
        let mut cards_left = 0;
        for pile in self.piles() {
            let kind = match pile.pile {
                PileRef::Cell(_) => 1,
                PileRef::Foundation(_) => 2,
                PileRef::Tableau(_) if columns_alike => 3,
                PileRef::Tableau(_) | PileRef::Stock | PileRef::Waste | PileRef::Pyramid { .. } => {
                    0
                }
            };
            if !matches!(pile.pile, PileRef::Foundation(_) | PileRef::Waste) {
                cards_left += pile.cards.len();
            }
            let cards = pile.cards.iter();
            kinds[kind].push(
                cards
                    .map(|c| c.card.id.0 << 1 | u16::from(c.face_up))
                    .collect(),
            );
        }
        for alike in kinds.iter_mut().skip(1) {
            alike.sort_unstable();
        }
        let recycles = stock.and_then(|status| status.recycles_left);
        ((kinds, recycles), cards_left)
    }
}

/// What the solver says about a position; `None` is "unknown", which claims nothing.
pub(in crate::solver_models) trait Claim {
    fn can_win(&self) -> Option<bool>;
}

impl Claim for Outcome {
    fn can_win(&self) -> Option<bool> {
        match self {
            Self::Won(_) => Some(true),
            Self::Exhausted(_) => Some(false),
            Self::OutOfBudget | Self::Stopped => None,
        }
    }
}

impl Claim for Verdict {
    fn can_win(&self) -> Option<bool> {
        match self {
            Self::Winnable { .. } => Some(true),
            Self::Unwinnable => Some(false),
            Self::Unknown => None,
        }
    }
}

/// The positions judged so far: how many the solver won, how many it proved lost, and how many its
/// dead test gave up.
#[derive(Debug, Default, Clone, Copy)]
pub(in crate::solver_models) struct Tally {
    pub(in crate::solver_models) won: u32,
    pub(in crate::solver_models) lost: u32,
    pub(in crate::solver_models) dead: u32,
}

impl Tally {
    /// Compares the claims of the solver about one position with `truth`, the answer of
    /// [`can_win`].
    #[track_caller]
    pub(in crate::solver_models) fn judge(
        &mut self,
        context: &str,
        truth: bool,
        is_dead: bool,
        claim: &impl Claim,
    ) {
        assert!(!(is_dead && truth), "{context}: a dead position can be won");
        self.dead += u32::from(is_dead);
        match claim.can_win() {
            Some(true) => {
                assert!(truth, "{context}: a lost position was called winnable");
                self.won += 1;
            }
            Some(false) => {
                assert!(!truth, "{context}: a win was called impossible");
                self.lost += 1;
            }
            None => {}
        }
    }

    /// [`Tally::judge`] for a position small enough that the search must decide it.
    #[track_caller]
    pub(in crate::solver_models) fn judge_model<M: Model>(
        &mut self,
        context: &str,
        truth: bool,
        position: &M,
        outcome: &Outcome,
    ) {
        assert!(outcome.can_win().is_some(), "{context}: too large");
        self.judge(context, truth, position.is_dead(), outcome);
    }

    pub(in crate::solver_models) fn add(&mut self, other: Self) {
        self.won += other.won;
        self.lost += other.lost;
        self.dead += other.dead;
    }

    /// Fails when a kind of position came up too rarely for the comparison to mean something.
    #[track_caller]
    pub(in crate::solver_models) fn assert_at_least(&self, least: Self, context: &str) {
        assert!(
            self.won >= least.won && self.lost >= least.lost && self.dead >= least.dead,
            "{context}: {self:?}, expected at least {least:?}"
        );
    }
}
