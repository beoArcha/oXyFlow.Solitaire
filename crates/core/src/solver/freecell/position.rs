//! The FreeCell position of the solver: eight columns, four cells, the foundation heights and where
//! the engine keeps each foundation.

use crate::game::FreeCellRules;
use crate::games::freecell::freecell_run_capacity;
use crate::pile::{PileRef, PileSnapshot};
use crate::solver::face::{self, Face, NONE, RANKS, fill, rank, suit};
use crate::solver::hash::{PositionHash, column_hash, feed_unordered};

pub(super) const MAX_COLUMNS: usize = 10;
pub(super) const MAX_CELLS: usize = 8;
pub(super) const SUITS: usize = 4;
pub(super) const DECK: u8 = 52;
pub(super) const COLUMN_CAPACITY: usize = 24;
const KING_RANK: u8 = RANKS - 1;

pub(super) fn fits_same_suit(upper: Face, lower: Face) -> bool {
    rank(upper) == rank(lower) + 1 && suit(upper) == suit(lower)
}

#[derive(Clone)]
pub(in crate::solver) struct Position {
    pub(super) rules: FreeCellRules,
    pub(super) column_count: usize,
    pub(super) cell_count: usize,
    pub(super) cols: [[Face; COLUMN_CAPACITY]; MAX_COLUMNS],
    pub(super) len: [usize; MAX_COLUMNS],
    pub(super) cells: [Face; MAX_CELLS],
    pub(super) found: [u8; SUITS],
    slot: [u8; SUITS],
}

impl Position {
    /// Counts contiguous `PileRef::Cell(0..n)` entries in `piles`, `None` if zero, above eight,
    /// or non-contiguous.
    pub(in crate::solver) fn cells_in_piles(piles: &[PileSnapshot]) -> Option<usize> {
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
        let valid_cells = match rules {
            FreeCellRules::Classic | FreeCellRules::BakersGame => (1..=4).contains(&cell_count),
            FreeCellRules::EightOff => cell_count == 8,
            FreeCellRules::SeahavenTowers => cell_count == 4,
        };
        if !valid_cells {
            return None;
        }
        let column_count = match rules {
            FreeCellRules::Classic | FreeCellRules::BakersGame | FreeCellRules::EightOff => 8,
            FreeCellRules::SeahavenTowers => 10,
        };
        if piles.iter().any(|snapshot| match snapshot.pile {
            PileRef::Cell(i) => usize::from(i) >= cell_count || snapshot.cards.len() > 1,
            PileRef::Tableau(i) => usize::from(i) >= column_count,
            _ => false,
        }) {
            return None;
        }
        let mut position = Self {
            rules,
            column_count,
            cell_count,
            cols: [[NONE; COLUMN_CAPACITY]; MAX_COLUMNS],
            len: [0; MAX_COLUMNS],
            cells: [NONE; MAX_CELLS],
            found: [0; SUITS],
            slot: [NONE; SUITS],
        };
        for i in 0..column_count {
            let cards = face::cards_of(piles, PileRef::Tableau(u8::try_from(i).ok()?));
            position.len[i] = usize::from(fill(&mut position.cols[i], cards)?);
        }
        for i in 0..cell_count {
            let cards = face::cards_of(piles, PileRef::Cell(u8::try_from(i).ok()?));
            position.cells[i] = cards.first().map_or(NONE, |cell| face::face(cell.card));
        }
        for i in 0..SUITS {
            let cards = face::cards_of(piles, PileRef::Foundation(u8::try_from(i).ok()?));
            let Some(last) = cards.last() else {
                continue;
            };
            let suit = usize::from(suit(face::face(last.card)));
            position.found[suit] = u8::try_from(cards.len()).ok()?;
            position.slot[suit] = u8::try_from(i).ok()?;
        }
        Some(position)
    }

    pub(super) fn top(&self, column: usize) -> Option<Face> {
        self.len[column]
            .checked_sub(1)
            .map(|top| self.cols[column][top])
    }

    pub(super) fn pop(&mut self, column: usize) -> Face {
        self.len[column] -= 1;
        self.cols[column][self.len[column]]
    }

    pub(super) fn push(&mut self, column: usize, card: Face) {
        self.cols[column][self.len[column]] = card;
        self.len[column] += 1;
    }

    pub(super) fn fits(&self, upper: Face, lower: Face) -> bool {
        match self.rules {
            FreeCellRules::Classic => face::fits_alternating(upper, lower),
            FreeCellRules::BakersGame | FreeCellRules::EightOff | FreeCellRules::SeahavenTowers => {
                fits_same_suit(upper, lower)
            }
        }
    }

    pub(super) fn free_cells(&self) -> usize {
        self.cells[..self.cell_count]
            .iter()
            .filter(|&&cell| cell == NONE)
            .count()
    }

    pub(super) fn first_free_cell(&self) -> Option<usize> {
        self.cells[..self.cell_count]
            .iter()
            .position(|&cell| cell == NONE)
    }

    pub(super) fn first_empty_column(&self) -> Option<usize> {
        self.len[..self.column_count]
            .iter()
            .position(|&len| len == 0)
    }

    pub(super) fn empty_columns(&self) -> usize {
        self.len[..self.column_count]
            .iter()
            .filter(|&&len| len == 0)
            .count()
    }

    /// The length of the longest descending run under `self.rules` at the top of `column`.
    pub(super) fn run_len(&self, column: usize) -> usize {
        let cards = &self.cols[column][..self.len[column]];
        let linked = cards
            .windows(2)
            .rev()
            .take_while(|pair| self.fits(pair[0], pair[1]))
            .count();
        if cards.is_empty() { 0 } else { linked + 1 }
    }

    /// The most cards that move onto a column at once, shared with the engine.
    pub(super) fn capacity(&self, target_is_empty: bool) -> usize {
        freecell_run_capacity(
            self.rules,
            self.free_cells(),
            self.empty_columns(),
            target_is_empty,
        )
    }

    pub(super) fn accepts(&self, column: usize, card: Face) -> bool {
        match self.top(column) {
            Some(top) => self.fits(top, card),
            None => match self.rules {
                FreeCellRules::Classic | FreeCellRules::BakersGame => true,
                FreeCellRules::EightOff | FreeCellRules::SeahavenTowers => rank(card) == KING_RANK,
            },
        }
    }

    pub(super) fn foundation_accepts(&self, card: Face) -> bool {
        self.found[usize::from(suit(card))] == rank(card)
    }

    /// The engine foundation that takes `card`: its own one, or the first empty one for an ace.
    pub(super) fn foundation_index(&self, card: Face) -> u8 {
        let own = usize::from(suit(card));
        if self.found[own] > 0 {
            return self.slot[own];
        }
        (0..SUITS)
            .filter_map(|i| u8::try_from(i).ok())
            .find(|&i| (0..SUITS).all(|s| self.found[s] == 0 || self.slot[s] != i))
            .unwrap_or(0)
    }

    pub(super) fn place_home(&mut self, card: Face) {
        let own = usize::from(suit(card));
        if self.found[own] == 0 {
            self.slot[own] = self.foundation_index(card);
        }
        self.found[own] += 1;
    }

    pub(super) fn same(&self, other: &Self) -> bool {
        self.rules == other.rules
            && self.column_count == other.column_count
            && self.cell_count == other.cell_count
            && self.found == other.found
            && self.cells[..self.cell_count] == other.cells[..other.cell_count]
            && self.len[..self.column_count] == other.len[..other.column_count]
            && (0..self.column_count)
                .all(|i| self.cols[i][..self.len[i]] == other.cols[i][..other.len[i]])
    }

    pub(super) fn is_won(&self) -> bool {
        self.found.iter().copied().sum::<u8>() == DECK
    }

    pub(super) fn key(&self) -> u128 {
        let mut columns = [0_u64; MAX_COLUMNS];
        for (slot, (col, &len)) in columns[..self.column_count].iter_mut().zip(
            self.cols[..self.column_count]
                .iter()
                .zip(&self.len[..self.column_count]),
        ) {
            *slot = column_hash(0, &col[..len]);
        }
        let mut hash = PositionHash::new();
        feed_unordered(&mut hash, &mut columns[..self.column_count]);
        let mut cells = self.cells;
        cells[..self.cell_count].sort_unstable();
        hash.feed_bytes(&cells[..self.cell_count]);
        hash.feed_bytes(&self.found);
        hash.key()
    }
}
