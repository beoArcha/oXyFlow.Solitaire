//! Move generation, hints and forced finish of La Belle Lucie.

use super::{BelleLucie, FANS, FOUNDATIONS};
use crate::game::MerciState;
use crate::games::finish::{first_to_foundation, greedy_finish};
use crate::games::{index_ref, ranked_hints};
use crate::moves::Move;
use crate::pile::PileRef;

type HintRule = fn(&BelleLucie, PileRef, PileRef, u8) -> bool;

const HINT_RULES: [HintRule; 2] = [BelleLucie::to_foundation, BelleLucie::to_fan];

fn fan_refs() -> impl Iterator<Item = PileRef> {
    (0..FANS).map(|i| PileRef::Tableau(index_ref(i)))
}

fn targets() -> impl Iterator<Item = PileRef> {
    let foundations = (0..FOUNDATIONS).map(|i| PileRef::Foundation(index_ref(i)));
    foundations.chain(fan_refs())
}

impl BelleLucie {
    /// Every move [`BelleLucie::execute`] accepts.
    pub(super) fn enumerate_moves(&self) -> Vec<Move> {
        let mut moves = Vec::new();
        if self.redeals.can_redeal() {
            moves.push(Move::Redeal);
        }
        for from in fan_refs() {
            for to in targets() {
                if self.check_transfer(from, to, 1).is_ok() {
                    moves.push(Move::Transfer { from, to, count: 1 });
                }
            }
        }
        if self.merci_state() == Some(MerciState::Available) {
            self.push_merci_moves(&mut moves);
        }
        moves
    }

    fn push_merci_moves(&self, moves: &mut Vec<Move>) {
        for i in 0..FANS {
            let Some(fan) = self.fans.fan(i) else {
                continue;
            };
            let from = PileRef::Tableau(index_ref(i));
            for idx in 0..fan.len().saturating_sub(1) {
                let index = index_ref(idx);
                for to in targets() {
                    if self.check_extract(from, index, to).is_ok() {
                        moves.push(Move::Extract { from, index, to });
                    }
                }
            }
        }
    }

    /// Ranked hint candidates: regular moves to foundations first, then fan-to-fan builds, then
    /// merci moves (foundation first), and finally a redeal when nothing else is suggested.
    pub(super) fn suggestions(&self) -> Vec<Move> {
        let moves = self.enumerate_moves();
        let mut ranked = ranked_hints(self, &moves, &HINT_RULES);
        let merci_foundations = moves.iter().copied().filter(|mv| {
            matches!(
                mv,
                Move::Extract {
                    to: PileRef::Foundation(_),
                    ..
                }
            )
        });
        let merci_fans = moves.iter().copied().filter(|mv| {
            matches!(
                mv,
                Move::Extract {
                    to: PileRef::Tableau(_),
                    ..
                }
            )
        });
        ranked.extend(merci_foundations);
        ranked.extend(merci_fans);
        if moves.contains(&Move::Redeal) {
            ranked.push(Move::Redeal);
        }
        ranked
    }

    /// Greedily plays top-card foundation moves; returns `Some` only when that empties all fans.
    pub(super) fn finishing_moves(&self) -> Option<Vec<Move>> {
        greedy_finish(self, |game| first_to_foundation(&game.enumerate_moves()))
    }

    fn to_foundation(&self, _from: PileRef, to: PileRef, _count: u8) -> bool {
        to.is_foundation()
    }

    fn to_fan(&self, _from: PileRef, to: PileRef, _count: u8) -> bool {
        to.is_tableau()
    }
}
