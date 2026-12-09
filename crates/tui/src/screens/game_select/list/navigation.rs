use super::super::rows::{Row, default_position};
use super::ListView;
use crate::action::Action;
use oxysol_core::Variant;

fn step_focus(rows: &[Row], pos: usize, forward: bool) -> Option<usize> {
    if forward {
        (pos + 1..rows.len())
            .find(|&i| rows[i].is_focusable())
            .or_else(|| (0..=pos).find(|&i| rows[i].is_focusable()))
    } else {
        (0..pos)
            .rfind(|&i| rows[i].is_focusable())
            .or_else(|| (pos..rows.len()).rfind(|&i| rows[i].is_focusable()))
    }
}

fn page_target(rows: &[Row], pos: usize, page: usize, up: bool) -> Option<usize> {
    if rows.is_empty() {
        return None;
    }
    let raw = if up {
        pos.saturating_sub(page)
    } else {
        (pos + page).min(rows.len() - 1)
    };
    if rows[raw].is_focusable() {
        return Some(raw);
    }
    if up {
        rows[..raw]
            .iter()
            .rposition(|row| row.is_focusable())
            .or_else(|| {
                rows[raw..]
                    .iter()
                    .position(|row| row.is_focusable())
                    .map(|d| raw + d)
            })
    } else {
        rows[raw..]
            .iter()
            .position(|row| row.is_focusable())
            .map(|d| raw + d)
            .or_else(|| rows[..raw].iter().rposition(|row| row.is_focusable()))
    }
}

impl ListView {
    pub(in crate::screens::game_select) fn focus_first(&mut self, rows: &[Row]) {
        if let Some(pos) = rows.iter().position(|row| row.is_focusable()) {
            self.focused = rows[pos].focus_item();
            self.keep_position_in_view(rows, pos, self.view_height);
        }
    }

    pub(in crate::screens::game_select) fn focus_last(&mut self, rows: &[Row]) {
        if let Some(pos) = rows.iter().rposition(|row| row.is_focusable()) {
            self.focused = rows[pos].focus_item();
            self.keep_position_in_view(rows, pos, self.view_height);
        }
    }

    pub(in crate::screens::game_select) fn step_action(
        &mut self,
        action: Action,
        rows: &[Row],
        favourites: &[Variant],
    ) {
        let forward = match action {
            Action::Down => true,
            Action::Up => false,
            Action::Left
            | Action::Right
            | Action::FocusNext
            | Action::FocusPrevious
            | Action::Select
            | Action::Back
            | Action::PageUp
            | Action::PageDown
            | Action::Home
            | Action::End
            | Action::Quit
            | Action::ForceQuit
            | Action::Help
            | Action::Rules
            | Action::Dock
            | Action::DockFocus
            | Action::Guide
            | Action::Moves
            | Action::Options
            | Action::Stock
            | Action::QuickMove
            | Action::WasteQuickMove
            | Action::RunMore
            | Action::RunLess
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ZoomAuto
            | Action::Undo
            | Action::Redo
            | Action::Hint
            | Action::Winnable
            | Action::Finish
            | Action::Restart
            | Action::NewGame
            | Action::Pause
            | Action::Menu
            | Action::CopySeed
            | Action::Search
            | Action::ToggleFavourite
            | Action::ToggleUndo
            | Action::ToggleWinnable
            | Action::NextTab
            | Action::PrevTab
            | Action::Listen
            | Action::CheckWinnable
            | Action::CheckAllWinnable => return,
        };
        let Some(pos) = self.focused_row(rows, favourites) else {
            return;
        };
        if let Some(next) = step_focus(rows, pos, forward) {
            self.focused = rows[next].focus_item();
            self.keep_position_in_view(rows, next, self.view_height);
        }
    }

    pub(in crate::screens::game_select) fn page_by(
        &mut self,
        up: bool,
        rows: &[Row],
        favourites: &[Variant],
    ) {
        let Some(pos) = self.focused_row(rows, favourites) else {
            return;
        };
        let page = self.page_size();
        if let Some(next) = page_target(rows, pos, page, up) {
            self.focused = rows[next].focus_item();
            self.keep_position_in_view(rows, next, self.view_height);
        }
    }

    pub(in crate::screens::game_select) fn home(&mut self, rows: &[Row]) {
        if let Some(pos) = default_position(rows) {
            self.focused = rows[pos].focus_item();
            self.keep_position_in_view(rows, pos, self.view_height);
        }
    }

    pub(in crate::screens::game_select) fn end(&mut self, rows: &[Row]) {
        let target = rows
            .iter()
            .rposition(|row| matches!(row, Row::Item(_)))
            .or_else(|| rows.iter().rposition(|row| row.is_focusable()));
        if let Some(pos) = target {
            self.focused = rows[pos].focus_item();
            self.keep_position_in_view(rows, pos, self.view_height);
        }
    }
}
