//! The single [`BOARD_ENTRIES`] table that Possible moves, `Do:` and the guide's `Keys` section
//! all read, together with the shared stock-action naming function [`stock_label_key`]. Adding a
//! board action is one row in [`BOARD_ENTRIES`], its arm in [`board_entry`], plus its label and
//! its reason on the panel.

use oxysol_core::{PileRef, PileSnapshot, Session, StockKind, Variant};

use super::super::BoardScreen;
use super::super::choices::quick;
use super::super::moves_reasons::{Reason, select_reason, stock_reason, waste_reason};
use crate::action::{BoardCommand, BoardInput, Nav};
use crate::settings::{QUICK_MOVES_KEY, WasteKey};

mod table;

pub(crate) use table::BOARD_ENTRIES;

/// The three board surfaces that display board actions with their own casing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Surface {
    Panel,
    Do,
    Guide,
}

/// When a board entry applies to the active game and settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Requirement {
    Always,
    Stock,
    Redeal,
    WasteMoves,
    Runs,
    Undo,
}

impl Requirement {
    /// Whether `variant` satisfies the rule requirement (ignoring live settings such as undo).
    pub(crate) fn satisfied(self, variant: Variant) -> bool {
        let spec = variant.spec();
        match self {
            Requirement::Always | Requirement::Undo => true,
            Requirement::Stock => spec.stock.is_present(),
            Requirement::Redeal => spec.has_redeal,
            Requirement::WasteMoves => spec.waste_moves,
            Requirement::Runs => spec.runs,
        }
    }

    pub(super) fn satisfied_in_panel(
        self,
        variant: Variant,
        piles: &[PileSnapshot],
        waste_key: WasteKey,
    ) -> bool {
        match self {
            Requirement::Always | Requirement::Runs | Requirement::Undo => true,
            Requirement::Stock => {
                variant.has_stock() && piles.iter().any(|snapshot| snapshot.pile == PileRef::Stock)
            }
            Requirement::Redeal => variant.has_redeal(),
            Requirement::WasteMoves => variant.spec().waste_moves && waste_key.plays(),
        }
    }
}

/// How a board entry chooses its localization key on each surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LabelRule {
    Stock,
    Select,
    QuickMove,
    WasteQuickMove,
    Fixed {
        panel: Option<&'static str>,
        do_row: Option<&'static str>,
        guide: Option<&'static str>,
    },
}

/// How an inactive Possible moves entry explains why it cannot run now.
#[derive(Debug, Clone, Copy)]
pub(super) enum ReasonRule {
    Stock,
    Redeal,
    Select,
    QuickMove,
    WasteQuickMove,
    CarryingThen(Reason),
    Undo(Reason),
    Fixed(Reason),
    AlwaysActive,
}

/// How a board entry appears in the guide panel's `Keys` section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GuideRow {
    pub order: u8,
    pub actions: &'static [BoardInput],
}

/// One row of the single board-actions table read by Possible moves, `Do:` and the guide.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BoardEntry {
    pub action: BoardInput,
    pub requires: Requirement,
    pub label: LabelRule,
    pub(super) reason: ReasonRule,
    pub(super) in_panel: bool,
    pub do_priority: Option<u8>,
    pub guide: Option<GuideRow>,
}

/// Exhaustive lookup of the board entry for `action`, or `None` for non-table actions.
pub(crate) const fn board_entry(action: BoardInput) -> Option<&'static BoardEntry> {
    let index = match action {
        BoardInput::Nav(nav) => match nav {
            Nav::Select => Some(1),
            Nav::Back => Some(4),
            Nav::Up | Nav::Down | Nav::Left | Nav::Right => Some(12),
            Nav::Rules => Some(16),
            Nav::Help => Some(17),
            Nav::FocusNext
            | Nav::FocusPrevious
            | Nav::PageUp
            | Nav::PageDown
            | Nav::Home
            | Nav::End
            | Nav::Quit
            | Nav::ForceQuit => None,
        },
        BoardInput::Command(cmd) => match cmd {
            BoardCommand::Stock => Some(0),
            BoardCommand::Redeal => Some(24),
            BoardCommand::QuickMove => Some(2),
            BoardCommand::WasteQuickMove => Some(3),
            BoardCommand::Hint => Some(5),
            BoardCommand::BestMove => Some(23),
            BoardCommand::Winnable => Some(6),
            BoardCommand::Undo => Some(7),
            BoardCommand::Redo => Some(8),
            BoardCommand::Finish => Some(9),
            BoardCommand::Restart => Some(10),
            BoardCommand::NewGame => Some(11),
            BoardCommand::RunMore | BoardCommand::RunLess => Some(13),
            BoardCommand::ZoomIn | BoardCommand::ZoomOut | BoardCommand::ZoomAuto => Some(14),
            BoardCommand::CopySeed => Some(15),
            BoardCommand::Guide => Some(18),
            BoardCommand::Options => Some(19),
            BoardCommand::Pause => Some(20),
            BoardCommand::Moves => Some(21),
            BoardCommand::Export => Some(22),
            BoardCommand::Menu => None,
        },
    };
    match index {
        Some(index) => Some(&BOARD_ENTRIES[index]),
        None => None,
    }
}

/// The single localization-key source for the stock action across Possible moves, `Do:` and the guide.
pub(crate) const fn stock_label_key(stock: StockKind, surface: Surface) -> &'static str {
    match (stock, surface) {
        (StockKind::DealRows, Surface::Panel) => "board.moves.label.deal",
        (StockKind::DealRows, Surface::Do) => "board.action.deal_row",
        (StockKind::DealRows, Surface::Guide) => "board.guide.deal_row",
        (StockKind::DrawToWaste | StockKind::None, Surface::Panel) => {
            "board.moves.label.turn_stock"
        }
        (StockKind::DrawToWaste | StockKind::None, Surface::Do) => "board.action.turn_stock",
        (StockKind::DrawToWaste | StockKind::None, Surface::Guide) => "board.guide.stock",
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
