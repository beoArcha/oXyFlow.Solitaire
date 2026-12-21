//! Fixed count of face-up fan piles dealt in equal groups (with a shorter final fan when the
//! deck does not divide evenly). Reusable by fan solitaires such as La Belle Lucie, Shamrock and
//! Cruel.

use crate::card::Card;
use crate::games::{index_ref, snapshot, top_card};
use crate::pile::{PileRef, PileSnapshot};

/// `N` face-up fans mapped to `PileRef::Tableau(0..N)`, cards stored bottom to top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Fans<const N: usize> {
    piles: [Vec<Card>; N],
}

impl<const N: usize> Fans<N> {
    /// Deals `cards` consecutively into fans of up to `group_size` cards each, leaving any
    /// remaining fans empty.
    pub(crate) fn deal_chunked(cards: Vec<Card>, group_size: usize) -> Self {
        let mut piles: [Vec<Card>; N] = std::array::from_fn(|_| Vec::new());
        let size = group_size.max(1);
        let mut iter = cards.into_iter();
        for pile in &mut piles {
            pile.extend(iter.by_ref().take(size));
            if pile.is_empty() {
                break;
            }
        }
        Self { piles }
    }

    /// Creates fans from an explicit array of piles (bottom to top).
    #[cfg(test)]
    pub(crate) fn from_piles(piles: [Vec<Card>; N]) -> Self {
        Self { piles }
    }

    /// Cards in fan `index`, bottom to top.
    pub(crate) fn fan(&self, index: usize) -> Option<&[Card]> {
        self.piles.get(index).map(Vec::as_slice)
    }

    /// Mutable access to fan `index`.
    pub(crate) fn fan_mut(&mut self, index: usize) -> Option<&mut Vec<Card>> {
        self.piles.get_mut(index)
    }

    /// Playable top card of fan `index` as a one-card slice, or empty.
    pub(crate) fn top(&self, index: usize) -> Option<&[Card]> {
        self.piles.get(index).map(|cards| top_card(cards))
    }

    /// Removes and returns the card at `card_index` (from the bottom) of fan `index`.
    pub(crate) fn take_card(&mut self, index: usize, card_index: usize) -> Option<Card> {
        let pile = self.piles.get_mut(index)?;
        (card_index < pile.len()).then(|| pile.remove(card_index))
    }

    /// Gathers all remaining cards in fan order, each fan bottom to top, emptying the fans.
    pub(crate) fn gather(&mut self) -> Vec<Card> {
        let mut cards = Vec::with_capacity(self.total_cards());
        for pile in &mut self.piles {
            cards.append(pile);
        }
        cards
    }

    /// Total number of cards across all fans.
    pub(crate) fn total_cards(&self) -> usize {
        self.piles.iter().map(Vec::len).sum()
    }

    /// Snapshots of all fans in index order, every card face up.
    pub(crate) fn snapshots(&self) -> impl Iterator<Item = PileSnapshot> + '_ {
        self.piles
            .iter()
            .enumerate()
            .map(|(i, cards)| snapshot(PileRef::Tableau(index_ref(i)), &[], cards))
    }
}
