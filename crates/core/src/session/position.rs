//! Position keys: a hash of the table that tells two positions of one game apart, so the session
//! can recognise a hint that would return to a position the game already had, plus a
//! platform-independent hash of the visible state for deterministic hint sampling.

use super::stock_memory::StockMemory;
use crate::card::Card;
use crate::game::{GameOptions, StockPasses, StockStatus, Variant};
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::{MIX_GAMMA, mix64};
use crate::rules::{RANKS, suit_index};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// The key of a position: the piles, their card ids and which cards are face up. Keys are derived
/// from the game and never saved, so a key means something only within one session.
pub(crate) fn position_key(piles: &[PileSnapshot]) -> u64 {
    let mut hasher = DefaultHasher::new();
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

/// Deterministic 64-bit seed derived solely from the visible table, options, stock counters, and
/// remembered stock slots — never from hidden cards, card ids, or the deal seed.
pub(super) fn visible_seed(
    variant: Variant,
    options: GameOptions,
    piles: &[PileSnapshot],
    stock_status: Option<StockStatus>,
    memory: &StockMemory,
) -> u64 {
    let mut hash = MIX_GAMMA;
    for &byte in variant.rules().key().as_bytes() {
        feed(&mut hash, u64::from(byte));
    }
    feed_options(&mut hash, options.for_variant(variant));
    feed_stock_status(&mut hash, stock_status);
    feed_piles(&mut hash, piles);
    let mut slots: Vec<(usize, u8)> = memory
        .stock_slots()
        .map(|(index, card)| (index, face_of(card)))
        .collect();
    slots.sort_unstable();
    feed(
        &mut hash,
        u64::try_from(slots.len()).unwrap_or(ABSENT_FIELD),
    );
    for (index, face) in slots {
        feed(&mut hash, u64::try_from(index).unwrap_or(ABSENT_FIELD));
        feed(&mut hash, u64::from(face));
    }
    hash
}

fn feed(hash: &mut u64, value: u64) {
    *hash = mix64(*hash ^ value.wrapping_add(MIX_GAMMA));
}

fn feed_options(hash: &mut u64, options: GameOptions) {
    let passes = match options.klondike_passes {
        StockPasses::Unlimited => 0,
        StockPasses::Three => 1,
        StockPasses::One => 2,
    };
    let flags = u64::from(options.klondike_any_empty)
        | (u64::from(options.spider_deal_empty) << 1)
        | (u64::from(options.golf_wrap) << 2)
        | (u64::from(options.golf_king_stops) << 3)
        | (u64::from(options.tripeaks_no_wrap) << 4);
    feed(hash, passes);
    feed(hash, flags);
    feed(
        hash,
        u64::try_from(options.freecell_cells.count()).unwrap_or(0),
    );
}

fn feed_stock_status(hash: &mut u64, status: Option<StockStatus>) {
    let Some(status) = status else {
        feed(hash, 0);
        return;
    };
    feed(hash, 1);
    feed(hash, u64::from(status.recycles));
    feed(hash, status.recycles_left.map_or(ABSENT_FIELD, u64::from));
    feed(hash, status.deals_left.map_or(ABSENT_FIELD, u64::from));
}

fn feed_piles(hash: &mut u64, piles: &[PileSnapshot]) {
    feed(hash, u64::try_from(piles.len()).unwrap_or(ABSENT_FIELD));
    for snapshot in piles {
        feed_pile_ref(hash, snapshot.pile);
        feed(
            hash,
            u64::try_from(snapshot.cards.len()).unwrap_or(ABSENT_FIELD),
        );
        for tc in &snapshot.cards {
            feed(hash, u64::from(tc.face_up));
            if tc.face_up {
                feed(hash, u64::from(face_of(tc.card)));
            }
        }
    }
}

/// Hash value standing for an absent or unrepresentable field.
const ABSENT_FIELD: u64 = u64::MAX;

/// Bits per index field of a hashed pile reference; the pile kind tag sits above both indexes.
const PILE_INDEX_BITS: u32 = 8;
const PILE_TAG_SHIFT: u32 = PILE_INDEX_BITS * 2;

fn feed_pile_ref(hash: &mut u64, pile: PileRef) {
    let (tag, a, b) = match pile {
        PileRef::Stock => (0, 0, 0),
        PileRef::Waste => (1, 0, 0),
        PileRef::Foundation(i) => (2, u64::from(i), 0),
        PileRef::Tableau(i) => (3, u64::from(i), 0),
        PileRef::Cell(i) => (4, u64::from(i), 0),
        PileRef::Pyramid { row, index } => (5, u64::from(row), u64::from(index)),
    };
    feed(hash, (tag << PILE_TAG_SHIFT) | (a << PILE_INDEX_BITS) | b);
}

fn face_of(card: Card) -> u8 {
    suit_index(card.suit) * RANKS + card.rank.index()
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
