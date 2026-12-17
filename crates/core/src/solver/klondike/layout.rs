//! A Klondike position in 128 bits, relative to the root of the search.
//!
//! | Field | Bits | Value |
//! |---|---|---|
//! | foundations | 4 × 4 | cards home, per suit |
//! | talon cards | 24 | bit `i`: card `i` of the root talon is still there, in the order it is drawn |
//! | talon cursor | 5 | cards in the waste |
//! | columns | 7 × 4 | 0-6: that many face-down cards, and the first face-up card is the one the root has there; 7: empty; 8-11: no face-down card, and the king of suit 0-3 at the bottom |
//! | parents | 11 × 4 | per rank from two to queen and suit: 1 when the card lies on the hearts or spades card that fits, 0 for the diamonds or clubs one; 0 when it lies on no card |
//! | check | 11 | see `packed.rs` |
//!
//! Every card that is in no other place lies on one of its two parents, so the columns grow back
//! from their first face-up cards. This holds because only a king goes to an empty column, a card
//! is turned over as soon as it is uncovered, and an ace on top of a column goes home at once. A two
//! needs a bit: it may wait on a three while its ace is buried.

#[cfg(test)]
mod tests;

use super::position::{COLUMNS, DECK, Position, SUITS, TALON_CAPACITY};
use crate::solver::board::Talon;
use crate::solver::face::{Face, KING, NONE, RANKS, is_red, rank, suit};
use crate::solver::packed::{Packed, Reader, Writer};
use crate::solver::search::StateCodec;

pub(super) type Word = [u64; 2];
pub(super) type Code = Packed<Word>;

const FOUNDATION_BITS: u32 = 4;
const TALON_BITS: u32 = 24;
const CURSOR_BITS: u32 = 5;
const COLUMN_BITS: u32 = 4;
const PARENT_BITS: u32 = 44;
const PAYLOAD_BITS: u32 = SUITS as u32 * FOUNDATION_BITS
    + TALON_BITS
    + CURSOR_BITS
    + COLUMNS as u32 * COLUMN_BITS
    + PARENT_BITS;

const EMPTY_COLUMN: u64 = 7;
const FIRST_KING: u64 = 8;

/// The first card of the second pair of suits, in the order clubs, diamonds, hearts, spades: each pair
/// has one suit of each color, so the pair tells the two parents of a card apart.
const FIRST_OF_SECOND_PAIR: Face = 2 * RANKS;

const BLACK: [u8; 2] = [0, 3];
const RED: [u8; 2] = [1, 2];

/// The lowest rank that can lie on another card for longer than a step: the two.
const LOWEST_CHILD: u8 = 1;

/// The root the packed positions refer to.
pub(super) struct Layout {
    root: Position,
    talon: [Face; TALON_CAPACITY],
}

/// The cards no field has placed yet.
struct Unplaced(u64);

impl Unplaced {
    fn has(&self, card: Face) -> bool {
        self.0
            .checked_shr(u32::from(card))
            .is_some_and(|rest| rest & 1 == 1)
    }

    /// `None` when the card already has a place.
    fn take(&mut self, card: Face) -> Option<Face> {
        self.has(card).then(|| {
            self.0 &= !(1 << card);
            card
        })
    }
}

fn parent_bit(child: Face) -> Option<u32> {
    let row = rank(child).checked_sub(LOWEST_CHILD)?;
    Some(u32::from(row) * SUITS as u32 + u32::from(suit(child)))
}

fn in_second_pair(card: Face) -> u64 {
    u64::from(card >= FIRST_OF_SECOND_PAIR)
}

/// The unplaced card that lies on `parent`, if there is one.
fn child_of(parent: Face, parents: u64, unplaced: &Unplaced) -> Option<Face> {
    let child_rank = rank(parent).checked_sub(1)?;
    let suits = if is_red(parent) { BLACK } else { RED };
    suits
        .into_iter()
        .map(|suit| suit * RANKS + child_rank)
        .find(|&child| {
            unplaced.has(child)
                && parent_bit(child).is_some_and(|bit| parents >> bit & 1 == in_second_pair(parent))
        })
}

impl Layout {
    /// The layout for the search from `root`, or `None` when `root` does not come back from it
    /// unchanged: cards missing, or a face-up run that no game could build.
    pub(super) fn of(root: &Position) -> Option<Self> {
        let mut talon = [NONE; TALON_CAPACITY];
        let (cards, _) = root.talon.in_order();
        for (slot, card) in talon.iter_mut().zip(cards) {
            *slot = card;
        }
        let layout = Self {
            root: root.clone(),
            talon,
        };
        let restored = layout.decode(layout.encode(root)?)?;
        restored.same(root).then_some(layout)
    }

    pub(super) fn encode(&self, position: &Position) -> Option<Code> {
        let mut writer = Writer::<Word>::default();
        for height in position.foundations.heights() {
            writer.put(FOUNDATION_BITS, u64::from(height));
        }
        let (cards, drawn) = position.talon.in_order();
        writer.put(TALON_BITS, self.talon_set(cards)?);
        writer.put(CURSOR_BITS, u64::try_from(drawn).ok()?);
        let mut parents = 0;
        for column in 0..COLUMNS {
            writer.put(COLUMN_BITS, self.column_state(position, column)?);
            let hidden = usize::from(position.columns.hidden(column));
            let face_up = position
                .columns
                .raw(column)
                .get(hidden..position.columns.len(column))?;
            for pair in face_up.windows(2) {
                parents |= in_second_pair(pair[0]).checked_shl(parent_bit(pair[1])?)?;
            }
        }
        writer.put(PARENT_BITS, parents);
        writer.seal(PAYLOAD_BITS)
    }

    /// Which cards of the root talon `cards` still has. `None` when their order is not the root's.
    fn talon_set(&self, cards: impl Iterator<Item = Face>) -> Option<u64> {
        let mut set = 0;
        let mut root = (0..).zip(self.talon);
        for card in cards {
            let (at, _) = root.find(|&(_, other)| other == card)?;
            set |= 1 << at;
        }
        Some(set)
    }

    fn column_state(&self, position: &Position, column: usize) -> Option<u64> {
        if position.columns.is_empty(column) {
            return Some(EMPTY_COLUMN);
        }
        let hidden = usize::from(position.columns.hidden(column));
        let first = *position.columns.raw(column).get(hidden)?;
        if hidden == 0 && rank(first) == KING {
            return Some(FIRST_KING + u64::from(suit(first)));
        }
        let at_root = *self.root.columns.raw(column).get(hidden)?;
        (first == at_root).then_some(u64::try_from(hidden).ok()?)
    }

    pub(super) fn decode(&self, packed: Code) -> Option<Position> {
        let mut reader = packed.open(PAYLOAD_BITS)?;
        let mut unplaced = Unplaced((1 << DECK) - 1);
        let mut position = self.root.clone();
        for suit in 0..SUITS {
            position
                .foundations
                .set_height(suit, read_foundation(suit, &mut reader, &mut unplaced)?);
        }
        position.talon = self.read_talon(&mut reader, &mut unplaced)?;
        for column in 0..COLUMNS {
            let state = reader.take(COLUMN_BITS);
            let (hidden, first) = self.column_start(column, state)?;
            for &card in self.root.columns.raw(column).get(..usize::from(hidden))? {
                unplaced.take(card)?;
            }
            position.columns.reset_with_hidden(column, hidden);
            if let Some(card) = first {
                position.columns.push(column, unplaced.take(card)?);
            }
        }
        let parents = reader.take(PARENT_BITS);
        for column in 0..COLUMNS {
            while let Some(card) = position
                .columns
                .top(column)
                .and_then(|top| child_of(top, parents, &unplaced))
            {
                position.columns.push(column, unplaced.take(card)?);
            }
        }
        (unplaced.0 == 0).then_some(position)
    }

    fn read_talon(
        &self,
        reader: &mut Reader<Word>,
        unplaced: &mut Unplaced,
    ) -> Option<Talon<TALON_CAPACITY>> {
        let set = reader.take(TALON_BITS);
        let drawn = usize::try_from(reader.take(CURSOR_BITS)).ok()?;
        let mut cards = [NONE; TALON_CAPACITY];
        let mut count = 0;
        for at in (0..TALON_CAPACITY).filter(|at| set >> at & 1 == 1) {
            cards[count] = unplaced.take(self.talon[at])?;
            count += 1;
        }
        Talon::from_order(&cards[..count], drawn)
    }

    /// The number of face-down cards of a column and its first face-up card.
    fn column_start(&self, column: usize, state: u64) -> Option<(u8, Option<Face>)> {
        if state == EMPTY_COLUMN {
            return Some((0, None));
        }
        if let Some(suit) = state.checked_sub(FIRST_KING) {
            let king = u8::try_from(suit).ok()? * RANKS + KING;
            return Some((0, Some(king)));
        }
        let hidden = u8::try_from(state).ok()?;
        let first = *self.root.columns.raw(column).get(usize::from(hidden))?;
        (hidden <= self.root.columns.hidden(column)).then_some((hidden, Some(first)))
    }
}

fn read_foundation(suit: usize, reader: &mut Reader<Word>, unplaced: &mut Unplaced) -> Option<u8> {
    let height = u8::try_from(reader.take(FOUNDATION_BITS)).ok()?;
    let first = u8::try_from(suit).ok()? * RANKS;
    for card in first..first + height.min(RANKS) {
        unplaced.take(card)?;
    }
    (height <= RANKS).then_some(height)
}

impl StateCodec<Position> for Layout {
    type Code = Code;

    fn encode(&self, position: &Position) -> Option<Code> {
        Layout::encode(self, position)
    }

    fn decode(&self, code: &Code) -> Option<Position> {
        Layout::decode(self, *code)
    }
}
