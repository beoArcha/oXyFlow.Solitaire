//! The single [`BOARD_ENTRIES`] table that Possible moves, `Do:` and the guide's `Keys` section
//! all read, together with the shared stock-action naming function [`stock_label_key`]. Adding a
//! board action is one row in [`BOARD_ENTRIES`].

use oxysol_core::{PileRef, PileSnapshot, StockKind, Variant};

use super::super::moves_reasons::Reason;
use crate::action::Action;
use crate::settings::WasteKey;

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
    WasteMoves,
    Runs,
    Undo,
}

impl Requirement {
    /// Whether `variant` satisfies the rule requirement (ignoring live settings such as undo).
    pub(crate) const fn satisfied(self, variant: Variant) -> bool {
        let spec = variant.spec();
        match self {
            Requirement::Always | Requirement::Undo => true,
            Requirement::Stock => spec.stock.is_present(),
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
    pub actions: &'static [Action],
}

/// One row of the single board-actions table read by Possible moves, `Do:` and the guide.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BoardEntry {
    pub action: Action,
    pub requires: Requirement,
    pub label: LabelRule,
    pub(super) reason: ReasonRule,
    pub(super) in_panel: bool,
    pub do_priority: Option<u8>,
    pub guide: Option<GuideRow>,
}

/// Exhaustive lookup of the board entry for `action`, or `None` for non-table actions.
pub(crate) const fn board_entry(action: Action) -> Option<&'static BoardEntry> {
    let index = match action {
        Action::Stock => Some(0),
        Action::Select => Some(1),
        Action::QuickMove => Some(2),
        Action::WasteQuickMove => Some(3),
        Action::Back => Some(4),
        Action::Hint => Some(5),
        Action::Winnable => Some(6),
        Action::Undo => Some(7),
        Action::Redo => Some(8),
        Action::Finish => Some(9),
        Action::Restart => Some(10),
        Action::NewGame => Some(11),
        Action::Up | Action::Down | Action::Left | Action::Right => Some(12),
        Action::RunMore | Action::RunLess => Some(13),
        Action::ZoomIn | Action::ZoomOut | Action::ZoomAuto => Some(14),
        Action::CopySeed => Some(15),
        Action::Rules => Some(16),
        Action::Help => Some(17),
        Action::Guide => Some(18),
        Action::Options => Some(19),
        Action::Pause => Some(20),
        Action::Moves => Some(21),
        Action::FocusNext
        | Action::FocusPrevious
        | Action::PageUp
        | Action::PageDown
        | Action::Home
        | Action::End
        | Action::Quit
        | Action::ForceQuit
        | Action::Dock
        | Action::DockFocus
        | Action::Menu
        | Action::Search
        | Action::ToggleFavourite
        | Action::ToggleUndo
        | Action::ToggleWinnable
        | Action::NextTab
        | Action::PrevTab
        | Action::Listen
        | Action::CheckWinnable
        | Action::CheckAllWinnable => None,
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
