//! The rows of [`BOARD_ENTRIES`]: every board action with the surfaces it appears on, its label
//! keys, its reason when inactive and its place in the guide.

use crate::action::{BoardCommand, BoardInput, Nav};

use super::{
    BoardEntry, GuideRow, HELP_KEY, HINT_KEY, LabelRule, Listed, MOVE_KEY, MOVES_KEY, NEW_GAME_KEY,
    OPTIONS_KEY, PAUSE_KEY, RESTART_KEY, RUN_KEY, Reason, ReasonRule, Requirement, UNDO_KEY,
    priority,
};

const fn cmd(action: BoardCommand) -> BoardInput {
    BoardInput::Command(action)
}

const fn nav(action: Nav) -> BoardInput {
    BoardInput::Nav(action)
}

const fn guide(order: u8, actions: &'static [BoardInput]) -> Option<GuideRow> {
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
    action: BoardInput,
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
        listed: Listed::PanelAndWindow,
        do_priority,
        guide,
    }
}

const fn window_row(
    action: BoardInput,
    label: LabelRule,
    do_priority: u8,
    guide: Option<GuideRow>,
) -> BoardEntry {
    BoardEntry {
        action,
        requires: Requirement::Always,
        label,
        reason: ReasonRule::AlwaysActive,
        listed: Listed::Window,
        do_priority: Some(do_priority),
        guide,
    }
}

const fn board_row(
    action: BoardInput,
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
        listed: Listed::Nowhere,
        do_priority,
        guide,
    }
}

pub(crate) const WINNABLE_LABEL_KEY: &str = "board.moves.label.winnable";
pub(crate) const UNDO_LABEL_KEY: &str = "board.moves.label.undo";
pub(crate) const RESTART_LABEL_KEY: &str = "board.moves.label.restart";
pub(crate) const NEW_GAME_LABEL_KEY: &str = "board.moves.label.new_game";

/// Single source of truth for every board action across Possible moves, `Do:` and the guide.
pub(crate) const BOARD_ENTRIES: [BoardEntry; 25] = [
    panel_row(
        cmd(BoardCommand::Stock),
        Requirement::Stock,
        LabelRule::Stock,
        ReasonRule::Stock,
        Some(priority::STOCK),
        guide(7, &[cmd(BoardCommand::Stock)]),
    ),
    panel_row(
        nav(Nav::Select),
        Requirement::Always,
        LabelRule::Select,
        ReasonRule::Select,
        Some(priority::PRIMARY),
        guide(2, &[nav(Nav::Select)]),
    ),
    panel_row(
        cmd(BoardCommand::QuickMove),
        Requirement::Always,
        LabelRule::QuickMove,
        ReasonRule::QuickMove,
        Some(priority::QUICK),
        guide(4, &[cmd(BoardCommand::QuickMove)]),
    ),
    panel_row(
        cmd(BoardCommand::WasteQuickMove),
        Requirement::WasteMoves,
        LabelRule::WasteQuickMove,
        ReasonRule::WasteQuickMove,
        Some(priority::WASTE_QUICK),
        None,
    ),
    panel_row(
        nav(Nav::Back),
        Requirement::Always,
        fixed(
            Some("board.moves.label.put_back"),
            Some("board.action.put_back"),
            Some("board.guide.back"),
        ),
        ReasonRule::Fixed(Reason::NotCarrying),
        Some(priority::PUT_BACK),
        guide(3, &[nav(Nav::Back)]),
    ),
    panel_row(
        cmd(BoardCommand::Hint),
        Requirement::Always,
        fixed(
            Some("board.moves.label.hint"),
            Some(HINT_KEY),
            Some("board.guide.hint"),
        ),
        ReasonRule::CarryingThen(Reason::NoHint),
        Some(priority::HINT),
        guide(9, &[cmd(BoardCommand::Hint)]),
    ),
    panel_row(
        cmd(BoardCommand::Winnable),
        Requirement::Always,
        fixed(
            Some(WINNABLE_LABEL_KEY),
            Some("board.action.winnable"),
            Some("board.guide.winnable"),
        ),
        ReasonRule::Fixed(Reason::NoCheck),
        Some(priority::WINNABLE),
        guide(11, &[cmd(BoardCommand::Winnable)]),
    ),
    panel_row(
        cmd(BoardCommand::Undo),
        Requirement::Undo,
        fixed(
            Some(UNDO_LABEL_KEY),
            Some(UNDO_KEY),
            Some("board.guide.undo_redo"),
        ),
        ReasonRule::Undo(Reason::NoUndo),
        Some(priority::UNDO),
        guide(8, &[cmd(BoardCommand::Undo), cmd(BoardCommand::Redo)]),
    ),
    panel_row(
        cmd(BoardCommand::Redo),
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
        cmd(BoardCommand::Finish),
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
        cmd(BoardCommand::Restart),
        Requirement::Always,
        fixed(Some(RESTART_LABEL_KEY), Some(RESTART_KEY), None),
        ReasonRule::AlwaysActive,
        Some(priority::RESTART),
        None,
    ),
    panel_row(
        cmd(BoardCommand::NewGame),
        Requirement::Always,
        fixed(
            Some(NEW_GAME_LABEL_KEY),
            Some(NEW_GAME_KEY),
            Some("board.guide.new_game"),
        ),
        ReasonRule::AlwaysActive,
        Some(priority::PRIMARY),
        guide(15, &[cmd(BoardCommand::NewGame)]),
    ),
    board_row(
        nav(Nav::Up),
        Requirement::Always,
        Some(MOVE_KEY),
        Some(priority::MOVE_KEYS),
        Some("board.guide.move"),
        guide(
            1,
            &[
                nav(Nav::Up),
                nav(Nav::Down),
                nav(Nav::Left),
                nav(Nav::Right),
            ],
        ),
    ),
    board_row(
        cmd(BoardCommand::RunMore),
        Requirement::Runs,
        Some(RUN_KEY),
        Some(priority::RUN),
        Some("board.guide.run"),
        guide(5, &[cmd(BoardCommand::RunMore), cmd(BoardCommand::RunLess)]),
    ),
    board_row(
        cmd(BoardCommand::ZoomIn),
        Requirement::Always,
        None,
        None,
        Some("board.guide.zoom"),
        guide(
            6,
            &[
                cmd(BoardCommand::ZoomIn),
                cmd(BoardCommand::ZoomOut),
                cmd(BoardCommand::ZoomAuto),
            ],
        ),
    ),
    board_row(
        cmd(BoardCommand::CopySeed),
        Requirement::Always,
        None,
        None,
        Some("board.guide.copy_seed"),
        guide(12, &[cmd(BoardCommand::CopySeed)]),
    ),
    window_row(
        nav(Nav::Rules),
        fixed(
            Some(Nav::Rules.label_key()),
            Some("board.action.rules"),
            Some("board.guide.rules"),
        ),
        priority::RULES,
        guide(13, &[nav(Nav::Rules)]),
    ),
    window_row(
        nav(Nav::Help),
        fixed(
            Some(Nav::Help.label_key()),
            Some(HELP_KEY),
            Some("board.guide.help"),
        ),
        priority::HELP,
        guide(14, &[nav(Nav::Help)]),
    ),
    window_row(
        cmd(BoardCommand::Guide),
        fixed(
            Some("board.guide.window_title"),
            Some("board.action.guide"),
            None,
        ),
        priority::GUIDE,
        None,
    ),
    window_row(
        cmd(BoardCommand::Options),
        fixed(
            Some(BoardCommand::Options.label_key()),
            Some(OPTIONS_KEY),
            None,
        ),
        priority::OPTIONS,
        None,
    ),
    board_row(
        cmd(BoardCommand::Pause),
        Requirement::Always,
        Some(PAUSE_KEY),
        Some(priority::PAUSE),
        None,
        None,
    ),
    board_row(
        cmd(BoardCommand::Moves),
        Requirement::Always,
        Some(MOVES_KEY),
        Some(priority::MOVES),
        None,
        None,
    ),
    panel_row(
        cmd(BoardCommand::Export),
        Requirement::Always,
        fixed(Some("board.moves.label.export"), None, None),
        ReasonRule::AlwaysActive,
        None,
        None,
    ),
    board_row(
        cmd(BoardCommand::BestMove),
        Requirement::Always,
        Some("board.action.best_move"),
        Some(priority::BEST_MOVE),
        Some("board.guide.best_move"),
        guide(10, &[cmd(BoardCommand::BestMove)]),
    ),
    panel_row(
        cmd(BoardCommand::Redeal),
        Requirement::Redeal,
        fixed(
            Some("board.moves.label.redeal"),
            Some("board.action.redeal"),
            Some("board.guide.redeal"),
        ),
        ReasonRule::Redeal,
        Some(priority::REDEAL),
        guide(7, &[cmd(BoardCommand::Redeal)]),
    ),
];
