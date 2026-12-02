//! Heuristic evaluation and dead-end detection for 2- and 4-suit Spider positions.

use super::position::{COLUMNS, Position};
use crate::solver::face::{Face, KING, rank, suit};

const DECK_CARDS: u32 = 104;
const CARDS_PER_RUN: u32 = 13;
const EMPTY_BONUSES: [u32; 5] = [0, 26, 44, 56, 62];
const MAX_EMPTY_BONUS: u32 = 62;

struct ColumnMetrics {
    runs: u32,
    inversions: u32,
    gaps: u32,
    soft_breaks: u32,
    clean_king_cards: u32,
    buried_runs: u32,
}

impl ColumnMetrics {
    const EMPTY: Self = Self {
        runs: 0,
        inversions: 0,
        gaps: 0,
        soft_breaks: 0,
        clean_king_cards: 0,
        buried_runs: 0,
    };

    fn of(scan: &ColumnScan, pos: &Position, column: usize, first: Face) -> Self {
        Self {
            runs: scan.runs,
            inversions: scan.inversions,
            gaps: scan.gaps,
            soft_breaks: scan.soft_breaks,
            clean_king_cards: clean_king_cards(pos, column, first, scan.leading_len),
            buried_runs: buried_runs(pos, column, scan.runs),
        }
    }
}

/// The breaks of one face-up column, counted while walking it from the bottom up, and the length of
/// its leading unbroken same-suit run.
struct ColumnScan {
    runs: u32,
    inversions: u32,
    gaps: u32,
    soft_breaks: u32,
    leading_len: u32,
    leading_contiguous: bool,
}

impl ColumnScan {
    const fn new() -> Self {
        Self {
            runs: 1,
            inversions: 0,
            gaps: 0,
            soft_breaks: 0,
            leading_len: 1,
            leading_contiguous: true,
        }
    }

    fn step(&mut self, upper: Face, lower: Face) {
        if same_suit_step(upper, lower) {
            self.extend_leading_run();
        } else {
            self.count_break(upper, lower);
        }
    }

    fn extend_leading_run(&mut self) {
        if self.leading_contiguous {
            self.leading_len += 1;
        }
    }

    fn count_break(&mut self, upper: Face, lower: Face) {
        self.leading_contiguous = false;
        self.runs += 1;
        if rank(upper) <= rank(lower) {
            self.inversions += 1;
        } else if rank(upper) > rank(lower) + 1 {
            self.gaps += 1;
        } else {
            self.soft_breaks += 1;
        }
    }
}

fn same_suit_step(upper: Face, lower: Face) -> bool {
    rank(upper) == rank(lower) + 1 && suit(upper) == suit(lower)
}

/// A column that starts with its king and has nothing face down is one card short of a finished run.
fn clean_king_cards(pos: &Position, column: usize, first: Face, leading_len: u32) -> u32 {
    let clean = pos.hidden[column] == 0 && rank(first) == KING;
    if clean { leading_len } else { 0 }
}

/// Runs buried under a face-down card are worth less than the ones on top.
fn buried_runs(pos: &Position, column: usize, runs: u32) -> u32 {
    if pos.hidden[column] > 0 { runs } else { 0 }
}

fn scan_column(pos: &Position, column: usize) -> ColumnMetrics {
    let up = &pos.cols[column][pos.hidden[column]..pos.len[column]];
    let Some(&first) = up.first() else {
        return ColumnMetrics::EMPTY;
    };
    let mut scan = ColumnScan::new();
    for pair in up.windows(2) {
        scan.step(pair[0], pair[1]);
    }
    ColumnMetrics::of(&scan, pos, column, first)
}

impl Position {
    /// True when the stock still holds cards that can never be dealt because fewer than ten cards
    /// remain on the tableau.
    pub(super) fn is_dead(&self) -> bool {
        let tableau_cards: usize = self.len.iter().sum();
        self.stock_len > 0 && tableau_cards < COLUMNS
    }

    /// Estimated work remaining (lower is closer to a win; zero at a won position).
    pub(super) fn work_left(&self) -> u32 {
        let cards_left = DECK_CARDS - CARDS_PER_RUN * u32::from(self.removed);
        let hidden_total: usize = self.hidden.iter().sum();
        let empty = self.len.iter().filter(|&&len| len == 0).count();
        let stock_len = u32::try_from(self.stock_len).unwrap_or(0);
        let mut runs = 0u32;
        let mut inversions = 0u32;
        let mut gaps = 0u32;
        let mut soft_breaks = 0u32;
        let mut clean_king_cards = 0u32;
        let mut buried_runs = 0u32;
        let mut face_up_total = 0u32;
        for column in 0..COLUMNS {
            face_up_total += u32::try_from(self.face_up(column)).unwrap_or(0);
            let m = scan_column(self, column);
            runs += m.runs;
            inversions += m.inversions;
            gaps += m.gaps;
            soft_breaks += m.soft_breaks;
            clean_king_cards += m.clean_king_cards;
            buried_runs += m.buried_runs;
        }
        let empty_penalty = MAX_EMPTY_BONUS - EMPTY_BONUSES[empty.min(EMPTY_BONUSES.len() - 1)];
        let non_king_up = face_up_total.saturating_sub(clean_king_cards);
        let hidden_u32 = u32::try_from(hidden_total).unwrap_or(0);
        16 * cards_left
            + 26 * hidden_u32
            + 22 * runs
            + 27 * stock_len
            + 10 * inversions
            + 6 * gaps
            + 2 * soft_breaks
            + 3 * buried_runs
            + 3 * non_king_up
            + empty_penalty
    }
}
