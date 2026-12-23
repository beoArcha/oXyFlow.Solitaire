//! Reading a Scorpion-family [`Position`] from an engine pile snapshot.

use super::{COLUMN_CAPACITY, MAX_COLUMNS, MAX_RESERVES, MAX_STOCK, Position, RUN_LEN};
use crate::card::Suit;
use crate::pile::{PileRef, PileSnapshot, TableCard};
use crate::rules::suit_index;
use crate::solver::board::{Columns, SUITS, cell};
use crate::solver::face::{self, Face, KING, NONE};
use crate::variant::ScorpionRules;

impl Position {
    /// Reads the snapshot of a Scorpion-family game. `None` when the snapshot does not match
    /// `rules`.
    pub(in crate::solver) fn from_piles(
        rules: ScorpionRules,
        piles: &[PileSnapshot],
    ) -> Option<Self> {
        let plan = rules.deal_plan();
        let active_columns = plan.down.len();
        let columns = read_columns(piles, active_columns)?;
        let (stock, stock_len) = read_stock(piles, rules.has_stock())?;
        let (reserves, reserve_count) = read_reserves(piles, plan.reserves)?;
        let collected_mask = read_foundations(piles)?;
        Some(Self {
            rules,
            active_columns,
            columns,
            stock,
            stock_len,
            reserves,
            reserve_count,
            collected_mask,
        })
    }
}

fn read_columns(
    piles: &[PileSnapshot],
    active_columns: usize,
) -> Option<Columns<MAX_COLUMNS, COLUMN_CAPACITY>> {
    let columns = Columns::from_piles(piles)?;
    let extra_empty = (active_columns..MAX_COLUMNS).all(|col| columns.is_empty(col));
    extra_empty.then_some(columns)
}

fn read_stock(piles: &[PileSnapshot], has_stock: bool) -> Option<([Face; MAX_STOCK], u8)> {
    let cards = face::cards_of(piles, PileRef::Stock);
    if !has_stock && !cards.is_empty() {
        return None;
    }
    let mut stock = [NONE; MAX_STOCK];
    let len = face::fill(&mut stock, cards)?;
    Some((stock, len))
}

fn read_reserves(
    piles: &[PileSnapshot],
    reserve_count: usize,
) -> Option<([Face; MAX_RESERVES], usize)> {
    let mut reserves = [NONE; MAX_RESERVES];
    for (index, slot) in reserves.iter_mut().enumerate() {
        *slot = read_reserve_slot(piles, index, index < reserve_count)?;
    }
    Some((reserves, reserve_count))
}

fn read_reserve_slot(piles: &[PileSnapshot], index: usize, active: bool) -> Option<Face> {
    let cards = face::cards_of(piles, cell(index));
    if !active {
        return cards.is_empty().then_some(NONE);
    }
    match cards {
        [] => Some(NONE),
        [single] => Some(face::face(single.card)),
        _ => None,
    }
}

fn read_foundations(piles: &[PileSnapshot]) -> Option<u8> {
    let mut mask = 0_u8;
    for slot in 0..SUITS {
        let cards = face::cards_of(piles, PileRef::Foundation(u8::try_from(slot).ok()?));
        if cards.is_empty() {
            continue;
        }
        let bit = 1_u8 << suit_index(completed_run_suit(cards)?);
        if mask & bit != 0 {
            return None;
        }
        mask |= bit;
    }
    Some(mask)
}

fn completed_run_suit(cards: &[TableCard]) -> Option<Suit> {
    if cards.len() != RUN_LEN {
        return None;
    }
    let suit = cards[0].card.suit;
    let valid = cards.iter().enumerate().all(|(offset, table_card)| {
        table_card.card.suit == suit
            && u8::try_from(offset).is_ok_and(|step| table_card.card.rank.index() == KING - step)
    });
    valid.then_some(suit)
}
