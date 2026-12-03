use ratatui::crossterm::event::MouseEvent;

use super::SettingsScreen;
use super::dependencies::{blocking_switch_for, is_blocked};
use super::list::nearest_visible;
use super::options::Step;
use super::sound_rows;
use super::tabs::Tab;
use super::view::is_unavailable_field;
use crate::action::Action;
use crate::mouse::{contains, left_press, wheel_action};
use crate::screens::{Effect, ViewCtx};
use crate::widgets::scrollbar::{self, Metrics};
use crate::widgets::sound_row::RowOutcome;

impl SettingsScreen {
    fn scroll_with_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> bool {
        let tab_index = self.tab.index();
        let fields = self.active_fields();
        let total = fields.len();
        let view = usize::from(self.track.height);
        let metrics = Metrics {
            total,
            view,
            offset: self.first_shown[tab_index],
        };
        if !metrics.scrolls() {
            self.drag = None;
            return false;
        }
        let was_dragging = self.drag.is_some();
        if let Some(offset) = scrollbar::handle_mouse(event, self.track, metrics, &mut self.drag) {
            self.first_shown[tab_index] = offset.min(total.saturating_sub(view));
            self.focus[tab_index] = nearest_visible(
                total,
                self.first_shown[tab_index],
                view,
                self.focus_index(),
                |index| {
                    fields
                        .get(index)
                        .is_some_and(|field| !is_blocked(*field, ctx))
                },
            );
            return true;
        }
        !was_dragging && self.drag.is_some()
    }

    /// Handles sound-row input, wheel scrolling, tabs, arrows and row clicks. A press or the wheel
    /// cancels an open typed field, so it never stays open on a row that lost the focus.
    pub fn handle_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Effect {
        self.repair_focus(ctx);
        if left_press(event).is_some() || wheel_action(event).is_some() {
            self.typed = None;
            self.genre_refused = false;
        }
        if let Some(effect) = self.sound_row_mouse(event, ctx) {
            return effect;
        }
        if let Some(action) = wheel_action(event) {
            self.move_focus(action == Action::Down, ctx);
            return Effect::None;
        }
        if self.scroll_with_mouse(event, ctx) {
            return Effect::None;
        }
        let Some(cell) = left_press(event) else {
            return Effect::None;
        };
        if let Some(tab) = self.tab_hit(cell) {
            self.switch_tab(tab);
            return Effect::None;
        }
        if let Some(hit) = self.arrows {
            if contains(hit.left, cell) {
                return self.step_row(hit.row, Step::Previous, ctx);
            }
            if contains(hit.right, cell) {
                return self.step_row(hit.row, Step::Next, ctx);
            }
        }
        match self.rows.iter().find(|(_, area)| contains(*area, cell)) {
            Some((index, _)) => self.activate_row(*index, ctx),
            None => Effect::None,
        }
    }

    fn sound_row_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Option<Effect> {
        for slot in 0..self.sound_rows.len() {
            let Some((index, field)) = self
                .active_fields()
                .iter()
                .copied()
                .enumerate()
                .find(|(_, field)| field.sound_row_index() == Some(slot))
            else {
                continue;
            };
            if is_unavailable_field(field, ctx) || is_blocked(field, ctx) {
                continue;
            }
            let Some(current) = sound_rows::channel_settings(field, ctx.settings) else {
                continue;
            };
            let RowOutcome::Handled {
                changed,
                start_typing,
            } = self
                .sound_rows
                .get_mut(slot)?
                .handle_mouse(event, current, true)
            else {
                continue;
            };
            self.focus[self.tab.index()] = index;
            if start_typing {
                return Some(self.start_typing(index, ctx));
            }
            return Some(
                changed
                    .and_then(|next| sound_rows::with_channel_settings(field, ctx.settings, next))
                    .map_or(Effect::None, Effect::Apply),
            );
        }
        None
    }

    fn tab_hit(&self, cell: (u16, u16)) -> Option<Tab> {
        let bar = self.tab_bar?;
        bar.arrow_target(self.tab, cell)
            .or_else(|| bar.tab_at(cell))
    }

    fn step_row(&mut self, index: usize, step: Step, ctx: &ViewCtx<'_>) -> Effect {
        let field = self.active_fields().get(index).copied();
        if let Some(switch) = field.and_then(|field| blocking_switch_for(field, ctx)) {
            self.focus_field(switch);
            self.refused = true;
            return Effect::None;
        }
        self.focus[self.tab.index()] = index;
        self.change_field(field, step, ctx)
    }

    fn activate_row(&mut self, index: usize, ctx: &ViewCtx<'_>) -> Effect {
        let field = self.active_fields().get(index).copied();
        if let Some(switch) = field.and_then(|field| blocking_switch_for(field, ctx)) {
            self.focus_field(switch);
            self.refused = true;
            return Effect::None;
        }
        self.focus[self.tab.index()] = index;
        self.activate_field(field, ctx)
    }
}
