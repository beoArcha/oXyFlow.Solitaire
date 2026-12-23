//! Move ordering scores for the Scorpion family (higher is tried first).

use super::super::position::{Position, RUN_LEN};
use super::Step;
use crate::rules::BuildRule;
use crate::solver_models::face::{self, Face, KING, rank};

/// Completing a king-to-ace run immediately removes 13 cards.
const COMPLETE_RUN_SCORE: u32 = 1200;
/// Base score for uncovering a face-down card.
const REVEAL_BASE_SCORE: u32 = 900;
/// Bonus per face-down card left in the column uncovered.
const PER_HIDDEN_BONUS: u32 = 25;
/// Emptying a whole column onto its suit parent.
const EMPTY_COLUMN_SCORE: u32 = 750;
/// Building onto a same-suit parent in a non-empty column.
const BUILD_ON_SUIT_SCORE: u32 = 600;
/// Playing a reserve card onto its suit parent.
const RESERVE_TO_SUIT_SCORE: u32 = 580;
/// Playing a reserve king onto an empty column.
const RESERVE_TO_EMPTY_SCORE: u32 = 420;
/// Moving a king group into an empty column to anchor a clean run.
const KING_TO_EMPTY_SCORE: u32 = 500;
/// Splitting a non-king group into an empty column (Wasp).
const SPLIT_TO_EMPTY_SCORE: u32 = 300;
/// Dealing the three stock cards is tried after direct improvements.
const DEAL_SCORE: u32 = 150;

impl Position {
    pub(super) fn score_step(&self, step: Step) -> u32 {
        match step {
            Step::Deal => DEAL_SCORE,
            Step::Reserve { cell, to } => self.score_reserve(usize::from(cell), usize::from(to)),
            Step::Group { from, to, count } => {
                self.score_group(usize::from(from), usize::from(to), usize::from(count))
            }
        }
    }

    fn score_reserve(&self, slot: usize, to: usize) -> u32 {
        let card = self.reserves[slot];
        if self.completes_with(to, &[card]) {
            return COMPLETE_RUN_SCORE;
        }
        if self.columns.is_empty(to) {
            RESERVE_TO_EMPTY_SCORE
        } else {
            RESERVE_TO_SUIT_SCORE
        }
    }

    fn score_group(&self, from: usize, to: usize, count: usize) -> u32 {
        let up = self.columns.face_up(from);
        let Some(start) = up.len().checked_sub(count) else {
            return 0;
        };
        let group = &up[start..];
        if self.completes_with(to, group) {
            return COMPLETE_RUN_SCORE;
        }
        let hidden = self.columns.hidden(from);
        if start == 0 && hidden > 0 {
            return REVEAL_BASE_SCORE + PER_HIDDEN_BONUS * u32::from(hidden);
        }
        if self.columns.is_empty(to) {
            return empty_target_score(group[0]);
        }
        if start == 0 {
            EMPTY_COLUMN_SCORE
        } else {
            BUILD_ON_SUIT_SCORE
        }
    }

    fn completes_with(&self, to: usize, added: &[Face]) -> bool {
        let existing = self.columns.face_up(to);
        if existing.len() + added.len() < RUN_LEN {
            return false;
        }
        let added_run = descending_tail_len(added);
        if added_run == RUN_LEN && rank(added[added.len() - RUN_LEN]) == KING {
            return true;
        }
        if added_run < added.len() || existing.is_empty() {
            return false;
        }
        let Some(&top) = existing.last() else {
            return false;
        };
        if !face::fits(BuildRule::DownSameSuit, top, added[0]) {
            return false;
        }
        let existing_run = descending_tail_len(existing);
        existing_run + added_run >= RUN_LEN && rank(added[added.len() - 1]) == 0
    }
}

fn empty_target_score(bottom: Face) -> u32 {
    if rank(bottom) == KING {
        KING_TO_EMPTY_SCORE
    } else {
        SPLIT_TO_EMPTY_SCORE
    }
}

fn descending_tail_len(cards: &[Face]) -> usize {
    if cards.is_empty() {
        return 0;
    }
    let linked = cards
        .windows(2)
        .rev()
        .take_while(|pair| face::fits(BuildRule::DownSameSuit, pair[0], pair[1]))
        .count();
    linked + 1
}
