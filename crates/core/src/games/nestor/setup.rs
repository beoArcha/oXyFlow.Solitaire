//! Deterministic Nestor deal that places no rank twice in any column and always terminates.
//!
//! Cards are dealt column by column in deck order, skipping any card whose rank is already in the
//! current column so deferred cards stay at the front for the next column. If every remaining card
//! shares a rank with the current column `c` (height `h < 6`), then at most `3 * h <= 15` cards can
//! remain, forcing `6 * c >= 52 - 4 * h >= 32` and therefore `c >= 6`. Taking the first remaining
//! card of rank `r`, at most two earlier columns can also hold `r`, leaving at least `c - 2 >= 4`
//! full earlier columns without `r`. Each such column holds six distinct ranks while column `c`
//! holds at most five, so swapping the waiting card into one of them frees a card whose rank is
//! absent from column `c`. Every step places one more tableau card and never drops or duplicates a
//! card, so all 48 tableau cards finish in one bounded pass and the final 4 cards become the free
//! cards.

use crate::card::{Card, Rank};

use super::{COLUMN_HEIGHT, COLUMNS, FREE_CARDS};

/// Deals `remaining` (a standard 52-card deck) into eight columns of six cards with no duplicate
/// rank per column and returns the remaining four cards as the single free cards.
pub(super) fn deal_from_deck(
    mut remaining: Vec<Card>,
) -> ([Vec<Card>; COLUMNS], [Option<Card>; FREE_CARDS]) {
    let mut columns = std::array::from_fn(|_| Vec::with_capacity(COLUMN_HEIGHT));
    for col_idx in 0..COLUMNS {
        while columns[col_idx].len() < COLUMN_HEIGHT {
            if !place_next_card(&mut columns, col_idx, &mut remaining) {
                break;
            }
        }
    }
    let mut free_iter = remaining.into_iter();
    let free = std::array::from_fn(|_| free_iter.next());
    (columns, free)
}

fn has_rank(column: &[Card], rank: Rank) -> bool {
    column.iter().any(|card| card.rank == rank)
}

fn place_next_card(
    columns: &mut [Vec<Card>; COLUMNS],
    col_idx: usize,
    remaining: &mut Vec<Card>,
) -> bool {
    let next_pos = remaining
        .iter()
        .position(|card| !has_rank(&columns[col_idx], card.rank));
    if let Some(pos) = next_pos {
        columns[col_idx].push(remaining.remove(pos));
        return true;
    }
    repair_stuck_column(columns, col_idx, remaining)
}

fn repair_stuck_column(
    columns: &mut [Vec<Card>; COLUMNS],
    col_idx: usize,
    remaining: &mut Vec<Card>,
) -> bool {
    if remaining.is_empty() {
        return false;
    }
    let card = remaining.remove(0);
    let Some(earlier) = (0..col_idx).find(|&p| !has_rank(&columns[p], card.rank)) else {
        return false;
    };
    let Some(slot) = columns[earlier]
        .iter()
        .position(|candidate| !has_rank(&columns[col_idx], candidate.rank))
    else {
        return false;
    };
    let displaced = std::mem::replace(&mut columns[earlier][slot], card);
    columns[col_idx].push(displaced);
    true
}
