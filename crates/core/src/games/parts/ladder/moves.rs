//! Move generation, and the order of the hint candidates.

use super::{Ladder, LadderRules, Talon, column_refs, foundation_refs};
use crate::games::{index_ref, ranked_hints, transfers_from};
use crate::moves::Move;
use crate::pile::PileRef;

impl<R: LadderRules> Ladder<R> {
    /// Every move the table accepts: the stock move, then each valid transfer of every count from
    /// the waste, every column and every foundation onto every foundation and column.
    pub(super) fn enumerate_moves(&self) -> Vec<Move> {
        let turns = self.talon.as_ref().is_some_and(Talon::can_draw_or_recycle);
        let sources = std::iter::once(PileRef::Waste)
            .chain(column_refs())
            .chain(foundation_refs());
        turns
            .then_some(Move::Stock)
            .into_iter()
            .chain(sources.flat_map(|from| self.transfers_out_of(from)))
            .collect()
    }

    fn transfers_out_of(&self, from: PileRef) -> Vec<Move> {
        transfers_from(
            from,
            self.movable(from).map_or(0, <[_]>::len),
            || foundation_refs().chain(column_refs()),
            |to, count| self.check_transfer(from, to, count).is_ok(),
        )
    }

    /// The hint candidates, best first: the transfers that match the rules of the game, then a
    /// foundation take-back that enables a gain, and last the stock when the game hints it.
    pub(crate) fn suggestions(&self) -> Vec<Move> {
        let moves = self.enumerate_moves();
        let mut ranked = ranked_hints(self, &moves, R::HINT_RULES);
        let take_backs = moves.iter().copied();
        ranked.extend(take_backs.filter(|&mv| self.take_back_enables_gain(mv)));
        if moves.contains(&Move::Stock) && R::hints_stock(self) {
            ranked.push(Move::Stock);
        }
        ranked
    }

    fn take_back_enables_gain(&self, mv: Move) -> bool {
        let Move::Transfer { from, to, count: 1 } = mv else {
            return false;
        };
        let mut next = self.clone();
        from.is_foundation() && next.transfer(from, to, 1).is_ok() && self.gains_onto(&next, to)
    }

    /// Whether the waste, or all face-up cards of a column, fit onto `to` in `next` but not here.
    fn gains_onto(&self, next: &Self, to: PileRef) -> bool {
        let runs = column_refs().zip(self.columns.iter().map(|column| index_ref(column.up.len())));
        std::iter::once((PileRef::Waste, 1))
            .chain(runs)
            .any(|(from, count)| {
                next.check_transfer(from, to, count).is_ok()
                    && self.check_transfer(from, to, count).is_err()
            })
    }
}
