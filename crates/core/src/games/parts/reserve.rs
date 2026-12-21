//! A face-up reserve stack from which only the top card can leave and onto which no card may be
//! placed.

use crate::card::Card;
use crate::games::{snapshot, top_card};
use crate::pile::{PileRef, PileSnapshot};

/// A reserve pile, cards stored bottom to top with the top card playable.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Reserve {
    cards: Vec<Card>,
}

impl Reserve {
    /// Creates a reserve holding `cards`, bottom to top.
    pub(crate) fn new(cards: Vec<Card>) -> Self {
        Self { cards }
    }

    /// All cards currently in the reserve, bottom to top.
    #[cfg(test)]
    pub(crate) fn cards(&self) -> &[Card] {
        &self.cards
    }

    /// The playable top card as a one-card slice, or empty when the reserve is spent.
    pub(crate) fn top(&self) -> &[Card] {
        top_card(&self.cards)
    }

    /// Mutable access to the underlying card vector for transfers out of the reserve.
    pub(crate) fn cards_mut(&mut self) -> &mut Vec<Card> {
        &mut self.cards
    }

    /// Removes and returns the top card of the reserve.
    pub(crate) fn pop(&mut self) -> Option<Card> {
        self.cards.pop()
    }

    /// Number of cards remaining in the reserve.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.cards.len()
    }

    /// Whether the reserve has no cards left.
    pub(crate) fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    /// Read-only snapshot of this reserve at `pile`, all cards face up.
    pub(crate) fn snapshot(&self, pile: PileRef) -> PileSnapshot {
        snapshot(pile, &[], &self.cards)
    }
}
