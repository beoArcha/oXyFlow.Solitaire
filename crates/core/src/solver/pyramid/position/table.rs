//! Pyramid geometry and snapshot parsing helpers for [`Position`].

use crate::pile::{PileRef, PileSnapshot};
use crate::solver::face::{self, Face, rank};

pub(in crate::solver::pyramid) const POSITIONS: usize = 28;
pub(in crate::solver::pyramid) const ROWS: usize = 7;
pub(in crate::solver::pyramid) const TALON_CAPACITY: usize = 24;

pub(in crate::solver::pyramid) const fn row_start(row: usize) -> usize {
    row * (row + 1) / 2
}

const fn layout() -> [(u8, u8); POSITIONS] {
    let mut places = [(0, 0); POSITIONS];
    let mut at = 0;
    let mut row = 0;
    while row < ROWS {
        let mut index = 0;
        while index <= row {
            places[at] = (row as u8, index as u8);
            at += 1;
            index += 1;
        }
        row += 1;
    }
    places
}

const fn covers() -> [u32; POSITIONS] {
    let mut table = [0u32; POSITIONS];
    let places = layout();
    let mut at = 0;
    while at < POSITIONS {
        let (row, index) = (places[at].0 as usize, places[at].1 as usize);
        if row + 1 < ROWS {
            let below = row_start(row + 1) + index;
            table[at] = (1 << below) | (1 << (below + 1));
        }
        at += 1;
    }
    table
}

pub(in crate::solver::pyramid) const PLACES: [(u8, u8); POSITIONS] = layout();
pub(in crate::solver::pyramid) const COVERS: [u32; POSITIONS] = covers();

pub(super) fn value(face: Face) -> u8 {
    rank(face) + 1
}

pub(super) fn read_talon(piles: &[PileSnapshot]) -> Option<([u8; TALON_CAPACITY], u32, u8)> {
    let stock = face::cards_of(piles, PileRef::Stock);
    let waste = face::cards_of(piles, PileRef::Waste);
    let total = waste.len().checked_add(stock.len())?;
    if total > TALON_CAPACITY {
        return None;
    }
    let mut talon_values = [0; TALON_CAPACITY];
    let mut at = 0;
    for card in waste {
        talon_values[at] = value(face::face(card.card));
        at += 1;
    }
    for card in stock.iter().rev() {
        talon_values[at] = value(face::face(card.card));
        at += 1;
    }
    let waste_len = u8::try_from(waste.len()).ok()?;
    Some((talon_values, (1u32 << total) - 1, waste_len))
}

pub(super) fn read_pyramid(piles: &[PileSnapshot]) -> ([u8; POSITIONS], u32) {
    let mut values = [0; POSITIONS];
    let mut mask = 0u32;
    for (index, &(row, pos)) in PLACES.iter().enumerate() {
        if let Some(card) = face::cards_of(piles, PileRef::Pyramid { row, index: pos }).first() {
            values[index] = value(face::face(card.card));
            mask |= 1 << index;
        }
    }
    (values, mask)
}
