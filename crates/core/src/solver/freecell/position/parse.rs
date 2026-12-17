//! Snapshot validation and construction for FreeCell [`Position`].

use super::{MAX_CELLS, Position};
use crate::game::FreeCellRules;
use crate::pile::{PileRef, PileSnapshot};
use crate::solver::board::{Columns, Foundations};
use crate::solver::face::{self, Face, NONE};

fn valid_piles(rules: FreeCellRules, cell_count: usize, piles: &[PileSnapshot]) -> bool {
    let column_count = rules.column_count();
    rules.takes_cell_count(cell_count)
        && piles.iter().all(|snapshot| match snapshot.pile {
            PileRef::Cell(i) => usize::from(i) < cell_count && snapshot.cards.len() <= 1,
            PileRef::Tableau(i) => usize::from(i) < column_count,
            _ => true,
        })
}

fn read_cells(cell_count: usize, piles: &[PileSnapshot]) -> Option<[Face; MAX_CELLS]> {
    let mut cells = [NONE; MAX_CELLS];
    for (i, slot) in cells[..cell_count].iter_mut().enumerate() {
        let pile = PileRef::Cell(u8::try_from(i).ok()?);
        if let Some(first) = face::cards_of(piles, pile).first() {
            *slot = face::face(first.card);
        }
    }
    Some(cells)
}

fn present_cells(piles: &[PileSnapshot]) -> Option<[bool; MAX_CELLS]> {
    let mut present = [false; MAX_CELLS];
    for snapshot in piles {
        if let PileRef::Cell(i) = snapshot.pile {
            let idx = usize::from(i);
            if idx >= MAX_CELLS || present[idx] {
                return None;
            }
            present[idx] = true;
        }
    }
    Some(present)
}

impl Position {
    /// Counts contiguous `PileRef::Cell(0..n)` entries in `piles`, `None` if zero, above eight,
    /// or non-contiguous.
    pub(in crate::solver) fn cells_in_piles(piles: &[PileSnapshot]) -> Option<usize> {
        let present = present_cells(piles)?;
        let count = present.iter().filter(|&&on| on).count();
        if count == 0 || !present[..count].iter().all(|&on| on) {
            return None;
        }
        Some(count)
    }

    /// Reads the snapshot of a FreeCell-family game. `None` when it does not look like one.
    pub(in crate::solver) fn from_piles(
        rules: FreeCellRules,
        cell_count: usize,
        piles: &[PileSnapshot],
    ) -> Option<Self> {
        if !valid_piles(rules, cell_count, piles) {
            return None;
        }
        Some(Self {
            rules,
            column_count: rules.column_count(),
            cell_count,
            columns: Columns::from_piles(piles)?,
            cells: read_cells(cell_count, piles)?,
            foundations: Foundations::from_piles(piles)?,
        })
    }
}
