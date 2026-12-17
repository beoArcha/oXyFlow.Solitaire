//! Scoring heuristics for 2- and 4-suit Spider pruned search.

use super::super::position::{COLUMNS, Position, RUN};
use crate::solver::face::{Face, rank};

const COMPLETE_RUN_SCORE: u32 = 4000;
const WHOLE_JOIN_BASE: u32 = 2000;
const WHOLE_JOIN_CHAIN_WEIGHT: u32 = 20;
const REVEAL_BASE: u32 = 1500;
const EMPTY_SOURCE_SCORE: u32 = 1100;
const PARTIAL_JOIN_BASE: u32 = 900;
const PARTIAL_JOIN_CHAIN_WEIGHT: u32 = 10;
const EMPTY_TARGET_SCORE: u32 = 300;
const REVEAL_BONUS: u32 = 300;
const EMPTY_BONUS: u32 = 200;
const SEQUENCE_OFF_SUIT_SCORE: u32 = 100;
const LOWER_OFF_SUIT_SCORE: u32 = 450;
const HIGHER_OFF_SUIT_SCORE: u32 = 350;

#[expect(
    clippy::too_many_arguments,
    reason = "run scoring reads already-computed column context without reallocating"
)]
pub(super) fn classify_run_score(
    pos: &Position,
    from: usize,
    to: usize,
    start: usize,
    count: usize,
    is_whole: bool,
    joins: bool,
    card: Face,
    run_lens: &[usize; COLUMNS],
) -> u32 {
    let (reveals, empties) = move_gains(pos, from, start);
    if joins {
        join_score(pos, from, run_lens[to] + count, is_whole, reveals, empties)
    } else if reveals {
        REVEAL_BASE + u32::from(pos.columns.hidden(from))
    } else if empties {
        EMPTY_SOURCE_SCORE
    } else if pos.columns.is_empty(to) {
        EMPTY_TARGET_SCORE
    } else {
        base_off_suit_score(pos, from, start, card)
    }
}

/// The score of a move onto its own suit: a completed run first, then a whole run, a reveal, an
/// emptied column, and the plain join last.
fn join_score(
    pos: &Position,
    from: usize,
    chain: usize,
    is_whole: bool,
    reveals: bool,
    empties: bool,
) -> u32 {
    if chain >= RUN {
        COMPLETE_RUN_SCORE
    } else if is_whole {
        WHOLE_JOIN_BASE
            + WHOLE_JOIN_CHAIN_WEIGHT * u32::try_from(chain).unwrap_or(0)
            + bonus(reveals, empties)
    } else if reveals {
        REVEAL_BASE + u32::from(pos.columns.hidden(from))
    } else if empties {
        EMPTY_SOURCE_SCORE
    } else {
        PARTIAL_JOIN_BASE + PARTIAL_JOIN_CHAIN_WEIGHT * u32::try_from(chain).unwrap_or(0)
    }
}

/// What the move achieves on the source column: a face-down card turned over, the column emptied.
fn move_gains(pos: &Position, from: usize, start: usize) -> (bool, bool) {
    let hidden = usize::from(pos.columns.hidden(from));
    (start == hidden && hidden > 0, start == 0 && hidden == 0)
}

fn bonus(reveals: bool, empties: bool) -> u32 {
    u32::from(reveals) * REVEAL_BONUS + u32::from(empties) * EMPTY_BONUS
}

fn base_off_suit_score(pos: &Position, from: usize, start: usize, card: Face) -> u32 {
    let beneath = pos.columns.cards(from)[start - 1];
    if rank(beneath) == rank(card) + 1 {
        SEQUENCE_OFF_SUIT_SCORE
    } else if rank(beneath) < rank(card) {
        LOWER_OFF_SUIT_SCORE
    } else {
        HIGHER_OFF_SUIT_SCORE
    }
}
