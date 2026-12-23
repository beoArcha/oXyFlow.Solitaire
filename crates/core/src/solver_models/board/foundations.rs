use super::Unplaced;
use crate::card::Suit;
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::face::{self, Face, NONE, RANKS, rank, suit};
use crate::solver_models::hash::PositionHash;
use crate::solver_models::packed::{Reader, Word};

pub(in crate::solver_models) const SUITS: usize = Suit::ALL.len();

/// One foundation per suit, built up from the ace, and the place the engine keeps each of them at:
/// an ace may start any empty foundation.
#[derive(Clone)]
pub(in crate::solver_models) struct Foundations {
    height: [u8; SUITS],
    slot: [u8; SUITS],
}

impl Foundations {
    pub(in crate::solver_models) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        let mut foundations = Self {
            height: [0; SUITS],
            slot: [NONE; SUITS],
        };
        for slot in 0..SUITS as u8 {
            let cards = face::cards_of(piles, PileRef::Foundation(slot));
            let Some(last) = cards.last() else {
                continue;
            };
            let own = usize::from(suit(face::face(last.card)));
            foundations.height[own] = u8::try_from(cards.len()).ok()?;
            foundations.slot[own] = slot;
        }
        Some(foundations)
    }

    pub(in crate::solver_models) fn accepts(&self, card: Face) -> bool {
        self.height[usize::from(suit(card))] == rank(card)
    }

    pub(in crate::solver_models) fn holds(&self, card: Face) -> bool {
        self.height[usize::from(suit(card))] > rank(card)
    }

    pub(in crate::solver_models) fn top(&self, suit: u8) -> Option<Face> {
        self.height[usize::from(suit)]
            .checked_sub(1)
            .map(|rank| suit * RANKS + rank)
    }

    /// The engine pile that takes `card`: the one of its suit, or the first empty one for an ace.
    pub(in crate::solver_models) fn pile_for(&self, card: Face) -> PileRef {
        PileRef::Foundation(self.slot_for(card))
    }

    fn slot_for(&self, card: Face) -> u8 {
        let own = usize::from(suit(card));
        if self.height[own] > 0 {
            return self.slot[own];
        }
        (0..SUITS as u8)
            .find(|&slot| (0..SUITS).all(|s| self.height[s] == 0 || self.slot[s] != slot))
            .unwrap_or(0)
    }

    pub(in crate::solver_models) fn place(&mut self, card: Face) {
        let own = usize::from(suit(card));
        self.slot[own] = self.slot_for(card);
        self.height[own] += 1;
    }

    pub(in crate::solver_models) fn lift(&mut self, suit: u8) {
        let height = &mut self.height[usize::from(suit)];
        *height = height.saturating_sub(1);
    }

    pub(in crate::solver_models) fn heights(&self) -> [u8; SUITS] {
        self.height
    }

    pub(in crate::solver_models) fn set_height(&mut self, suit: usize, height: u8) {
        self.height[suit] = height;
    }

    pub(in crate::solver_models) fn are_full(&self) -> bool {
        self.height == [RANKS; SUITS]
    }

    /// The heights only: where the engine keeps a foundation changes nothing.
    pub(in crate::solver_models) fn feed(&self, hash: &mut PositionHash) {
        hash.feed_bytes(&self.height);
    }

    #[inline]
    pub(in crate::solver_models) fn read_packed<W: Word>(
        &mut self,
        reader: &mut Reader<W>,
        unplaced: &mut Unplaced,
        bits: u32,
    ) -> Option<()> {
        for suit in 0..SUITS {
            let height = u8::try_from(reader.take(bits)).ok()?;
            let first = u8::try_from(suit).ok()? * RANKS;
            for card in first..first + height.min(RANKS) {
                unplaced.take(card)?;
            }
            if height > RANKS {
                return None;
            }
            self.set_height(suit, height);
        }
        Some(())
    }
}
