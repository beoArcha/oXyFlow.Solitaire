//! State transitions, automatic run collection and forced-finish detection for the Scorpion
//! family.

use super::position::{MAX_STOCK, Position, RUN_LEN};
use super::steps::Step;
use crate::moves::Move;
use crate::rules::BuildRule;
use crate::solver_models::board::{cell, tableau, transfer};
use crate::solver_models::face::{self, Face, KING, NONE, rank, suit};
use crate::solver_models::search::MoveSink;

const RUN_CARDS: u8 = RUN_LEN as u8;

pub(super) fn is_complete_run(cards: &[Face]) -> bool {
    cards.len() == RUN_LEN
        && rank(cards[0]) == KING
        && cards
            .windows(2)
            .all(|pair| face::fits(BuildRule::DownSameSuit, pair[0], pair[1]))
}

impl Position {
    pub(super) fn apply_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Deal => self.deal_stock(sink),
            Step::Reserve { cell: slot, to } => {
                self.play_reserve(usize::from(slot), usize::from(to), sink);
            }
            Step::Group { from, to, count } => {
                self.play_group(usize::from(from), usize::from(to), count, sink);
            }
        }
    }

    fn deal_stock(&mut self, sink: &mut impl MoveSink) {
        sink.emit(|| Move::Stock);
        let deal_count = MAX_STOCK.min(self.active_columns);
        for column in 0..deal_count {
            if self.stock_len == 0 {
                break;
            }
            self.stock_len -= 1;
            let card = self.stock[usize::from(self.stock_len)];
            self.columns.push(column, card);
        }
        for column in 0..deal_count {
            self.collect_run(column);
        }
    }

    fn play_reserve(&mut self, slot: usize, to: usize, sink: &mut impl MoveSink) {
        let card = self.reserves[slot];
        if card == NONE {
            return;
        }
        sink.emit(|| transfer(cell(slot), tableau(to), 1));
        self.reserves[slot] = NONE;
        self.columns.push(to, card);
        self.collect_run(to);
    }

    fn play_group(&mut self, from: usize, to: usize, count: u8, sink: &mut impl MoveSink) {
        sink.emit(|| transfer(tableau(from), tableau(to), count));
        self.columns.move_top(from, to, count);
        self.collect_run(to);
    }

    fn collect_run(&mut self, column: usize) {
        let up = self.columns.face_up(column);
        let Some(start) = up.len().checked_sub(RUN_LEN) else {
            return;
        };
        let run = &up[start..];
        if is_complete_run(run) {
            let run_suit = suit(run[0]);
            self.columns.drop_top(column, RUN_CARDS);
            self.collected_mask |= 1_u8 << run_suit;
        }
    }

    /// True whenever the engine's `forced_finish` is guaranteed to win the game: no stock or
    /// reserve cards remain and every column is a single face-up descending same-suit run.
    pub(super) fn may_finish(&self) -> bool {
        self.stock_len == 0
            && self.reserves[..self.reserve_count]
                .iter()
                .all(|&card| card == NONE)
            && (0..self.active_columns).all(|column| self.is_single_run(column))
    }

    fn is_single_run(&self, column: usize) -> bool {
        let cards = self.columns.cards(column);
        self.columns.hidden(column) == 0
            && cards.len() < RUN_LEN
            && cards
                .windows(2)
                .all(|pair| face::fits(BuildRule::DownSameSuit, pair[0], pair[1]))
    }
}
