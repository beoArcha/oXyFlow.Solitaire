use super::{Columns, SUITS};
use crate::card::Suit;
use crate::rules::suit_index;
use crate::solver_models::face::{Face, KING, RANKS, rank, suit};
use crate::solver_models::packed::{Reader, Word};

const DECK_SIZE: usize = SUITS * RANKS as usize;

pub(in crate::solver_models) const FULL_DECK_BITS: u64 = (1_u64 << DECK_SIZE) - 1;
pub(in crate::solver_models) const BLACK_SUITS: [u8; 2] =
    [suit_index(Suit::Clubs), suit_index(Suit::Spades)];
pub(in crate::solver_models) const RED_SUITS: [u8; 2] =
    [suit_index(Suit::Diamonds), suit_index(Suit::Hearts)];

/// The cards no decoded field has placed yet.
pub(in crate::solver_models) struct Unplaced(pub(in crate::solver_models) u64);

impl Unplaced {
    #[inline]
    pub(in crate::solver_models) fn has(&self, card: Face) -> bool {
        self.0
            .checked_shr(u32::from(card))
            .is_some_and(|rest| rest & 1 == 1)
    }

    /// `None` when the card already has a place.
    #[inline]
    pub(in crate::solver_models) fn take(&mut self, card: Face) -> Option<Face> {
        self.has(card).then(|| {
            self.0 &= !(1_u64 << card);
            card
        })
    }
}

#[inline]
pub(in crate::solver_models) fn root_column_state<const COLUMNS: usize, const DEPTH: usize>(
    root: &Columns<COLUMNS, DEPTH>,
    current: &Columns<COLUMNS, DEPTH>,
    column: usize,
    max_hidden: u8,
    empty_code: u64,
    first_king: u64,
) -> Option<u64> {
    root_column_state_for(
        root, current, column, max_hidden, empty_code, first_king, false,
    )
}

fn empty_base(card: Face, any_empty: bool) -> Option<u64> {
    if any_empty {
        Some(u64::from(card))
    } else if rank(card) == KING {
        Some(u64::from(suit(card)))
    } else {
        None
    }
}

#[inline]
pub(in crate::solver_models) fn root_column_state_for<const COLUMNS: usize, const DEPTH: usize>(
    root: &Columns<COLUMNS, DEPTH>,
    current: &Columns<COLUMNS, DEPTH>,
    column: usize,
    max_hidden: u8,
    empty_code: u64,
    first_base: u64,
    any_empty: bool,
) -> Option<u64> {
    let cards = current.cards(column);
    if cards.is_empty() {
        return Some(empty_code);
    }
    let hidden = current.hidden(column);
    let first = *cards.get(usize::from(hidden))?;
    if let Some(base) = (hidden == 0)
        .then(|| empty_base(first, any_empty))
        .flatten()
    {
        return Some(first_base + base);
    }
    let at_root = *root.cards(column).get(usize::from(hidden))?;
    (hidden <= max_hidden && first == at_root).then_some(u64::from(hidden))
}

#[inline]
fn root_column_start_for<const COLUMNS: usize, const DEPTH: usize>(
    root: &Columns<COLUMNS, DEPTH>,
    column: usize,
    state: u64,
    empty_code: u64,
    first_base: u64,
    any_empty: bool,
) -> Option<(u8, Option<Face>)> {
    if state == empty_code {
        return Some((0, None));
    }
    if let Some(base) = state.checked_sub(first_base) {
        let card = u8::try_from(base).ok()?;
        return if any_empty {
            (usize::from(card) < DECK_SIZE).then_some((0, Some(card)))
        } else {
            (usize::from(card) < SUITS).then_some((0, Some(card * RANKS + KING)))
        };
    }
    let hidden = u8::try_from(state).ok()?;
    let first = *root.cards(column).get(usize::from(hidden))?;
    (!any_empty || hidden > 0)
        .then_some((hidden, Some(first)))
        .filter(|&(h, _)| h <= root.hidden(column))
}

#[inline]
pub(in crate::solver_models) fn read_root_columns<
    const COLUMNS: usize,
    const DEPTH: usize,
    W: Word,
>(
    root: &Columns<COLUMNS, DEPTH>,
    columns: &mut Columns<COLUMNS, DEPTH>,
    reader: &mut Reader<W>,
    unplaced: &mut Unplaced,
    bits: u32,
    empty_code: u64,
    first_king: u64,
) -> Option<()> {
    read_root_columns_for(
        root, columns, reader, unplaced, bits, empty_code, first_king, false,
    )
}

#[allow(
    clippy::too_many_arguments,
    reason = "shared packed column decoder parameterized cleanly over width and empty-column rule"
)]
#[inline]
pub(in crate::solver_models) fn read_root_columns_for<
    const COLUMNS: usize,
    const DEPTH: usize,
    W: Word,
>(
    root: &Columns<COLUMNS, DEPTH>,
    columns: &mut Columns<COLUMNS, DEPTH>,
    reader: &mut Reader<W>,
    unplaced: &mut Unplaced,
    bits: u32,
    empty_code: u64,
    first_base: u64,
    any_empty: bool,
) -> Option<()> {
    for column in 0..COLUMNS {
        let state = reader.take(bits);
        let (hidden, first) =
            root_column_start_for(root, column, state, empty_code, first_base, any_empty)?;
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
