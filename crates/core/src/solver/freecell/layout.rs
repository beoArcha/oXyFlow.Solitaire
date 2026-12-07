//! A FreeCell position in 192 bits (`[u64; 3]`), relative to the root of the search.
//!
//! | Field | Bits | Value |
//! |---|---|---|
//! | foundations | 4 × 4 | cards home, per suit |
//! | cells | `cells` × 6 | 0-51: card face; 52: empty |
//! | columns | 8 × 6 | 0: empty; 1-15: untouched prefix of `root[c]`; 16-63: emptied column with non-ace base card |
//! | parents | `parent_bits` | alternating: 11 × 4 (ranks 2..Q), 1 for hearts/spades parent, 0 for diamonds/clubs |
//! | check | remaining | see `packed.rs` (60 bits for 4-cell classic FreeCell) |
//!
//! Keeping `cells` and `parent_bits` as layout parameters leaves the codec open to 1 to 4 cells
//! and same-suit building (0 parent bits) without implementing either here.

#[cfg(test)]
mod tests;

use super::position::{CELLS, COLUMN_CAPACITY, COLUMNS, DECK, Position, SUITS};
use crate::solver::face::{self, Face, KING, NONE, RANKS, is_red, rank, suit};
use crate::solver::packed::{Packed, Reader, Writer};
use crate::solver::search::Store;

pub(super) type Word = [u64; 3];
pub(super) type Code = Packed<Word>;

const FOUNDATION_BITS: u32 = 4;
const CELL_BITS: u32 = 6;
const COLUMN_BITS: u32 = 6;
const ALTERNATING_PARENT_BITS: u32 = 44;

const EMPTY_CELL: u64 = DECK as u64;
const EMPTY_COLUMN: u64 = 0;
const MAX_PREFIX: usize = 15;
const FIRST_BASE: u64 = MAX_PREFIX as u64 + 1;

/// The first card of the second pair of suits (clubs, diamonds | hearts, spades): each pair has
/// one suit of each color, so the pair tells the two alternating parents of a card apart.
const FIRST_OF_SECOND_PAIR: Face = 2 * RANKS;

const BLACK: [u8; 2] = [0, 3];
const RED: [u8; 2] = [1, 2];

/// The lowest rank that can stay in a built run or act as an emptied-column base: the two.
const LOWEST_CHILD: u8 = 1;
const NON_ACE_RANKS: u8 = RANKS - LOWEST_CHILD;

/// The root and active field counts that packed FreeCell positions refer to.
pub(super) struct Layout {
    root: Position,
    cells: usize,
    parent_bits: u32,
}

/// The cards no field has placed yet.
struct Unplaced(u64);

impl Unplaced {
    fn has(&self, card: Face) -> bool {
        self.0
            .checked_shr(u32::from(card))
            .is_some_and(|rest| rest & 1 == 1)
    }

    fn take(&mut self, card: Face) -> Option<Face> {
        self.has(card).then(|| {
            self.0 &= !(1 << card);
            card
        })
    }
}

fn fits_tail(upper: Face, lower: Face) -> bool {
    rank(lower) >= LOWEST_CHILD && face::fits_alternating(upper, lower)
}

fn non_ace_code(card: Face) -> Option<u64> {
    let offset = rank(card).checked_sub(LOWEST_CHILD)?;
    Some(FIRST_BASE + u64::from(suit(card) * NON_ACE_RANKS + offset))
}

fn non_ace_from_state(state: u64) -> Option<Face> {
    let index = u8::try_from(state.checked_sub(FIRST_BASE)?).ok()?;
    let card_suit = index / NON_ACE_RANKS;
    let card_rank = index % NON_ACE_RANKS + LOWEST_CHILD;
    (usize::from(card_suit) < SUITS).then_some(card_suit * RANKS + card_rank)
}

fn parent_bit(child: Face) -> Option<u32> {
    let card_rank = rank(child);
    let row = (card_rank < KING).then(|| card_rank.checked_sub(LOWEST_CHILD))??;
    Some(u32::from(row) * SUITS as u32 + u32::from(suit(child)))
}

fn in_second_pair(card: Face) -> u64 {
    u64::from(card >= FIRST_OF_SECOND_PAIR)
}

fn child_of(parent: Face, parents: u64, unplaced: &Unplaced) -> Option<Face> {
    let child_rank = rank(parent).checked_sub(1)?;
    if child_rank < LOWEST_CHILD {
        return None;
    }
    let suits = if is_red(parent) { BLACK } else { RED };
    suits
        .into_iter()
        .map(|s| s * RANKS + child_rank)
        .find(|&child| {
            unplaced.has(child)
                && parent_bit(child).is_some_and(|bit| parents >> bit & 1 == in_second_pair(parent))
        })
}

/// The shortest non-empty prefix of `cards` shared with `root` such that everything above it is a
/// valid built tail, keeping mid-game runs within `MAX_PREFIX`.
fn prefix_len(cards: &[Face], root: &[Face]) -> usize {
    let mut prefix = cards.iter().zip(root).take_while(|(a, b)| a == b).count();
    while prefix > 1 && fits_tail(cards[prefix - 2], cards[prefix - 1]) {
        prefix -= 1;
    }
    prefix
}

impl Layout {
    /// The layout for the search from `root`, or `None` when `root` does not round-trip unchanged:
    /// cards missing, an unsettled ace on an emptied column, or a non-alternating prefix above 15.
    pub(super) fn of(root: &Position) -> Option<Self> {
        let layout = Self {
            root: root.clone(),
            cells: CELLS,
            parent_bits: ALTERNATING_PARENT_BITS,
        };
        let restored = layout.decode(layout.encode(root)?)?;
        restored.same(root).then_some(layout)
    }

    pub(super) fn payload_bits(&self) -> u32 {
        SUITS as u32 * FOUNDATION_BITS
            + u32::try_from(self.cells).unwrap_or(u32::MAX) * CELL_BITS
            + COLUMNS as u32 * COLUMN_BITS
            + self.parent_bits
    }

    pub(super) fn encode(&self, position: &Position) -> Option<Code> {
        if position.cells[self.cells..]
            .iter()
            .any(|&card| card != NONE)
        {
            return None;
        }
        let mut writer = Writer::<Word>::default();
        for &height in &position.found {
            writer.put(FOUNDATION_BITS, u64::from(height));
        }
        for &card in &position.cells[..self.cells] {
            writer.put(CELL_BITS, cell_code(card)?);
        }
        let mut parents = 0;
        for column in 0..COLUMNS {
            let cards = position.cols[column].get(..position.len[column])?;
            let (state, fixed) = self.column_state(cards, column)?;
            writer.put(COLUMN_BITS, state);
            if let Some(tail_start) = fixed.checked_sub(1) {
                parents |= self.tail_parents(&cards[tail_start..])?;
            }
        }
        if self.parent_bits > 0 {
            writer.put(self.parent_bits, parents);
        }
        writer.seal(self.payload_bits())
    }

    fn tail_parents(&self, tail: &[Face]) -> Option<u64> {
        let mut parents = 0;
        for pair in tail.windows(2) {
            if !fits_tail(pair[0], pair[1]) {
                return None;
            }
            if self.parent_bits > 0 {
                parents |= in_second_pair(pair[0]).checked_shl(parent_bit(pair[1])?)?;
            }
        }
        Some(parents)
    }

    fn column_state(&self, cards: &[Face], column: usize) -> Option<(u64, usize)> {
        if cards.is_empty() {
            return Some((EMPTY_COLUMN, 0));
        }
        let root = self.root.cols[column].get(..self.root.len[column])?;
        let prefix = prefix_len(cards, root);
        if prefix > 0 {
            return (prefix <= MAX_PREFIX).then_some((u64::try_from(prefix).ok()?, prefix));
        }
        Some((non_ace_code(cards[0])?, 1))
    }

    pub(super) fn decode(&self, packed: Code) -> Option<Position> {
        let mut reader = packed.open(self.payload_bits())?;
        let mut unplaced = Unplaced((1 << DECK) - 1);
        let mut position = self.root.clone();
        for suit in 0..SUITS {
            position.found[suit] = read_foundation(suit, &mut reader, &mut unplaced)?;
        }
        position.cells = [NONE; CELLS];
        for index in 0..self.cells {
            position.cells[index] = read_cell(&mut reader, &mut unplaced)?;
        }
        for column in 0..COLUMNS {
            let state = reader.take(COLUMN_BITS);
            self.read_column(column, state, &mut position, &mut unplaced)?;
        }
        let parents = if self.parent_bits > 0 {
            reader.take(self.parent_bits)
        } else {
            0
        };
        for column in 0..COLUMNS {
            while let Some(card) = position
                .top(column)
                .and_then(|top| child_of(top, parents, &unplaced))
            {
                if position.len[column] >= COLUMN_CAPACITY {
                    return None;
                }
                position.push(column, unplaced.take(card)?);
            }
        }
        (unplaced.0 == 0).then_some(position)
    }

    fn read_column(
        &self,
        column: usize,
        state: u64,
        position: &mut Position,
        unplaced: &mut Unplaced,
    ) -> Option<()> {
        if state == EMPTY_COLUMN {
            position.len[column] = 0;
            return Some(());
        }
        if state < FIRST_BASE {
            let prefix = usize::try_from(state).ok()?;
            if prefix > self.root.len[column] {
                return None;
            }
            for &card in self.root.cols[column].get(..prefix)? {
                unplaced.take(card)?;
            }
            position.len[column] = prefix;
            return Some(());
        }
        let base = non_ace_from_state(state)?;
        position.len[column] = 0;
        position.push(column, unplaced.take(base)?);
        Some(())
    }
}

fn cell_code(card: Face) -> Option<u64> {
    if card == NONE {
        Some(EMPTY_CELL)
    } else if card < DECK {
        Some(u64::from(card))
    } else {
        None
    }
}

fn read_cell(reader: &mut Reader<Word>, unplaced: &mut Unplaced) -> Option<Face> {
    let value = reader.take(CELL_BITS);
    if value == EMPTY_CELL {
        return Some(NONE);
    }
    if value > EMPTY_CELL {
        return None;
    }
    unplaced.take(u8::try_from(value).ok()?)
}

fn read_foundation(suit: usize, reader: &mut Reader<Word>, unplaced: &mut Unplaced) -> Option<u8> {
    let height = u8::try_from(reader.take(FOUNDATION_BITS)).ok()?;
    let first = u8::try_from(suit).ok()? * RANKS;
    for card in first..first + height.min(RANKS) {
        unplaced.take(card)?;
    }
    (height <= RANKS).then_some(height)
}

impl Store<Position> for Layout {
    type Kept = Code;

    fn keep(&self, position: Position) -> Option<Code> {
        self.encode(&position)
    }

    fn restore(&self, kept: &Code) -> Option<Position> {
        self.decode(*kept)
    }
}
