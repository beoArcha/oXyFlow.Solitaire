//! The control lines the pages share: one constant per group of actions.

use super::Control;
use crate::action::Action;

pub(super) const NAVIGATE: Control = Control {
    actions: &[Action::Left, Action::Right, Action::Up, Action::Down],
    text: "rules.control.navigate",
};
pub(super) const SELECT: Control = Control {
    actions: &[Action::Select],
    text: "rules.control.select",
};
pub(super) const SELECT_PAIR: Control = Control {
    actions: &[Action::Select],
    text: "rules.control.select_pair",
};
pub(super) const BACK: Control = Control {
    actions: &[Action::Back],
    text: "rules.control.back",
};
pub(super) const STOCK: Control = Control {
    actions: &[Action::Stock],
    text: "rules.control.stock",
};
pub(super) const DEAL: Control = Control {
    actions: &[Action::Stock],
    text: "rules.control.deal",
};
pub(super) const DEAL_SCORPION: Control = Control {
    actions: &[Action::Stock],
    text: "rules.control.deal_scorpion",
};
pub(super) const RUN: Control = Control {
    actions: &[Action::RunMore, Action::RunLess],
    text: "rules.control.run",
};
pub(super) const QUICK_MOVE: Control = Control {
    actions: &[Action::QuickMove],
    text: "rules.control.quick_move",
};
pub(super) const WASTE_QUICK_MOVE: Control = Control {
    actions: &[Action::WasteQuickMove],
    text: "rules.control.waste_quick_move",
};
pub(super) const UNDO: Control = Control {
    actions: &[Action::Undo],
    text: "rules.control.undo",
};
pub(super) const HINT: Control = Control {
    actions: &[Action::Hint],
    text: "rules.control.hint",
};
pub(super) const WINNABLE: Control = Control {
    actions: &[Action::Winnable],
    text: "rules.control.winnable",
};
