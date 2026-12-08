//! The single [`BOARD_ENTRIES`] table that Possible moves, `Do:` and the guide's `Keys` section
//! all read, together with the shared stock-action naming function [`stock_label_key`]. Adding a
//! board action is one row in [`BOARD_ENTRIES`].

use oxysol_core::{PileRef, PileSnapshot, StockKind, Variant};

use super::super::moves_reasons::Reason;
use super::super::priority;
use crate::action::Action;
use crate::settings::WasteKey;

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
            Requirement::WasteMoves => variant.spec().waste_moves && waste_key != WasteKey::Off,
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

const fn guide(order: u8, actions: &'static [Action]) -> Option<GuideRow> {
    Some(GuideRow { order, actions })
}

const fn fixed(
    panel: Option<&'static str>,
    do_row: Option<&'static str>,
    guide_key: Option<&'static str>,
) -> LabelRule {
    LabelRule::Fixed {
        panel,
        do_row,
        guide: guide_key,
    }
}

const fn panel_row(
    action: Action,
    requires: Requirement,
    label: LabelRule,
    reason: ReasonRule,
    do_priority: Option<u8>,
    guide: Option<GuideRow>,
) -> BoardEntry {
    BoardEntry {
        action,
        requires,
        label,
        reason,
        in_panel: true,
        do_priority,
        guide,
    }
}

const fn board_row(
    action: Action,
    requires: Requirement,
    do_row: Option<&'static str>,
    do_priority: Option<u8>,
    guide_key: Option<&'static str>,
    guide: Option<GuideRow>,
) -> BoardEntry {
    BoardEntry {
        action,
        requires,
        label: fixed(None, do_row, guide_key),
        reason: ReasonRule::AlwaysActive,
        in_panel: false,
        do_priority,
        guide,
    }
}

/// Single source of truth for every board action across Possible moves, `Do:` and the guide.
pub(crate) const BOARD_ENTRIES: [BoardEntry; 22] = [
    panel_row(
        Action::Stock,
        Requirement::Stock,
        LabelRule::Stock,
        ReasonRule::Stock,
        Some(priority::STOCK),
        guide(7, &[Action::Stock]),
    ),
    panel_row(
        Action::Select,
        Requirement::Always,
        LabelRule::Select,
        ReasonRule::Select,
        Some(priority::PRIMARY),
        guide(2, &[Action::Select]),
    ),
    panel_row(
        Action::QuickMove,
        Requirement::Always,
        LabelRule::QuickMove,
        ReasonRule::QuickMove,
        Some(priority::QUICK),
        guide(4, &[Action::QuickMove]),
    ),
    panel_row(
        Action::WasteQuickMove,
        Requirement::WasteMoves,
        LabelRule::WasteQuickMove,
        ReasonRule::WasteQuickMove,
        Some(priority::WASTE_QUICK),
        None,
    ),
    panel_row(
        Action::Back,
        Requirement::Always,
        fixed(
            Some("board.moves.label.put_back"),
            Some("board.action.put_back"),
            Some("board.guide.back"),
        ),
        ReasonRule::Fixed(Reason::NotCarrying),
        Some(priority::PUT_BACK),
        guide(3, &[Action::Back]),
    ),
    panel_row(
        Action::Hint,
        Requirement::Always,
        fixed(
            Some("board.moves.label.hint"),
            Some("board.action.hint"),
            Some("board.guide.hint"),
        ),
        ReasonRule::CarryingThen(Reason::NoHint),
        Some(priority::HINT),
        guide(9, &[Action::Hint]),
    ),
    panel_row(
        Action::Winnable,
        Requirement::Always,
        fixed(
            Some("board.moves.label.winnable"),
            Some("board.action.winnable"),
            Some("board.guide.winnable"),
        ),
        ReasonRule::Fixed(Reason::NoCheck),
        Some(priority::WINNABLE),
        guide(10, &[Action::Winnable]),
    ),
    panel_row(
        Action::Undo,
        Requirement::Undo,
        fixed(
            Some("board.moves.label.undo"),
            Some("board.action.undo"),
            Some("board.guide.undo_redo"),
        ),
        ReasonRule::Undo(Reason::NoUndo),
        Some(priority::UNDO),
        guide(8, &[Action::Undo, Action::Redo]),
    ),
    panel_row(
        Action::Redo,
        Requirement::Undo,
        fixed(
            Some("board.moves.label.redo"),
            Some("board.action.redo"),
            None,
        ),
        ReasonRule::Undo(Reason::NoRedo),
        Some(priority::REDO),
        None,
    ),
    panel_row(
        Action::Finish,
        Requirement::Always,
        fixed(
            Some("board.moves.label.finish"),
            Some("board.action.finish"),
            None,
        ),
        ReasonRule::Fixed(Reason::NoFinish),
        Some(priority::FINISH),
        None,
    ),
    panel_row(
        Action::Restart,
        Requirement::Always,
        fixed(
            Some("board.moves.label.restart"),
            Some("board.action.restart"),
            None,
        ),
        ReasonRule::AlwaysActive,
        Some(priority::RESTART),
        None,
    ),
    panel_row(
        Action::NewGame,
        Requirement::Always,
        fixed(
            Some("board.moves.label.new_game"),
            Some("board.action.new_game"),
            Some("board.guide.new_game"),
        ),
        ReasonRule::AlwaysActive,
        Some(priority::PRIMARY),
        guide(14, &[Action::NewGame]),
    ),
    board_row(
        Action::Up,
        Requirement::Always,
        Some("board.action.move"),
        Some(priority::MOVE_KEYS),
        Some("board.guide.move"),
        guide(1, &[Action::Up, Action::Down, Action::Left, Action::Right]),
    ),
    board_row(
        Action::RunMore,
        Requirement::Runs,
        Some("board.action.run"),
        Some(priority::RUN),
        Some("board.guide.run"),
        guide(5, &[Action::RunMore, Action::RunLess]),
    ),
    board_row(
        Action::ZoomIn,
        Requirement::Always,
        None,
        None,
        Some("board.guide.zoom"),
        guide(6, &[Action::ZoomIn, Action::ZoomOut, Action::ZoomAuto]),
    ),
    board_row(
        Action::CopySeed,
        Requirement::Always,
        None,
        None,
        Some("board.guide.copy_seed"),
        guide(11, &[Action::CopySeed]),
    ),
    board_row(
        Action::Rules,
        Requirement::Always,
        Some("board.action.rules"),
        Some(priority::RULES),
        Some("board.guide.rules"),
        guide(12, &[Action::Rules]),
    ),
    board_row(
        Action::Help,
        Requirement::Always,
        Some("board.action.help"),
        Some(priority::HELP),
        Some("board.guide.help"),
        guide(13, &[Action::Help]),
    ),
    board_row(
        Action::Guide,
        Requirement::Always,
        Some("board.action.guide"),
        Some(priority::GUIDE),
        None,
        None,
    ),
    board_row(
        Action::Options,
        Requirement::Always,
        Some("board.action.options"),
        Some(priority::OPTIONS),
        None,
        None,
    ),
    board_row(
        Action::Pause,
        Requirement::Always,
        Some("board.action.pause"),
        Some(priority::PAUSE),
        None,
        None,
    ),
    board_row(
        Action::Moves,
        Requirement::Always,
        Some("board.action.moves"),
        Some(priority::MOVES),
        None,
        None,
    ),
];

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

pub(crate) const fn is_foundation(target: Option<PileRef>) -> bool {
    match target {
        Some(PileRef::Foundation(_)) => true,
        Some(
            PileRef::Stock
            | PileRef::Waste
            | PileRef::Tableau(_)
            | PileRef::Cell(_)
            | PileRef::Pyramid { .. },
        )
        | None => false,
    }
}
