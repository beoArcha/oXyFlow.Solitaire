//! Fixed rectangular grid of single-card face-up slots mapped to `PileRef::Tableau(0..ROWS*COLS)`
//! in reading order, supporting eight-directional adjacency and gap consolidation.

use crate::card::Card;
use crate::games::{index_ref, snapshot};
use crate::pile::{PileRef, PileSnapshot};

/// A `ROWS` by `COLS` grid of single-card face-up slots in reading order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Grid<const ROWS: usize, const COLS: usize> {
    slots: [[Option<Card>; COLS]; ROWS],
}

impl<const ROWS: usize, const COLS: usize> Grid<ROWS, COLS> {
    /// Total number of slots in the grid.
    pub(crate) const SIZE: usize = ROWS * COLS;

    /// Deals up to `ROWS * COLS` cards into the grid in reading order, leaving any remaining slots
    /// empty.
    pub(crate) fn deal(cards: impl IntoIterator<Item = Card>) -> Self {
        let mut iter = cards.into_iter();
        let slots = std::array::from_fn(|_| std::array::from_fn(|_| iter.next()));
        Self { slots }
    }

    /// Builds a grid from an explicit row-major matrix of slots.
    #[cfg(test)]
    pub(crate) fn from_slots(slots: [[Option<Card>; COLS]; ROWS]) -> Self {
        Self { slots }
    }

    /// Converts a reading-order slot index into `(row, col)`, or `None` when out of bounds.
    pub(crate) const fn coords(index: usize) -> Option<(usize, usize)> {
        if COLS == 0 || index >= Self::SIZE {
            return None;
        }
        Some((index / COLS, index % COLS))
    }

    /// Whether two reading-order slots touch horizontally, vertically or at a corner.
    pub(crate) const fn are_adjacent(first: usize, second: usize) -> bool {
        let (Some((r1, c1)), Some((r2, c2))) = (Self::coords(first), Self::coords(second)) else {
            return false;
        };
        first != second && r1.abs_diff(r2) <= 1 && c1.abs_diff(c2) <= 1
    }

    /// The card at reading-order slot `index`, if any.
    pub(crate) fn get(&self, index: usize) -> Option<Card> {
        let (row, col) = Self::coords(index)?;
        self.slots[row][col]
    }

    /// Removes and returns the card at reading-order slot `index`.
    pub(crate) fn take(&mut self, index: usize) -> Option<Card> {
        let (row, col) = Self::coords(index)?;
        self.slots[row][col].take()
    }

    /// Whether every slot in the grid is empty.
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.slots.iter().flatten().all(Option::is_none)
    }

    /// Whether at least one slot in the grid is empty.
    pub(crate) fn has_empty(&self) -> bool {
        self.slots.iter().flatten().any(Option::is_none)
    }

    /// Whether an empty slot precedes an occupied slot in reading order.
    pub(crate) fn has_internal_gap(&self) -> bool {
        let mut saw_empty = false;
        for slot in self.slots.iter().flatten() {
            if slot.is_none() {
                saw_empty = true;
            } else if saw_empty {
                return true;
            }
        }
        false
    }

    /// Whether closing gaps and refilling from a stock (when `has_stock` is true) would change the
    /// grid.
    pub(crate) fn can_close_or_fill(&self, has_stock: bool) -> bool {
        self.has_internal_gap() || (has_stock && self.has_empty())
    }

    /// Shifts all occupied cards forward in reading order to close every gap, then fills trailing
    /// open slots with cards pulled from `draw` until the grid is full or `draw` yields `None`.
    pub(crate) fn close_gaps_and_fill(&mut self, mut draw: impl FnMut() -> Option<Card>) {
        let mut kept: Vec<Card> = Vec::with_capacity(Self::SIZE);
        for slot in self.slots.iter().flatten() {
            kept.extend(*slot);
        }
        while kept.len() < Self::SIZE {
            let Some(card) = draw() else {
                break;
            };
            kept.push(card);
        }
        let mut iter = kept.into_iter();
        for row in &mut self.slots {
            for slot in row {
                *slot = iter.next();
            }
        }
    }

    /// Every pair of occupied adjacent slots `(first, card_a, second, card_b)` with
    /// `first < second`, in reading order.
    pub(crate) fn adjacent_pairs(&self) -> Vec<(usize, Card, usize, Card)> {
        let mut pairs = Vec::new();
        for row in 0..ROWS {
            for col in 0..COLS {
                let Some(card) = self.slots[row][col] else {
                    continue;
                };
                self.push_forward_neighbors(row, col, card, &mut pairs);
            }
        }
        pairs
    }

    fn push_forward_neighbors(
        &self,
        row: usize,
        col: usize,
        card: Card,
        pairs: &mut Vec<(usize, Card, usize, Card)>,
    ) {
        let first = row * COLS + col;
        let next_row = row + 1;
        let candidates = [
            (col + 1 < COLS).then_some((row, col + 1)),
            (next_row < ROWS && col > 0).then_some((next_row, col.saturating_sub(1))),
            (next_row < ROWS).then_some((next_row, col)),
            (next_row < ROWS && col + 1 < COLS).then_some((next_row, col + 1)),
        ];
        for (nr, nc) in candidates.into_iter().flatten() {
            if let Some(other) = self.slots[nr][nc] {
                pairs.push((first, card, nr * COLS + nc, other));
            }
        }
    }

    /// Snapshots of all slots in reading order (`PileRef::Tableau(0..SIZE)`), every card face up.
    pub(crate) fn snapshots(&self) -> impl Iterator<Item = PileSnapshot> + '_ {
        self.slots
            .iter()
            .flatten()
            .enumerate()
            .map(|(index, card)| snapshot(PileRef::Tableau(index_ref(index)), &[], card.as_slice()))
    }
}
