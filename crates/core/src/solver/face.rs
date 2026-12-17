//! Compact card faces for the solver models: `suit * 13 + rank` with the suit in the order of
//! [`Suit::ALL`] and the rank from 0 (ace) to 12 (king). The solver never needs card ids.

use crate::card::Card;
use crate::pile::{PileRef, PileSnapshot, TableCard};
pub(super) use crate::rules::RANKS;
use crate::rules::{BuildRule, fits_by_rule, is_red_suit, suit_index};

pub(super) type Face = u8;

pub(super) const KING: u8 = 12;
pub(super) const NONE: Face = u8::MAX;

pub(super) fn face(card: Card) -> Face {
    suit_index(card.suit) * RANKS + card.rank.index()
}

pub(super) fn suit(face: Face) -> u8 {
    face / RANKS
}

pub(super) fn rank(face: Face) -> u8 {
    face % RANKS
}

pub(super) fn is_red(face: Face) -> bool {
    is_red_suit(suit(face))
}

/// Whether `lower` may be built onto `upper` under `rule`.
#[inline]
pub(super) fn fits(rule: BuildRule, upper: Face, lower: Face) -> bool {
    fits_by_rule(rule, suit(upper), rank(upper), suit(lower), rank(lower))
}

/// `lower` may be built onto `upper`: one rank below and the opposite color.
#[inline]
pub(super) fn fits_alternating(upper: Face, lower: Face) -> bool {
    fits(BuildRule::DownAlternating, upper, lower)
}

/// The cards of the pile `pile`, or an empty slice when the snapshot has no such pile.
pub(super) fn cards_of(piles: &[PileSnapshot], pile: PileRef) -> &[TableCard] {
    piles
        .iter()
        .find(|snapshot| snapshot.pile == pile)
        .map_or(&[], |snapshot| snapshot.cards.as_slice())
}

/// Copies the faces of `cards` to the start of `target` and returns how many there are, or `None`
/// when they do not fit.
pub(super) fn fill<const N: usize>(target: &mut [Face; N], cards: &[TableCard]) -> Option<u8> {
    if cards.len() > N {
        return None;
    }
    for (slot, table_card) in target.iter_mut().zip(cards) {
        *slot = face(table_card.card);
    }
    u8::try_from(cards.len()).ok()
}

/// The number of face-down cards at the bottom of a pile listed bottom to top.
pub(super) fn hidden_count(cards: &[TableCard]) -> Option<u8> {
    u8::try_from(cards.iter().take_while(|card| !card.face_up).count()).ok()
}

#[inline]
fn is_group_start(rank_bits: u16, rank: u8, adjacent: &impl Fn(u8, u8) -> bool) -> bool {
    let present = rank_bits & (1 << rank) != 0;
    let continues = rank > 0 && rank_bits & (1 << (rank - 1)) != 0 && adjacent(rank - 1, rank);
    present && !continues
}

#[inline]
fn has_wrap_bridge(rank_bits: u16, adjacent: &impl Fn(u8, u8) -> bool) -> bool {
    rank_bits & 1 != 0 && rank_bits & (1 << KING) != 0 && adjacent(0, KING)
}

/// Number of contiguous rank groups in `rank_bits` (bit `r` set when rank `r` is present), using
/// `adjacent` to tell whether neighboring ranks belong to the same group.
#[inline]
pub(super) fn rank_groups(rank_bits: u16, adjacent: impl Fn(u8, u8) -> bool) -> usize {
    let groups = (0..RANKS)
        .filter(|&r| is_group_start(rank_bits, r, &adjacent))
        .count();
    let wraps = has_wrap_bridge(rank_bits, &adjacent);
    groups - usize::from(wraps && groups > 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::{CardId, Rank, Suit};
    use crate::rules::{RankWrap, rank_plays_onto};

    fn card(suit: Suit, rank: Rank) -> Card {
        Card {
            id: CardId(0),
            suit,
            rank,
        }
    }

    fn remove_component(remaining: &mut u16, start: u8, adjacent: fn(u8, u8) -> bool) {
        let mut stack = vec![start];
        *remaining &= !(1 << start);
        while let Some(node) = stack.pop() {
            for other in 0..RANKS {
                if *remaining & (1 << other) != 0 && adjacent(node, other) {
                    *remaining &= !(1 << other);
                    stack.push(other);
                }
            }
        }
    }

    fn graph_components(rank_bits: u16, adjacent: fn(u8, u8) -> bool) -> usize {
        let mut remaining = rank_bits & ((1 << RANKS) - 1);
        let mut components = 0;
        while remaining != 0 {
            components += 1;
            let start = u8::try_from(remaining.trailing_zeros()).unwrap();
            remove_component(&mut remaining, start, adjacent);
        }
        components
    }

    #[test]
    fn faces_round_trip_suit_and_rank() {
        let queen = face(card(Suit::Hearts, Rank::Queen));
        assert_eq!((suit(queen), rank(queen)), (2, 11));
        assert!(is_red(queen));
        assert!(!is_red(face(card(Suit::Spades, Rank::Ace))));
    }

    #[test]
    fn alternating_needs_rank_and_color() {
        let black_seven = face(card(Suit::Spades, Rank::Seven));
        let red_six = face(card(Suit::Hearts, Rank::Six));
        let black_six = face(card(Suit::Clubs, Rank::Six));
        assert!(fits_alternating(black_seven, red_six));
        assert!(!fits_alternating(black_seven, black_six));
        assert!(!fits_alternating(red_six, black_seven));
    }

    #[test]
    fn rank_groups_matches_graph_components_for_every_mask() {
        let golf_adj = |a, b| rank_plays_onto(a, b, RankWrap::NoWrap);
        let tripeaks_adj = |a, b| rank_plays_onto(a, b, RankWrap::Wrap);
        for mask in 0u16..(1 << RANKS) {
            assert_eq!(
                rank_groups(mask, golf_adj),
                graph_components(mask, golf_adj),
                "golf mask {mask:#06x}"
            );
            assert_eq!(
                rank_groups(mask, tripeaks_adj),
                graph_components(mask, tripeaks_adj),
                "tripeaks mask {mask:#06x}"
            );
        }
    }
}
