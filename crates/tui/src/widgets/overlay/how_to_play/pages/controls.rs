//! The control lines the pages share: one constant per group of actions.

use super::Control;
use crate::action::{Action, BoardCommand, Nav};

pub(super) const NAVIGATE: Control = Control {
    actions: &[
        Action::Nav(Nav::Left),
        Action::Nav(Nav::Right),
        Action::Nav(Nav::Up),
        Action::Nav(Nav::Down),
    ],
    text: "rules.control.navigate",
};
pub(super) const SELECT: Control = Control {
    actions: &[Action::Nav(Nav::Select)],
    text: "rules.control.select",
};
pub(super) const SELECT_PAIR: Control = Control {
    actions: &[Action::Nav(Nav::Select)],
    text: "rules.control.select_pair",
};
pub(super) const BACK: Control = Control {
    actions: &[Action::Nav(Nav::Back)],
    text: "rules.control.back",
};
pub(super) const STOCK: Control = Control {
    actions: &[Action::Board(BoardCommand::Stock)],
    text: "rules.control.stock",
};
pub(super) const DEAL: Control = Control {
    actions: &[Action::Board(BoardCommand::Stock)],
    text: "rules.control.deal",
};
pub(super) const DEAL_SCORPION: Control = Control {
    actions: &[Action::Board(BoardCommand::Stock)],
    text: "rules.control.deal_scorpion",
};
pub(super) const RUN: Control = Control {
    actions: &[
        Action::Board(BoardCommand::RunMore),
        Action::Board(BoardCommand::RunLess),
    ],
    text: "rules.control.run",
};
pub(super) const QUICK_MOVE: Control = Control {
    actions: &[Action::Board(BoardCommand::QuickMove)],
    text: "rules.control.quick_move",
};
pub(super) const WASTE_QUICK_MOVE: Control = Control {
    actions: &[Action::Board(BoardCommand::WasteQuickMove)],
    text: "rules.control.waste_quick_move",
};
pub(super) const UNDO: Control = Control {
    actions: &[Action::Board(BoardCommand::Undo)],
    text: "rules.control.undo",
};
pub(super) const HINT: Control = Control {
    actions: &[Action::Board(BoardCommand::Hint)],
    text: "rules.control.hint",
};
pub(super) const WINNABLE: Control = Control {
    actions: &[Action::Board(BoardCommand::Winnable)],
    text: "rules.control.winnable",
};
