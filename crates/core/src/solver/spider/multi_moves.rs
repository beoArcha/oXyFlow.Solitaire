//! Move scoring and pruning for the 2- and 4-suit Spider search.

use super::position::{COLUMNS, Position, RUN};
use super::steps::Step;
use crate::solver::face::{Face, rank, suit};
use crate::solver::search::StepBuf;

fn index(value: usize) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

/// Collects the top `cap` pruned transfer moves by heuristic score, plus `Deal` if legal.
pub(super) fn collect_pruned_moves(pos: &Position, cap: usize, out: &mut StepBuf<Step>) {
    out.clear();
    let first_empty = pos.first_empty_column();
    let mut run_lens = [0usize; COLUMNS];
    for (col, slot) in run_lens.iter_mut().enumerate() {
        *slot = pos.run_len(col);
    }
    for from in 0..COLUMNS {
        if pos.columns.is_empty(from) {
            continue;
        }
        collect_from_column(pos, from, &run_lens, first_empty, out);
    }
    out.sort_desc_unstable();
    out.truncate(cap);
    if pos.can_deal() {
        out.push_scored(150, Step::Deal);
    }
}

fn collect_from_column(
    pos: &Position,
    from: usize,
    run_lens: &[usize; COLUMNS],
    first_empty: Option<usize>,
    out: &mut StepBuf<Step>,
) {
    let max_run = run_lens[from];
    let cards = pos.columns.cards(from);
    for count in 1..=max_run {
        let start = cards.len() - count;
        let card = cards[start];
        let is_whole = count == max_run;
        for to in 0..COLUMNS {
            if to == from || !pos.accepts(to, card) {
                continue;
            }
            if let Some(score) =
                score_candidate(pos, from, to, start, count, is_whole, run_lens, first_empty)
            {
                out.push_scored(
                    score,
                    Step::Run {
                        from: index(from),
                        to: index(to),
                        count: index(count),
                    },
                );
            }
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "move scoring reads already-computed run context without reallocating"
)]
fn score_candidate(
    pos: &Position,
    from: usize,
    to: usize,
    start: usize,
    count: usize,
    is_whole: bool,
    run_lens: &[usize; COLUMNS],
    first_empty: Option<usize>,
) -> Option<u32> {
    let to_empty = pos.columns.is_empty(to);
    if to_empty && first_empty != Some(to) {
        return None;
    }
    if to_empty && only_swaps_columns(pos, from, count) {
        return None;
    }
    let card: Face = pos.columns.cards(from)[start];
    let joins = pos.top(to).is_some_and(|top| suit(top) == suit(card));
    if !is_whole && !joins {
        return None;
    }
    Some(classify_run_score(
        pos, from, to, start, count, is_whole, joins, card, run_lens,
    ))
}

/// A whole all-face-up column onto an empty one only swaps two columns.
fn only_swaps_columns(pos: &Position, from: usize, count: usize) -> bool {
    count == pos.columns.len(from) && pos.columns.hidden(from) == 0
}

#[expect(
    clippy::too_many_arguments,
    reason = "run scoring reads already-computed column context without reallocating"
)]
fn classify_run_score(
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
        1500 + u32::from(pos.columns.hidden(from))
    } else if empties {
        1100
    } else if pos.columns.is_empty(to) {
        300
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
        4000
    } else if is_whole {
        2000 + 20 * u32::try_from(chain).unwrap_or(0) + bonus(reveals, empties)
    } else if reveals {
        1500 + u32::from(pos.columns.hidden(from))
    } else if empties {
        1100
    } else {
        900 + 10 * u32::try_from(chain).unwrap_or(0)
    }
}

/// What the move achieves on the source column: a face-down card turned over, the column emptied.
fn move_gains(pos: &Position, from: usize, start: usize) -> (bool, bool) {
    let hidden = usize::from(pos.columns.hidden(from));
    (start == hidden && hidden > 0, start == 0 && hidden == 0)
}

fn bonus(reveals: bool, empties: bool) -> u32 {
    u32::from(reveals) * 300 + u32::from(empties) * 200
}

fn base_off_suit_score(pos: &Position, from: usize, start: usize, card: Face) -> u32 {
    let beneath = pos.columns.cards(from)[start - 1];
    if rank(beneath) == rank(card) + 1 {
        100
    } else if rank(beneath) < rank(card) {
        450
    } else {
        350
    }
}
