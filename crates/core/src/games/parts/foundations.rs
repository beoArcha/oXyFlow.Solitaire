//! Foundations built upward by suit from a shared base rank, wrapping from king round to ace
//! until each pile holds all thirteen ranks.

use crate::card::{Card, Rank};
use crate::games::{index_ref, snapshot};
use crate::pile::{PileRef, PileSnapshot};
use crate::rules;

/// `N` foundation piles sharing a starting `base` rank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BaseFoundations<const N: usize> {
    base: Rank,
    piles: [Vec<Card>; N],
}

impl<const N: usize> BaseFoundations<N> {
    /// Empty foundations starting at `base`.
    pub(crate) fn new(base: Rank) -> Self {
        Self {
            base,
            piles: std::array::from_fn(|_| Vec::new()),
        }
    }

    /// Foundations whose base rank is `first.rank`, with `first` already placed on foundation 0.
    pub(crate) fn with_first(first: Card) -> Self {
        let mut foundations = Self::new(first.rank);
        if let Some(slot) = foundations.piles.first_mut() {
            slot.push(first);
        }
        foundations
    }

    /// The rank that starts every foundation in this deal.
    #[cfg(test)]
    pub(crate) fn base(&self) -> Rank {
        self.base
    }

    /// Cards on foundation `index`, bottom to top.
    pub(crate) fn pile(&self, index: usize) -> Option<&[Card]> {
        self.piles.get(index).map(Vec::as_slice)
    }

    /// Mutable access to foundation `index`.
    pub(crate) fn pile_mut(&mut self, index: usize) -> Option<&mut Vec<Card>> {
        self.piles.get_mut(index)
    }

    /// Whether foundation `index` accepts `card`.
    pub(crate) fn accepts(&self, index: usize, card: Card) -> bool {
        self.pile(index)
            .is_some_and(|pile| rules::builds_foundation_up_from(pile, self.base, card))
    }

    /// Whether any foundation accepts `card`.
    pub(crate) fn any_accepts(&self, card: Card) -> bool {
        self.piles
            .iter()
            .any(|pile| rules::builds_foundation_up_from(pile, self.base, card))
    }

    /// Total number of cards across all foundations.
    pub(crate) fn total_cards(&self) -> usize {
        self.piles.iter().map(Vec::len).sum()
    }

    /// Snapshots of all foundations in index order.
    pub(crate) fn snapshots(&self) -> impl Iterator<Item = PileSnapshot> + '_ {
        self.piles
            .iter()
            .enumerate()
            .map(|(i, cards)| snapshot(PileRef::Foundation(index_ref(i)), &[], cards))
    }
}
