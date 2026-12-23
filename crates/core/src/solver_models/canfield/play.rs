//! State transitions of Canfield: the plays, the refill of an emptied column and the safe moves.

use super::position::{COLUMNS, DRAW_ONE, Position, RESERVE};
use super::steps::Step;
use crate::moves::Move;
use crate::pile::PileRef;
use crate::rules::is_red_suit;
use crate::solver_models::board::{Dest, Foundations, play_up, play_waste, tableau, transfer};
use crate::solver_models::face::{Face, RANKS, is_red, rank};
use crate::solver_models::search::MoveSink;

/// Whether `card` may go home at once without losing a win, wherever it lies. Foundations never
/// give a card back, so a card is of use in a column only as a base for the two cards that go on
/// it, and one of these must hold:
///
/// - both of those cards are home (for a base card they are the last cards of their suits);
/// - every card at least two ranks below `card` is home. Then nothing can lie on those two cards,
///   and each of them can go home whenever it could go onto `card`. A card one above the base is
///   left out, because the last cards of a suit can lie on a base card.
///
/// When `card` was alone in its column, the reserve card that fills the column early is as free
/// there as on the reserve, so every later refill finds the same cards.
pub(super) fn is_safe(foundations: &Foundations, card: Face) -> bool {
    let heights = foundations.heights();
    let own_rank = rank(card);
    let bases_nothing = (0..)
        .zip(heights)
        .filter(|&(other, _)| is_red_suit(other) != is_red(card))
        .all(|(_, height)| height >= if own_rank == 0 { RANKS } else { own_rank });
    bases_nothing || (own_rank > 1 && heights.into_iter().all(|height| height + 1 >= own_rank))
}

impl Position {
    pub(super) fn apply_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        self.play(step, sink);
        self.settle_with(sink);
    }

    pub(super) fn settle_with(&mut self, sink: &mut impl MoveSink) {
        while let Some(step) = self.safe_step() {
            self.play(step, sink);
        }
    }

    /// A safe card on top of the waste, of the reserve or of a column. The waste counts only when
    /// one card is turned at a time: otherwise a play shifts what the later draws bring up.
    fn safe_step(&self) -> Option<Step> {
        let goes = |card: Option<Face>| {
            card.is_some_and(|card| {
                self.foundations.accepts(card) && is_safe(&self.foundations, card)
            })
        };
        if self.draw == DRAW_ONE && goes(self.talon.waste_top()) {
            return Some(Step::Talon {
                draws: 0,
                to: Dest::Foundation,
            });
        }
        if goes(self.reserve_top()) {
            return Some(Step::Reserve {
                to: Dest::Foundation,
            });
        }
        (0..COLUMNS)
            .find(|&column| goes(self.columns.top(column)))
            .and_then(|column| u8::try_from(column).ok())
            .map(|from| Step::Up { from })
    }

    pub(super) fn play(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Run { from, to, count } => {
                let (from, to) = (usize::from(from), usize::from(to));
                sink.emit(|| transfer(tableau(from), tableau(to), count));
                self.columns.move_top(from, to, count);
                self.refill(from);
            }
            Step::Up { from } => {
                let from = usize::from(from);
                play_up(&mut self.columns, &mut self.foundations, from, sink);
                self.refill(from);
            }
            Step::Reserve { to } => self.play_reserve(to, sink),
            Step::Talon { draws, to } => self.play_talon(draws, to, sink),
        }
    }

    /// The top reserve card fills a column as soon as it is empty; the engine does it within the
    /// move that emptied the column, so there is no move of its own.
    fn refill(&mut self, column: usize) {
        if self.columns.is_empty(column)
            && let Some(card) = self.take_reserve()
        {
            self.columns.push(column, card);
        }
    }

    fn take_reserve(&mut self) -> Option<Face> {
        let card = self.reserve_top()?;
        self.reserve_len -= 1;
        Some(card)
    }

    fn play_reserve(&mut self, to: Dest, sink: &mut impl MoveSink) {
        let Some(card) = self.take_reserve() else {
            return;
        };
        let target: PileRef = match to {
            Dest::Foundation => self.foundations.pile_for(card),
            Dest::Column(column) => PileRef::Tableau(column),
        };
        sink.emit(|| transfer(RESERVE, target, 1));
        match to {
            Dest::Foundation => self.foundations.place(card),
            Dest::Column(column) => self.columns.push(usize::from(column), card),
        }
    }

    fn play_talon(&mut self, draws: u8, to: Dest, sink: &mut impl MoveSink) {
        for _ in 0..draws {
            sink.emit(|| Move::Stock);
            self.talon.draw_redeal(self.draw);
        }
        play_waste(
            &mut self.talon,
            &mut self.foundations,
            &mut self.columns,
            to,
            sink,
        );
    }
}
