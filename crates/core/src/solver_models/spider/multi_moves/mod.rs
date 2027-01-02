//! Move scoring and pruning for the 2- and 4-suit Spider search.

mod score;

use super::position::{COLUMNS, Position};
use super::steps::Step;
use crate::solver_models::face::{Face, suit};
use crate::solver_models::search::StepBuf;
use score::classify_run_score;

const DEAL_SCORE: u32 = 150;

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
        out.push_scored(DEAL_SCORE, Step::Deal);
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
                out.push_scored(score, Step::run(from, to, count));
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

/// A whole all-face-up column onto an empty one only swaps two columns. While the stock still deals
/// onto them even that could matter, but this search may miss a win: it never proves a loss.
fn only_swaps_columns(pos: &Position, from: usize, count: usize) -> bool {
    count == pos.columns.len(from) && pos.columns.hidden(from) == 0
}
