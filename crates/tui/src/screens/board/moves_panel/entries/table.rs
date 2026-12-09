//! The rows of [`BOARD_ENTRIES`]: every board action with the surfaces it appears on, its label
//! keys, its reason when inactive and its place in the guide.

use crate::action::Action;
use crate::screens::board::moves_reasons::Reason;
use crate::screens::board::priority;

use super::{BoardEntry, GuideRow, LabelRule, ReasonRule, Requirement};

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
