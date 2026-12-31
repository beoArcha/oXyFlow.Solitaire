//! The single [`BOARD_ENTRIES`] table that Possible moves, `Do:` and the guide's `Keys` section
//! all read, together with the shared stock-action naming function [`stock_label_key`]. Adding a
//! board action is one row in [`BOARD_ENTRIES`], its arm in [`board_entry`], plus its label and
//! its reason on the panel. The module knows no screen and no widget, so both can read it.

use oxysol_core::{StockKind, Variant};

use crate::action::{BoardCommand, BoardInput, Nav};

pub(crate) mod priority;
mod table;

pub(crate) use table::{
    BOARD_ENTRIES, NEW_GAME_LABEL_KEY, RESTART_LABEL_KEY, UNDO_LABEL_KEY, WINNABLE_LABEL_KEY,
};

pub(crate) const NEW_GAME_KEY: &str = "board.action.new_game";
pub(crate) const RESTART_KEY: &str = "board.action.restart";
pub(crate) const UNDO_KEY: &str = "board.action.undo";
pub(crate) const HINT_KEY: &str = "board.action.hint";
pub(crate) const OPTIONS_KEY: &str = "board.action.options";
pub(crate) const PAUSE_KEY: &str = "board.action.pause";
pub(crate) const MOVES_KEY: &str = "board.action.moves";
pub(crate) const HELP_KEY: &str = "board.action.help";
pub(crate) const MOVE_KEY: &str = "board.action.move";
pub(crate) const RUN_KEY: &str = "board.action.run";
pub(crate) const CLOSE_GAPS_LABEL_KEY: &str = "board.moves.label.close_gaps";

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

/// One reason a board action cannot run now, with one text in `board.moves.reason.*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reason {
    Won,
    Carrying,
    NoStock,
    NoPasses,
    NoDeals,
    NoGaps,
    NoRedeals,
    MerciUnavailable,
    NoTarget,
    NoCards,
    FaceDown,
    Covered,
    ReserveRowOnly,
    EmptyColumn,
    NotEnoughSpace,
    NotAPair,
    NoPartner,
    NotSameRank,
    NoSameRank,
    NoOpenSameRank,
    NoThirteenPartner,
    InvalidSequence,
    TooManyCards,
    Blocked,
    NoQuick,
    NotCarrying,
    NoHint,
    NoUndo,
    NoRedo,
    UndoOff,
    QuickOff,
    NoWasteCard,
    TargetRejects,
    NoFinish,
    NoCheck,
}

/// How an inactive Possible moves entry explains why it cannot run now.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ReasonRule {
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

/// Which lists of possible moves have a row for an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Listed {
    Nowhere,
    /// Only the window of a narrow screen. A wide screen has another place for the mouse, and its
    /// side column has no rows to spare.
    Window,
    PanelAndWindow,
}

/// One row of the single board-actions table read by Possible moves, `Do:` and the guide.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BoardEntry {
    pub action: BoardInput,
    pub requires: Requirement,
    pub label: LabelRule,
    pub(crate) reason: ReasonRule,
    pub(crate) listed: Listed,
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
            BoardCommand::RowUp
            | BoardCommand::RowDown
            | BoardCommand::RowStart
            | BoardCommand::RowEnd => Some(12),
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
        (StockKind::RefillGrid, Surface::Panel) => CLOSE_GAPS_LABEL_KEY,
        (StockKind::RefillGrid, Surface::Do) => "board.action.close_gaps",
        (StockKind::RefillGrid, Surface::Guide) => "board.guide.close_gaps",
        (StockKind::DrawToWaste | StockKind::None, Surface::Panel) => {
            "board.moves.label.turn_stock"
        }
        (StockKind::DrawToWaste | StockKind::None, Surface::Do) => "board.action.turn_stock",
        (StockKind::DrawToWaste | StockKind::None, Surface::Guide) => "board.guide.stock",
    }
}
