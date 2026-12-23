//! Heuristic evaluation and dead-end detection for 2- and 4-suit Spider positions.

use super::position::{COLUMNS, Position, RUN};
use crate::solver_models::face::{Face, KING, rank, suit};
use crate::variant::DOUBLE_DECK_SIZE;

const DECK_CARDS: u32 = DOUBLE_DECK_SIZE as u32;
const CARDS_PER_RUN: u32 = RUN as u32;
const EMPTY_BONUSES: [u32; 5] = [0, 26, 44, 56, 62];
const MAX_EMPTY_BONUS: u32 = 62;

/// One card still to collect into a run.
const PER_CARD_LEFT: u32 = 16;
/// One face-down card still hidden.
const PER_HIDDEN_CARD: u32 = 26;
/// One run segment in a column.
const PER_RUN: u32 = 22;
/// One card still in the stock.
const PER_STOCK_CARD: u32 = 27;
/// One pair of face-up cards that does not descend in rank.
const PER_INVERSION: u32 = 10;
/// One pair that descends by more than one rank.
const PER_GAP: u32 = 6;
/// One descending pair that breaks the suit.
const PER_SOFT_BREAK: u32 = 2;
/// One run segment buried above a face-down card.
const PER_BURIED_RUN: u32 = 3;
/// One face-up card outside a clean king run.
const PER_FACE_UP_CARD: u32 = 3;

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

/// The length of the leading run when a king starts it on an empty pile, with nothing face down under it.
fn clean_king_cards(pos: &Position, column: usize, first: Face, leading_len: u32) -> u32 {
    let clean = pos.columns.hidden(column) == 0 && rank(first) == KING;
    if clean { leading_len } else { 0 }
}

fn buried_runs(pos: &Position, column: usize, runs: u32) -> u32 {
    if pos.columns.hidden(column) > 0 {
        runs
    } else {
        0
    }
}

fn scan_column(pos: &Position, column: usize) -> ColumnMetrics {
    let up = pos.columns.face_up(column);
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
    /// remain on the tableau and dealing onto empty columns is disabled.
    pub(super) fn is_dead(&self) -> bool {
        !self.deal_empty && self.stock_len > 0 && self.columns.total_cards() < COLUMNS
    }

    /// Estimated work remaining (lower is closer to a win; zero at a won position).
    pub(super) fn work_left(&self) -> u32 {
        let cards_left = DECK_CARDS - CARDS_PER_RUN * u32::from(self.removed);
        let hidden_total = self.columns.total_hidden();
        let empty = self.columns.empty_count();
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
        PER_CARD_LEFT * cards_left
            + PER_HIDDEN_CARD * hidden_u32
            + PER_RUN * runs
            + PER_STOCK_CARD * stock_len
            + PER_INVERSION * inversions
            + PER_GAP * gaps
            + PER_SOFT_BREAK * soft_breaks
            + PER_BURIED_RUN * buried_runs
            + PER_FACE_UP_CARD * non_king_up
            + empty_penalty
    }
}
