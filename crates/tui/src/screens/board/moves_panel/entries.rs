//! What the board adds to the rows of [`crate::board_entries`] for the possible moves panel: which
//! rows it lists now, their labels, and why an inactive one cannot run.

use oxysol_core::{GameOptions, PileRef, PileSnapshot, Session, StockKind, Variant};

use super::super::BoardScreen;
use super::super::choices::quick;
use super::super::moves::waste_only;
use super::super::moves_reasons::{select_reason, stock_reason, waste_reason};
use crate::board_entries::{LabelRule, Reason, ReasonRule, Requirement, Surface, stock_label_key};
use crate::settings::{QUICK_MOVES_KEY, WasteKey};

/// Whether the panel lists an entry with `requirement` on the board as it is now.
pub(super) fn satisfied_in_panel(
    requirement: Requirement,
    variant: Variant,
    options: GameOptions,
    piles: &[PileSnapshot],
    waste_key: WasteKey,
) -> bool {
    match requirement {
        Requirement::Always | Requirement::Runs | Requirement::Undo => true,
        Requirement::Stock => {
            variant.has_stock()
                && !(options.monte_carlo_auto_close
                    && variant.spec().stock == StockKind::RefillGrid)
                && piles.iter().any(|snapshot| snapshot.pile == PileRef::Stock)
        }
        Requirement::Redeal => variant.has_redeal(),
        Requirement::WasteMoves => variant.spec().waste_moves && waste_key.plays(),
    }
}

impl BoardScreen {
    /// The label of `rule` on the panel, or `None` when the panel leaves the row out: the cursor on
    /// the stock offers the one `Turn stock` row the table already lists.
    pub(super) fn panel_label(&self, session: &Session, rule: LabelRule) -> Option<&'static str> {
        let stock = session.variant().spec().stock;
        let pairs = session.variant().spec().pair_removal;
        match rule {
            LabelRule::Stock => Some(stock_label_key(stock, Surface::Panel)),
            LabelRule::Select if self.pick.is_some() => Some(if pairs {
                "board.moves.label.remove"
            } else {
                "board.moves.label.drop"
            }),
            LabelRule::Select if self.cursor.pile == PileRef::Stock => None,
            LabelRule::Select => Some(if pairs {
                "board.moves.label.pick"
            } else if waste_only(session.variant()) {
                "board.moves.label.to_waste"
            } else {
                "board.moves.label.pick_up"
            }),
            LabelRule::QuickMove if self.drawn.aids.quick_move && self.quick_to_foundation() => {
                Some("board.moves.label.foundation")
            }
            LabelRule::QuickMove => Some(QUICK_MOVES_KEY),
            LabelRule::WasteQuickMove => {
                let display = self.drawn.aids.waste_key.display();
                Some(if self.waste_quick_to_foundation(session) {
                    display.moves_foundation_key
                } else {
                    display.moves_key
                })
            }
            LabelRule::Fixed { panel, .. } => panel,
        }
    }

    /// Why the entry of `rule` cannot run now.
    pub(super) fn reason_for(&self, session: &Session, rule: ReasonRule) -> Reason {
        if session.game().is_won() {
            return Reason::Won;
        }
        let carrying = self.pick.is_some();
        match rule {
            ReasonRule::Stock if carrying => Reason::Carrying,
            ReasonRule::Stock => stock_reason(session),
            ReasonRule::Redeal if carrying => Reason::Carrying,
            ReasonRule::Redeal => Reason::NoRedeals,
            ReasonRule::Select => select_reason(self, session),
            ReasonRule::QuickMove if self.drawn.aids.quick_move => Reason::NoQuick,
            ReasonRule::QuickMove => Reason::QuickOff,
            ReasonRule::WasteQuickMove => waste_reason(self, session),
            ReasonRule::CarryingThen(_) if carrying => Reason::Carrying,
            ReasonRule::CarryingThen(fallback) => fallback,
            ReasonRule::Undo(_) if !self.undo_allowed => Reason::UndoOff,
            ReasonRule::Undo(_) if carrying => Reason::Carrying,
            ReasonRule::Undo(fallback) => fallback,
            ReasonRule::Fixed(reason) => reason,
            ReasonRule::AlwaysActive => Reason::Blocked,
        }
    }

    fn quick_to_foundation(&self) -> bool {
        let best = match &self.pick {
            Some(pick) => quick(&pick.choices),
            None => self
                .candidates(self.cursor.pile, self.cursor.depth)
                .ok()
                .and_then(|(_, found)| quick(&found)),
        };
        best.and_then(|choice| choice.target)
            .is_some_and(PileRef::is_foundation)
    }

    fn waste_quick_to_foundation(&self, session: &Session) -> bool {
        let target = self
            .waste_move(session.legal_moves())
            .and_then(|choice| choice.target);
        target.is_some_and(PileRef::is_foundation)
    }
}
