//! Shared root-relative tables and prefix encoding/decoding for Yukon packed layouts.

use crate::solver::board::SUITS;
use crate::solver::face::{Face, KING, NONE, RANKS, rank, suit};
use crate::solver::packed::{Reader, Word, Writer};
use crate::solver::yukon::position::{COLUMNS, Position, TALON_CAPACITY};

pub(super) const DECK: usize = 52;
pub(super) const FULL_DECK_MASK: u64 = (1_u64 << DECK) - 1;
pub(super) const FOUNDATION_BITS: u32 = 4;
pub(super) const COLUMN_BITS: u32 = 4;
pub(super) const WASTE_MASK_BITS: u32 = 24;
pub(super) const STOCK_LEN_BITS: u32 = 5;
pub(super) const TALON_BITS: u32 = WASTE_MASK_BITS + STOCK_LEN_BITS;
pub(super) const BASE_BITS: u32 = SUITS as u32 * FOUNDATION_BITS + COLUMNS as u32 * COLUMN_BITS;

const MAX_HIDDEN: u8 = 6;
const EMPTY_COLUMN: u64 = 7;
const FIRST_KING: u64 = 8;

/// The cards no decoded field has placed yet.
pub(super) struct Unplaced(pub(super) u64);

impl Unplaced {
    #[inline]
    pub(super) fn has(&self, card: Face) -> bool {
        self.0
            .checked_shr(u32::from(card))
            .is_some_and(|rest| rest & 1 == 1)
    }

    #[inline]
    pub(super) fn take(&mut self, card: Face) -> Option<Face> {
        self.has(card).then(|| {
            self.0 &= !(1_u64 << card);
            card
        })
    }
}

/// Root-relative tables shared by the 128-bit and 192-bit Yukon codecs.
pub(super) struct RootData {
    pub(super) root: Position,
    pub(super) below: [Face; DECK],
    pub(super) above: [Face; DECK],
    talon_order: [Face; TALON_CAPACITY],
    talon_len: usize,
}

impl RootData {
    pub(super) fn from_root(root: &Position, has_talon: bool) -> Option<Self> {
        if !has_talon && !root.talon.is_empty() {
            return None;
        }
        let mut below = [NONE; DECK];
        let mut above = [NONE; DECK];
        for column in 0..COLUMNS {
            for pair in root.columns.cards(column).windows(2) {
                let (under, over) = (usize::from(pair[0]), usize::from(pair[1]));
                if under >= DECK || over >= DECK {
                    return None;
                }
                below[over] = pair[0];
                above[under] = pair[1];
            }
        }
        let mut talon_order = [NONE; TALON_CAPACITY];
        let mut talon_len = 0;
        let talon_cards = root
            .talon
            .waste()
            .iter()
            .chain(root.talon.stock().iter().rev());
        for &card in talon_cards {
            let slot = talon_order.get_mut(talon_len)?;
            *slot = card;
            talon_len += 1;
        }
        Some(Self {
            root: root.clone(),
            below,
            above,
            talon_order,
            talon_len,
        })
    }

    pub(super) fn write_prefix<W: Word>(
        &self,
        writer: &mut Writer<W>,
        position: &Position,
        has_talon: bool,
    ) -> Option<()> {
        if position.build() != self.root.build() {
            return None;
        }
        for height in position.foundations.heights() {
            writer.put(FOUNDATION_BITS, u64::from(height));
        }
        if has_talon {
            let (waste_mask, stock_len) = self.encode_talon(position)?;
            writer.put(WASTE_MASK_BITS, waste_mask);
            writer.put(STOCK_LEN_BITS, stock_len);
        } else if !position.talon.is_empty() {
            return None;
        }
        for column in 0..COLUMNS {
            writer.put(COLUMN_BITS, self.column_state(position, column)?);
        }
        Some(())
    }

    fn encode_talon(&self, position: &Position) -> Option<(u64, u64)> {
        let stock = position.talon.stock();
        let root_stock = self.root.talon.stock();
        if stock.len() > root_stock.len() || stock != &root_stock[..stock.len()] {
            return None;
        }
        let drawn_limit = self.talon_len.checked_sub(stock.len())?;
        let mut waste_mask = 0_u64;
        let mut order = (0..drawn_limit).zip(&self.talon_order[..drawn_limit]);
        for &card in position.talon.waste() {
            let (at, _) = order.find(|&(_, &other)| other == card)?;
            waste_mask |= 1_u64 << at;
        }
        Some((waste_mask, u64::try_from(stock.len()).ok()?))
    }

    fn column_state(&self, position: &Position, column: usize) -> Option<u64> {
        let cards = position.columns.cards(column);
        if cards.is_empty() {
            return Some(EMPTY_COLUMN);
        }
        let hidden = position.columns.hidden(column);
        let first = *cards.get(usize::from(hidden))?;
        if hidden == 0 && rank(first) == KING {
            return Some(FIRST_KING + u64::from(suit(first)));
        }
        let at_root = *self.root.columns.cards(column).get(usize::from(hidden))?;
        (hidden <= MAX_HIDDEN && first == at_root).then_some(u64::from(hidden))
    }

    pub(super) fn decode_prefix<W: Word>(
        &self,
        reader: &mut Reader<W>,
        has_talon: bool,
    ) -> Option<(Position, Unplaced)> {
        let mut unplaced = Unplaced(FULL_DECK_MASK);
        let mut position = self.root.clone();
        for suit in 0..SUITS {
            let height = read_foundation(suit, reader, &mut unplaced)?;
            position.foundations.set_height(suit, height);
        }
        if has_talon {
            let waste_mask = reader.take(WASTE_MASK_BITS);
            let stock_len = reader.take(STOCK_LEN_BITS);
            self.decode_talon(waste_mask, stock_len, &mut position, &mut unplaced)?;
        }
        for column in 0..COLUMNS {
            let state = reader.take(COLUMN_BITS);
            let (hidden, first) = self.column_start(column, state)?;
            for &card in self.root.columns.cards(column).get(..usize::from(hidden))? {
                unplaced.take(card)?;
            }
            position.columns.reset_with_hidden(column, hidden);
            if let Some(card) = first {
                position.columns.push(column, unplaced.take(card)?);
            }
        }
        Some((position, unplaced))
    }

    fn decode_talon(
        &self,
        waste_mask: u64,
        stock_len: u64,
        position: &mut Position,
        unplaced: &mut Unplaced,
    ) -> Option<()> {
        let stock_len = usize::try_from(stock_len).ok()?;
        if stock_len > self.root.talon.stock().len() {
            return None;
        }
        let drawn_limit = self.talon_len.checked_sub(stock_len)?;
        if drawn_limit < u64::BITS as usize && (waste_mask >> drawn_limit) != 0 {
            return None;
        }
        position.talon.set_stock_len(u8::try_from(stock_len).ok()?);
        for &card in position.talon.stock() {
            unplaced.take(card)?;
        }
        position.talon.clear_waste();
        for at in (0..drawn_limit).filter(|&at| (waste_mask >> at) & 1 == 1) {
            let card = unplaced.take(self.talon_order[at])?;
            position.talon.push_waste(card)?;
        }
        Some(())
    }

    fn column_start(&self, column: usize, state: u64) -> Option<(u8, Option<Face>)> {
        if state == EMPTY_COLUMN {
            return Some((0, None));
        }
        if let Some(suit) = state.checked_sub(FIRST_KING) {
            let suit = u8::try_from(suit).ok()?;
            return (usize::from(suit) < SUITS).then_some((0, Some(suit * RANKS + KING)));
        }
        let hidden = u8::try_from(state).ok()?;
        let first = *self.root.columns.cards(column).get(usize::from(hidden))?;
        (hidden <= self.root.columns.hidden(column)).then_some((hidden, Some(first)))
    }
}

fn read_foundation<W: Word>(
    suit: usize,
    reader: &mut Reader<W>,
    unplaced: &mut Unplaced,
) -> Option<u8> {
    let height = u8::try_from(reader.take(FOUNDATION_BITS)).ok()?;
    let first = u8::try_from(suit).ok()? * RANKS;
    for card in first..first + height.min(RANKS) {
        unplaced.take(card)?;
    }
    (height <= RANKS).then_some(height)
}
