use super::position::Position;
use super::{Dest, Step};
use crate::moves::Move;
use crate::rules::BuildRule;
use crate::solver_models::board::{
    Foundations, SUITS, play_down, play_up, play_waste, settle_foundations, tableau, transfer,
};
use crate::solver_models::face::{self, Face, RANKS, rank};
use crate::solver_models::search::MoveSink;

/// The cards one rank away from `card`, the only ones a building rule can put next to it.
fn neighbours(card: Face) -> impl Iterator<Item = Face> {
    [rank(card).checked_sub(1), Some(rank(card) + 1)]
        .into_iter()
        .flatten()
        .filter(|&near| near < RANKS)
        .flat_map(|near| (0..SUITS as u8).map(move |suit| suit * RANKS + near))
}

/// Whether every card that could be built onto `base` is home, not counting `except`.
fn hosts_nothing(build: BuildRule, home: &Foundations, base: Face, except: Face) -> bool {
    neighbours(base)
        .all(|other| home.holds(other) || other == except || !face::fits(build, base, other))
}

/// A card may go to its foundation for good when every card that could be built onto it is home
/// and would never have to come back: every card that could be built onto those is home too.
/// Being next on its foundation is not enough for the latter, as it is in Klondike: here
/// a card moves with any cards on top of it, so it may need a base before it can go home.
pub(super) fn is_safe(build: BuildRule, home: &Foundations, card: Face) -> bool {
    hosts_nothing(build, home, card, card)
        && neighbours(card)
            .filter(|&near| face::fits(build, card, near))
            .all(|near| hosts_nothing(build, home, near, card))
}

impl Position {
    pub(super) fn settle_with(&mut self, sink: &mut impl MoveSink) {
        let build = self.build();
        settle_foundations(
            &mut self.foundations,
            &mut self.columns,
            &mut self.talon,
            true,
            |home, card| is_safe(build, home, card),
            sink,
        );
    }

    fn play(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Group { from, to, count } => {
                let (from, to) = (usize::from(from), usize::from(to));
                sink.emit(|| transfer(tableau(from), tableau(to), count));
                self.columns.move_top(from, to, count);
            }
            Step::Up { from } => play_up(
                &mut self.columns,
                &mut self.foundations,
                usize::from(from),
                sink,
            ),
            Step::Talon { draws, to } => self.play_talon(draws, to, sink),
            Step::Down { suit, to } => play_down(
                &mut self.foundations,
                &mut self.columns,
                suit,
                usize::from(to),
                sink,
            ),
        }
    }

    fn play_talon(&mut self, draws: u8, to: Dest, sink: &mut impl MoveSink) {
        for _ in 0..draws {
            sink.emit(|| Move::Stock);
            self.talon.draw();
        }
        play_waste(
            &mut self.talon,
            &mut self.foundations,
            &mut self.columns,
            to,
            sink,
        );
    }

    pub(super) fn apply_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        self.play(step, sink);
        self.settle_with(sink);
    }

    /// The engine move of a direct step; talon plays carry their draws separately.
    #[cfg(test)]
    pub(super) fn engine_move(&self, step: Step) -> Option<Move> {
        let mut moves = Vec::new();
        let mut copy = self.clone();
        copy.play(step, &mut moves);
        moves.pop()
    }
}
