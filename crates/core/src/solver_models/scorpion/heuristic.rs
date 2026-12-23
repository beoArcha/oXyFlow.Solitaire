//! Work-left estimate for Scorpion-family best-first search (lower is closer to a win, zero at
//! a won position).

use super::position::{Position, RUN_LEN};
use crate::rules::BuildRule;
use crate::solver_models::face::{self, Face, KING, NONE, rank, suit};
use crate::variant::SINGLE_DECK_SIZE;

const DECK: u32 = SINGLE_DECK_SIZE as u32;
const RUN_CARDS: u32 = RUN_LEN as u32;
/// One card not yet collected into a completed king-to-ace run.
const PER_CARD_LEFT: u32 = 24;
/// One face-down card still hidden in a column.
const PER_HIDDEN: u32 = 34;
/// One card still waiting in the stock.
const PER_STOCK: u32 = 12;
/// One card still sitting in a reserve cell.
const PER_RESERVE: u32 = 10;
/// One non-empty column (freeing columns opens room for kings or splits).
const PER_OCCUPIED_COLUMN: u32 = 16;
/// One adjacent face-up pair that does not descend in the same suit.
const PER_BREAK: u32 = 14;
/// Extra penalty for a same-suit inversion where a lower rank sits beneath a higher rank.
const PER_SAME_SUIT_INVERSION: u32 = 10;
/// Extra penalty for each card sitting directly or indirectly above an ace (aces accept nothing).
const PER_CARD_ABOVE_ACE: u32 = 4;
/// One face-up card not part of a clean king-led run at the bottom of a column.
const PER_UNANCHORED_CARD: u32 = 3;
/// Greedy best-first: smooth gradient down to `may_finish` and a win.
pub(super) const PER_STEP_TAKEN: u32 = 0;

struct ColumnWork {
    breaks: u32,
    inversions: u32,
    above_ace: u32,
    clean_king_cards: u32,
}

fn scan_column(position: &Position, column: usize) -> ColumnWork {
    let up = position.columns.face_up(column);
    let Some(&first) = up.first() else {
        return ColumnWork {
            breaks: 0,
            inversions: 0,
            above_ace: 0,
            clean_king_cards: 0,
        };
    };
    let (breaks, inversions, leading) = scan_pairs(up);
    let clean_king_cards = if position.columns.hidden(column) == 0 && rank(first) == KING {
        leading
    } else {
        0
    };
    ColumnWork {
        breaks,
        inversions,
        above_ace: cards_above_aces(up),
        clean_king_cards,
    }
}

fn scan_pairs(up: &[Face]) -> (u32, u32, u32) {
    let mut breaks = 0_u32;
    let mut inversions = 0_u32;
    let mut leading = 1_u32;
    let mut contiguous = true;
    for pair in up.windows(2) {
        if face::fits(BuildRule::DownSameSuit, pair[0], pair[1]) {
            if contiguous {
                leading += 1;
            }
        } else {
            contiguous = false;
            breaks += 1;
            if suit(pair[0]) == suit(pair[1]) && rank(pair[0]) < rank(pair[1]) {
                inversions += 1;
            }
        }
    }
    (breaks, inversions, leading)
}

fn cards_above_aces(up: &[Face]) -> u32 {
    let len = up.len();
    up.iter()
        .enumerate()
        .filter(|(_, card)| rank(**card) == 0)
        .map(|(at, _)| u32::try_from(len - 1 - at).unwrap_or(0))
        .sum()
}

impl Position {
    pub(super) fn work_left(&self) -> u32 {
        let cards_left = DECK.saturating_sub(RUN_CARDS * self.collected_count());
        let hidden = u32::try_from(self.columns.total_hidden()).unwrap_or(0);
        let reserves = self.reserves[..self.reserve_count]
            .iter()
            .filter(|&&card| card != NONE)
            .count();
        let tableau: u32 = (0..self.active_columns)
            .map(|column| self.column_work(column))
            .sum();
        PER_CARD_LEFT * cards_left
            + PER_HIDDEN * hidden
            + PER_STOCK * u32::from(self.stock_len)
            + PER_RESERVE * u32::try_from(reserves).unwrap_or(0)
            + tableau
    }

    fn column_work(&self, column: usize) -> u32 {
        if self.columns.is_empty(column) {
            return 0;
        }
        let up_len = u32::try_from(self.columns.face_up(column).len()).unwrap_or(0);
        let metrics = scan_column(self, column);
        let unanchored = up_len.saturating_sub(metrics.clean_king_cards);
        PER_OCCUPIED_COLUMN
            + PER_BREAK * metrics.breaks
            + PER_SAME_SUIT_INVERSION * metrics.inversions
            + PER_CARD_ABOVE_ACE * metrics.above_ace
            + PER_UNANCHORED_CARD * unanchored
    }
}
