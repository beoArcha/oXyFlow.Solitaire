use super::super::rows::{Row, default_position};
use super::ListView;
use crate::action::Nav;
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
        action: Nav,
        rows: &[Row],
        favourites: &[Variant],
    ) {
        let forward = match action {
            Nav::Down => true,
            Nav::Up => false,
            Nav::Left
            | Nav::Right
            | Nav::FocusNext
            | Nav::FocusPrevious
            | Nav::Select
            | Nav::Back
            | Nav::PageUp
            | Nav::PageDown
            | Nav::Home
            | Nav::End
            | Nav::Quit
            | Nav::ForceQuit
            | Nav::Help
            | Nav::Rules => return,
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
