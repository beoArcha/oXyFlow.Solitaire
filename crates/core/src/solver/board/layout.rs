use super::{Columns, SUITS};
use crate::solver::face::{Face, KING, RANKS, rank, suit};
use crate::solver::packed::{Reader, Word};

pub(in crate::solver) const FULL_DECK_BITS: u64 = (1_u64 << 52) - 1;
pub(in crate::solver) const BLACK_SUITS: [u8; 2] = [0, 3];
pub(in crate::solver) const RED_SUITS: [u8; 2] = [1, 2];

/// The cards no decoded field has placed yet.
pub(in crate::solver) struct Unplaced(pub(in crate::solver) u64);

impl Unplaced {
    #[inline]
    pub(in crate::solver) fn has(&self, card: Face) -> bool {
        self.0
            .checked_shr(u32::from(card))
            .is_some_and(|rest| rest & 1 == 1)
    }

    /// `None` when the card already has a place.
    #[inline]
    pub(in crate::solver) fn take(&mut self, card: Face) -> Option<Face> {
        self.has(card).then(|| {
            self.0 &= !(1_u64 << card);
            card
        })
    }
}

#[inline]
pub(in crate::solver) fn root_column_state<const COLUMNS: usize, const DEPTH: usize>(
    root: &Columns<COLUMNS, DEPTH>,
    current: &Columns<COLUMNS, DEPTH>,
    column: usize,
    max_hidden: u8,
    empty_code: u64,
    first_king: u64,
) -> Option<u64> {
    let cards = current.cards(column);
    if cards.is_empty() {
        return Some(empty_code);
    }
    let hidden = current.hidden(column);
    let first = *cards.get(usize::from(hidden))?;
    if hidden == 0 && rank(first) == KING {
        return Some(first_king + u64::from(suit(first)));
    }
    let at_root = *root.cards(column).get(usize::from(hidden))?;
    (hidden <= max_hidden && first == at_root).then_some(u64::from(hidden))
}

#[inline]
pub(in crate::solver) fn root_column_start<const COLUMNS: usize, const DEPTH: usize>(
    root: &Columns<COLUMNS, DEPTH>,
    column: usize,
    state: u64,
    empty_code: u64,
    first_king: u64,
) -> Option<(u8, Option<Face>)> {
    if state == empty_code {
        return Some((0, None));
    }
    if let Some(suit) = state.checked_sub(first_king) {
        let suit = u8::try_from(suit).ok()?;
        return (usize::from(suit) < SUITS).then_some((0, Some(suit * RANKS + KING)));
    }
    let hidden = u8::try_from(state).ok()?;
    let first = *root.cards(column).get(usize::from(hidden))?;
    (hidden <= root.hidden(column)).then_some((hidden, Some(first)))
}

#[inline]
pub(in crate::solver) fn read_root_columns<const COLUMNS: usize, const DEPTH: usize, W: Word>(
    root: &Columns<COLUMNS, DEPTH>,
    columns: &mut Columns<COLUMNS, DEPTH>,
    reader: &mut Reader<W>,
    unplaced: &mut Unplaced,
    bits: u32,
    empty_code: u64,
    first_king: u64,
) -> Option<()> {
    for column in 0..COLUMNS {
        let state = reader.take(bits);
        let (hidden, first) = root_column_start(root, column, state, empty_code, first_king)?;
        for &card in root.cards(column).get(..usize::from(hidden))? {
            unplaced.take(card)?;
        }
        columns.reset_with_hidden(column, hidden);
        if let Some(card) = first {
            columns.push(column, unplaced.take(card)?);
        }
    }
    Some(())
}
