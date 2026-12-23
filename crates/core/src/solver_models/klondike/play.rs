use super::position::{DRAW_ONE, Position, SUITS};
use super::{Dest, Step};
use crate::moves::Move;
use crate::solver_models::board::{
    Foundations, play_down, play_up, play_waste, settle_foundations, tableau, transfer,
};
use crate::solver_models::face::{Face, rank, suit};
use crate::solver_models::search::MoveSink;

/// A card of rank `r`, ace = 0, is safe only when the other foundation of its color holds at least
/// `r - PARTNER_LAG` cards. The one card it then lacks that could still be stacked there is its next
/// one, which can always go home instead.
const PARTNER_LAG: u8 = 2;

/// A card may stay on its foundation for good when no winning line needs it as a base. Foundation
/// cards can come back, so "both cards that fit on it are home" is not enough: one of them returns
/// to host the other card of this color two ranks down, unless that one needs no base itself.
pub(super) fn is_safe(foundations: &Foundations, card: Face) -> bool {
    let heights = foundations.heights();
    let needed = rank(card);
    let own = usize::from(suit(card));
    let partner = SUITS - 1 - own;
    needed <= 1
        || (heights[partner] + PARTNER_LAG >= needed
            && (0..SUITS)
                .filter(|&s| s != own && s != partner)
                .all(|s| heights[s] >= needed))
}

impl Position {
    pub(super) fn settle_with(&mut self, sink: &mut impl MoveSink) {
        settle_foundations(
            &mut self.foundations,
            &mut self.columns,
            &mut self.talon,
            self.draw == DRAW_ONE,
            is_safe,
            sink,
        );
    }

    pub(super) fn apply_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        self.play(step, sink);
        self.settle_with(sink);
    }

    fn play(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Run { from, to, count } => {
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

    /// The engine move of a direct step; talon plays carry their draws separately.
    #[cfg(test)]
    pub(super) fn engine_move(&self, step: Step) -> Option<Move> {
        let mut moves = Vec::new();
        let mut copy = self.clone();
        copy.play(step, &mut moves);
        moves.pop()
    }
}
