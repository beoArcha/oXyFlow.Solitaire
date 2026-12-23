//! The places of the open window a click reaches by name.

mod help;
mod win;

use std::time::Instant;

use ratatui::layout::Rect;

pub(crate) use self::help::docked_regions;
use super::dialog::Geometry;
use super::text_dialog::{NO_MOVES_WITH_UNDO, NO_MOVES_WITHOUT_UNDO};
use super::{
    Modal, MovesWindow, TextDialog, geometry_for, moves_window, player_window, quick_options,
};
use crate::app::SearchCommand;
use crate::headless::regions::{Regions, key_name};
use crate::layout::InterfaceSize;
use crate::screens::board::BoardScreen;

/// What the place of a window depends on besides its own state.
pub(crate) struct Shown<'a> {
    pub area: Rect,
    pub board: &'a BoardScreen,
    pub now: Instant,
    pub size: InterfaceSize,
    /// Whether a solver check of the board runs, which the quick options can stop.
    pub solver_works: bool,
}

/// Names the places of `modal`, drawn in the middle of the screen.
pub(crate) fn dev_regions(modal: &Modal, shown: &Shown<'_>, regions: &mut Regions) {
    let geometry = geometry_for(shown.area, modal, shown.board, shown.now, shown.size);
    match modal {
        Modal::Help(state) => help::regions(state, &geometry, shown, regions),
        Modal::Guide(_) => button_regions(&["close"], &geometry, regions),
        Modal::Moves(state) => moves_regions(state, &geometry, shown, regions),
        Modal::Quick(state) => {
            quick_options::dev_regions(state, &geometry, shown.solver_works, regions)
        }
        Modal::Player(state) => player_window::dev_regions(state, shown.area, &geometry, regions),
        Modal::Win(dialog) => win::regions(dialog, shown, regions),
        Modal::Text(dialog) => button_regions(&dialog_ids(dialog), &geometry, regions),
    }
}

fn button_regions(ids: &[&str], geometry: &Geometry, regions: &mut Regions) {
    for (id, rect) in ids.iter().zip(&geometry.buttons) {
        regions.button(*id, *rect);
    }
}

fn dialog_ids(dialog: &TextDialog) -> Vec<&'static str> {
    match dialog {
        TextDialog::Pause { .. } => vec!["continue", "restart"],
        TextDialog::Confirm { .. } | TextDialog::GraphicsCheck(_) => vec!["yes", "no"],
        TextDialog::Alert { .. } => vec!["ok"],
        TextDialog::Search(progress) => progress.choices().into_iter().map(choice_id).collect(),
        TextDialog::NoMoves { can_undo, .. } | TextDialog::NoWin { can_undo, .. } => {
            lost_game_ids(*can_undo)
        }
    }
}

const fn choice_id(choice: SearchCommand) -> &'static str {
    match choice {
        SearchCommand::More => "more",
        SearchCommand::PlayUnproven => "play_unproven",
        SearchCommand::Cancel => "cancel",
    }
}

/// The no-moves and the no-win dialogs have the same buttons.
fn lost_game_ids(can_undo: bool) -> Vec<&'static str> {
    if can_undo {
        NO_MOVES_WITH_UNDO.to_vec()
    } else {
        NO_MOVES_WITHOUT_UNDO.to_vec()
    }
}

fn moves_regions(
    state: &MovesWindow,
    geometry: &Geometry,
    shown: &Shown<'_>,
    regions: &mut Regions,
) {
    let rows = moves_window::entry_rows(shown.area, state, shown.size);
    for (entry, rect) in state.entries.iter().zip(rows) {
        let action = crate::action::Action::from(entry.action);
        regions.entry(format!("moves.{}", key_name(action.label_key())), rect);
    }
    button_regions(&["close"], geometry, regions);
}
