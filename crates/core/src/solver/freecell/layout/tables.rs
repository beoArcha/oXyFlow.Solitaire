//! Compile-time lookup tables and prefix helpers for the FreeCell packed layout.

use super::super::position::{COLUMN_CAPACITY, DECK, MAX_COLUMNS, Position, SUITS};
use crate::rules::BuildRule;
use crate::solver::face::{Face, NONE, RANKS, fits, rank};

pub(super) const MAX_PREFIX: usize = 15;
pub(super) const FIRST_BASE: u64 = MAX_PREFIX as u64 + 1;
/// The first card of the second pair of suits (clubs, diamonds | hearts, spades): each pair has
/// one suit of each color, so the pair tells the two alternating parents of a card apart.
pub(super) const FIRST_OF_SECOND_PAIR: Face = 2 * RANKS;
/// The lowest rank that can stay in a built run or act as an emptied-column base: the two.
pub(super) const LOWEST_CHILD: u8 = 1;

const BLACK: [u8; 2] = [0, 3];
const RED: [u8; 2] = [1, 2];
const NON_ACE_RANKS: u8 = RANKS - LOWEST_CHILD;
const NON_ACE_COUNT: usize = SUITS * NON_ACE_RANKS as usize;
const HEAD_BYTES: usize = 8;

#[derive(Clone, Copy)]
pub(super) struct ChildPair {
    pub(super) first: Face,
    pub(super) first_bit: u8,
    pub(super) second: Face,
    pub(super) second_bit: u8,
}

pub(super) const NON_ACE_CODE: [u8; DECK as usize] = make_non_ace_code();
pub(super) const NON_ACE_FACE: [Face; NON_ACE_COUNT] = make_non_ace_face();
pub(super) const CHILDREN: [ChildPair; DECK as usize] = make_children();

const fn make_non_ace_code() -> [u8; DECK as usize] {
    let mut table = [0; DECK as usize];
    let mut card = 0;
    while card < DECK {
        let card_rank = card % RANKS;
        if card_rank >= LOWEST_CHILD {
            table[card as usize] =
                FIRST_BASE as u8 + (card / RANKS) * NON_ACE_RANKS + (card_rank - LOWEST_CHILD);
        }
        card += 1;
    }
    table
}

const fn make_non_ace_face() -> [Face; NON_ACE_COUNT] {
    let mut table = [NONE; NON_ACE_COUNT];
    let mut index = 0;
    while index < NON_ACE_COUNT {
        let card_suit = index as u8 / NON_ACE_RANKS;
        let card_rank = index as u8 % NON_ACE_RANKS + LOWEST_CHILD;
        table[index] = card_suit * RANKS + card_rank;
        index += 1;
    }
    table
}

const fn make_children() -> [ChildPair; DECK as usize] {
    let empty = ChildPair {
        first: NONE,
        first_bit: 0,
        second: NONE,
        second_bit: 0,
    };
    let mut table = [empty; DECK as usize];
    let mut parent = 0;
    while parent < DECK {
        let parent_rank = parent % RANKS;
        if parent_rank > LOWEST_CHILD {
            let child_rank = parent_rank - 1;
            let parent_suit = parent / RANKS;
            let suits = if parent_suit == 1 || parent_suit == 2 {
                BLACK
            } else {
                RED
            };
            let row = (child_rank - LOWEST_CHILD) * SUITS as u8;
            table[parent as usize] = ChildPair {
                first: suits[0] * RANKS + child_rank,
                first_bit: row + suits[0],
                second: suits[1] * RANKS + child_rank,
                second_bit: row + suits[1],
            };
        }
        parent += 1;
    }
    table
}

#[inline]
pub(super) fn fits_tail(upper: Face, lower: Face) -> bool {
    CHILDREN
        .get(usize::from(upper))
        .is_some_and(|pair| pair.first != NONE && (lower == pair.first || lower == pair.second))
}

#[inline]
pub(super) fn fits_tail_for(same_suit: bool, upper: Face, lower: Face) -> bool {
    if same_suit {
        upper < DECK
            && lower < DECK
            && rank(lower) >= LOWEST_CHILD
            && fits(BuildRule::DownSameSuit, upper, lower)
    } else {
        fits_tail(upper, lower)
    }
}

#[inline]
pub(super) fn child_of_same_suit(parent: Face, unplaced: u64) -> Option<Face> {
    if parent >= DECK || rank(parent) <= LOWEST_CHILD {
        return None;
    }
    let child = parent - 1;
    ((unplaced >> child) & 1 != 0).then_some(child)
}

#[inline]
pub(super) fn non_ace_code(card: Face) -> Option<u64> {
    let code = *NON_ACE_CODE.get(usize::from(card))?;
    (code != 0).then_some(u64::from(code))
}

#[inline]
pub(super) fn child_of(parent: Face, parents: u64, unplaced: u64) -> Option<Face> {
    let pair = *CHILDREN.get(usize::from(parent))?;
    if pair.first == NONE {
        return None;
    }
    let want = u64::from(parent >= FIRST_OF_SECOND_PAIR);
    if (unplaced >> pair.first) & 1 != 0 && (parents >> pair.first_bit) & 1 == want {
        return Some(pair.first);
    }
    if (unplaced >> pair.second) & 1 != 0 && (parents >> pair.second_bit) & 1 == want {
        return Some(pair.second);
    }
    None
}

#[inline]
pub(super) fn col_head_u64(col: &[Face; COLUMN_CAPACITY]) -> u64 {
    u64::from_le_bytes([
        col[0], col[1], col[2], col[3], col[4], col[5], col[6], col[7],
    ])
}

#[inline]
pub(super) fn prefix_len(
    col: &[Face; COLUMN_CAPACITY],
    len: usize,
    root: &[Face; COLUMN_CAPACITY],
    root_len: usize,
    root_head: u64,
    same_suit: bool,
) -> usize {
    let limit = len.min(root_len);
    let diff = col_head_u64(col) ^ root_head;
    let first_diff = (diff.trailing_zeros() / 8) as usize;
    let mut prefix = first_diff.min(limit);
    if first_diff == HEAD_BYTES && limit > HEAD_BYTES {
        prefix += col[HEAD_BYTES..limit]
            .iter()
            .zip(&root[HEAD_BYTES..limit])
            .take_while(|(a, b)| a == b)
            .count();
        while prefix > MAX_PREFIX && fits_tail_for(same_suit, col[prefix - 2], col[prefix - 1]) {
            prefix -= 1;
        }
    }
    prefix
}

pub(super) fn build_prefix_masks(root: &Position) -> Option<[[u64; MAX_PREFIX + 1]; MAX_COLUMNS]> {
    let mut masks = [[0; MAX_PREFIX + 1]; MAX_COLUMNS];
    for (column, row) in masks[..root.column_count].iter_mut().enumerate() {
        let mut mask = 0_u64;
        let root_cards = root.columns.cards(column);
        for (step, &card) in root_cards[..root_cards.len().min(MAX_PREFIX)]
            .iter()
            .enumerate()
        {
            if card >= DECK {
                return None;
            }
            mask |= 1_u64 << card;
            row[step + 1] = mask;
        }
    }
    Some(masks)
}
