//! Position keys: a hash of the table that tells two positions of one game apart, so the session
//! can recognise a hint that would return to a position the game already had (T-85).

use crate::pile::PileSnapshot;
use std::hash::{Hash, Hasher};

/// The FNV-1a offset basis and prime: the key must be the same in every run of a build, unlike the
/// randomly seeded keys of a [`std::collections::HashMap`].
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// The key of a position: the piles, their card ids and which cards are face up. Keys are derived
/// from the game and never saved, so a key means something only within one session.
pub(super) fn position_key(piles: &[PileSnapshot]) -> u64 {
    let mut hasher = FnvHasher::default();
    for snapshot in piles {
        snapshot.pile.hash(&mut hasher);
        snapshot.cards.len().hash(&mut hasher);
        for card in &snapshot.cards {
            card.card.id.hash(&mut hasher);
            card.face_up.hash(&mut hasher);
        }
    }
    hasher.finish()
}

struct FnvHasher(u64);

impl Default for FnvHasher {
    fn default() -> Self {
        Self(FNV_OFFSET_BASIS)
    }
}

impl Hasher for FnvHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(FNV_PRIME);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::{Card, CardId, Rank, Suit};
    use crate::pile::{PileRef, TableCard};

    fn piles(ids: &[u16], face_up: bool) -> Vec<PileSnapshot> {
        let cards = ids
            .iter()
            .map(|&id| TableCard {
                card: Card {
                    id: CardId(id),
                    suit: Suit::Spades,
                    rank: Rank::Ace,
                },
                face_up,
            })
            .collect();
        vec![PileSnapshot {
            pile: PileRef::Tableau(0),
            cards,
        }]
    }

    #[test]
    fn the_same_piles_give_the_same_key() {
        assert_eq!(
            position_key(&piles(&[1, 2], true)),
            position_key(&piles(&[1, 2], true))
        );
    }

    #[test]
    fn a_different_card_or_side_gives_a_different_key() {
        let base = position_key(&piles(&[1, 2], true));
        assert_ne!(base, position_key(&piles(&[1, 3], true)));
        assert_ne!(base, position_key(&piles(&[1, 2], false)));
        assert_ne!(base, position_key(&piles(&[2, 1], true)));
        assert_ne!(base, position_key(&piles(&[1], true)));
    }

    #[test]
    fn the_pile_a_card_rests_on_counts() {
        let on_tableau = piles(&[4], true);
        let on_foundation = vec![PileSnapshot {
            pile: PileRef::Foundation(0),
            cards: on_tableau[0].cards.clone(),
        }];
        assert_ne!(position_key(&on_tableau), position_key(&on_foundation));
    }
}
