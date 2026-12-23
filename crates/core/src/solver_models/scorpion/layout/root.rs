//! Root-table construction and collected-suit decoding for packed Scorpion-family layouts.

use super::super::position::{MAX_RESERVES, Position};
use super::{DECK, MAX_HIDDEN, SUITS_BITS, Word};
use crate::rules::EmptyColumn;
use crate::solver_models::board::{SUITS, Unplaced};
use crate::solver_models::face::{Face, NONE, RANKS};
use crate::solver_models::packed::Reader;

pub(super) fn matches_shape<
    const ACTIVE_COLUMNS: usize,
    const HAS_STOCK: bool,
    const HAS_RESERVES: bool,
    const ANY_EMPTY: bool,
>(
    root: &Position,
) -> bool {
    let empty_matches = matches!(root.empty_column(), EmptyColumn::Any) == ANY_EMPTY;
    let stock_matches = root.rules().has_stock() == HAS_STOCK;
    let reserve_matches = (root.reserve_count == MAX_RESERVES) == HAS_RESERVES;
    let hidden_fits = (0..ACTIVE_COLUMNS).all(|column| root.columns.hidden(column) <= MAX_HIDDEN);
    empty_matches
        && stock_matches
        && reserve_matches
        && root.active_columns == ACTIVE_COLUMNS
        && hidden_fits
}

pub(super) fn collect_column_links(
    root: &Position,
    active_columns: usize,
) -> Option<([Face; DECK], [Face; DECK])> {
    let mut below = [NONE; DECK];
    let mut above = [NONE; DECK];
    for column in 0..active_columns {
        for pair in root.columns.cards(column).windows(2) {
            let (under, over) = (usize::from(pair[0]), usize::from(pair[1]));
            if under >= DECK || over >= DECK {
                return None;
            }
            below[over] = pair[0];
            above[under] = pair[1];
        }
    }
    Some((below, above))
}

pub(super) fn stock_card_mask(root: &Position) -> Option<u64> {
    let mut mask = 0_u64;
    for &card in &root.stock[..usize::from(root.stock_len)] {
        if usize::from(card) >= DECK {
            return None;
        }
        mask |= 1_u64 << card;
    }
    Some(mask)
}

pub(super) fn decode_collected(
    reader: &mut Reader<Word>,
    position: &mut Position,
    unplaced: &mut Unplaced,
) -> Option<()> {
    let mask = u8::try_from(reader.take(SUITS_BITS)).ok()?;
    position.collected_mask = mask;
    for suit_idx in 0..SUITS {
        if (mask >> suit_idx) & 1 != 0 {
            let base = u8::try_from(suit_idx).ok()? * RANKS;
            for offset in 0..RANKS {
                unplaced.take(base + offset)?;
            }
        }
    }
    Some(())
}
