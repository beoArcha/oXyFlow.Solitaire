//! Deterministic sampling of unknown cards from the player's visible state and stock memory,
//! plus vote tallying across sampled worlds.

use super::stock_memory::StockMemory;
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::{SuitCount, Variant};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::rules::{RANKS, suit_index};

const SUITS: usize = 4;
const FACE_COUNT: usize = SUITS * (RANKS as usize);
const SPIDER_ONE_COPIES: u8 = 8;
const SPIDER_TWO_COPIES: u8 = 4;
const SPIDER_FOUR_COPIES: u8 = 2;

pub(super) struct UnknownPool {
    base_piles: Vec<PileSnapshot>,
    unknown_slots: Vec<(usize, usize)>,
    cards: Vec<Card>,
}

impl UnknownPool {
    pub(super) fn build(
        variant: Variant,
        piles: &[PileSnapshot],
        memory: &StockMemory,
    ) -> Option<Self> {
        let mut counts = deck_counts(variant);
        let mut base_piles = piles.to_vec();
        let mut unknown_slots = Vec::new();
        for (pile_idx, snapshot) in base_piles.iter_mut().enumerate() {
            let is_stock = snapshot.pile == PileRef::Stock;
            for (card_idx, tc) in snapshot.cards.iter_mut().enumerate() {
                if tc.face_up {
                    take_face(&mut counts, tc.card)?;
                } else if let Some(card) = is_stock.then(|| memory.stock_card(card_idx)).flatten() {
                    tc.card = card;
                    take_face(&mut counts, card)?;
                } else {
                    unknown_slots.push((pile_idx, card_idx));
                }
            }
        }
        let cards = expand_counts(&counts);
        (cards.len() == unknown_slots.len()).then_some(Self {
            base_piles,
            unknown_slots,
            cards,
        })
    }

    pub(super) fn world_template(&self) -> Vec<PileSnapshot> {
        self.base_piles.clone()
    }

    pub(super) fn fill_world(
        &self,
        rng: &mut SplitMix64,
        shuffled: &mut Vec<Card>,
        world: &mut [PileSnapshot],
    ) {
        shuffled.clone_from(&self.cards);
        rng.shuffle(shuffled);
        for (&(pile_idx, card_idx), &card) in self.unknown_slots.iter().zip(shuffled.iter()) {
            world[pile_idx].cards[card_idx].card = card;
        }
    }
}

pub(super) fn tally_vote(votes: &mut Vec<(Move, usize)>, mv: Move) {
    if let Some((_, count)) = votes.iter_mut().find(|(candidate, _)| *candidate == mv) {
        *count += 1;
    } else {
        votes.push((mv, 1));
    }
}

pub(super) fn plurality_winner(votes: &[(Move, usize)]) -> Option<Move> {
    let best = votes.iter().map(|&(_, count)| count).max()?;
    let mut winners = votes.iter().filter(|&&(_, count)| count == best);
    let &(winner, _) = winners.next()?;
    winners.next().is_none().then_some(winner)
}

fn deck_counts(variant: Variant) -> [u8; FACE_COUNT] {
    if let Variant::Spider(suits) = variant {
        return match suits {
            SuitCount::One => spider_counts(&[Suit::Spades], SPIDER_ONE_COPIES),
            SuitCount::Two => spider_counts(&[Suit::Spades, Suit::Hearts], SPIDER_TWO_COPIES),
            SuitCount::Four => spider_counts(&Suit::ALL, SPIDER_FOUR_COPIES),
        };
    }
    [1; FACE_COUNT]
}

fn spider_counts(suits: &[Suit], copies: u8) -> [u8; FACE_COUNT] {
    let mut counts = [0; FACE_COUNT];
    for &suit in suits {
        let base = usize::from(suit_index(suit)) * usize::from(RANKS);
        counts[base..base + usize::from(RANKS)].fill(copies);
    }
    counts
}

fn take_face(counts: &mut [u8; FACE_COUNT], card: Card) -> Option<()> {
    let face =
        usize::from(suit_index(card.suit)) * usize::from(RANKS) + usize::from(card.rank.index());
    let slot = counts.get_mut(face)?;
    *slot = slot.checked_sub(1)?;
    Some(())
}

fn expand_counts(counts: &[u8; FACE_COUNT]) -> Vec<Card> {
    let mut cards = Vec::new();
    for (face, &count) in counts.iter().enumerate() {
        let suit = Suit::ALL[face / usize::from(RANKS)];
        let rank = Rank::ALL[face % usize::from(RANKS)];
        let card = Card {
            id: CardId(0),
            suit,
            rank,
        };
        cards.extend(std::iter::repeat_n(card, usize::from(count)));
    }
    cards
}
