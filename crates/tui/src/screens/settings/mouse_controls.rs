use ratatui::crossterm::event::MouseEvent;

use super::SettingsScreen;
use super::dependencies::{blocking_switch_for, is_blocked};
use super::list::nearest_visible;
use super::options::{Field, SoundField, Step};
use super::tabs::Tab;
use super::view::is_unavailable_field;
use crate::action::Nav;
use crate::effect::Effect;
use crate::mouse::{contains, left_press, wheel_action};
use crate::view::ViewCtx;
use crate::widgets::scrollbar::{self, Metrics};
use crate::widgets::sound_row::RowOutcome;

impl SettingsScreen {
    fn scroll_with_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> bool {
        let tab_index = self.tab.index();
        let total = self.active_lines().lines().len();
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
            let clamped_offset = offset.min(total.saturating_sub(view));
            self.first_shown[tab_index] = clamped_offset;
            let focus = self.focus_index();
            let row_index = {
                let lines = self.active_lines();
                let nearest =
                    nearest_visible(total, clamped_offset, view, lines.line_of(focus), |line| {
                        lines
                            .row_at(line)
                            .is_some_and(|(_, field)| !is_blocked(field, ctx))
                    });
                lines.row_at(nearest).map(|(index, _)| index)
            };
            if let Some(index) = row_index {
                self.focus[tab_index] = index;
            }
            return true;
        }
        !was_dragging && self.drag.is_some()
    }

    /// Handles sound-row input, wheel scrolling, tabs, arrows and row clicks. A press or the wheel
    /// cancels an open typed field, so it never stays open on a row that lost the focus.
    pub fn handle_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Effect {
        self.ensure_rules_lines(ctx);
        self.repair_focus(ctx);
        if left_press(event).is_some() || wheel_action(event).is_some() {
            self.typed = None;
            self.genre_refused = false;
        }
        if let Some(effect) = self.listen_icon_mouse(event, ctx) {
            return effect;
        }
        if let Some(effect) = self.sound_row_mouse(event, ctx) {
            return effect;
        }
        if let Some(action) = wheel_action(event) {
            self.move_focus_clamped(action == Nav::Down, 1, ctx);
            return Effect::None;
        }
        if self.scroll_with_mouse(event, ctx) {
            return Effect::None;
        }
        let Some(cell) = left_press(event) else {
            return Effect::None;
        };
        if let Some((index, _)) = self.marks.iter().find(|(_, area)| contains(*area, cell)) {
            let index = *index;
            self.focus[self.tab.index()] = index;
            if let Some(field) = self.active_fields().get(index).copied() {
                return self.reset_row(field, ctx);
            }
            return Effect::None;
        }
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
        if let Some((index, _)) = self.choices.iter().find(|(_, area)| contains(*area, cell)) {
            return self.step_row(*index, Step::Next, ctx);
        }
        if let Some((index, _)) = self.values.iter().find(|(_, area)| contains(*area, cell)) {
            return self.activate_row(*index, ctx);
        }
        match self.rows.iter().find(|(_, area)| contains(*area, cell)) {
            Some((index, _)) => self.focus_row_only(*index, ctx),
            None => Effect::None,
        }
    }

    fn listen_icon_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Option<Effect> {
        let cell = left_press(event)?;
        let (index, _) = self.listen.iter().find(|(_, area)| contains(*area, cell))?;
        self.focus[self.tab.index()] = *index;
        Some(self.listen(ctx))
    }

    fn sound_row_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Option<Effect> {
        for (index, field) in self.tab.fields().iter().copied().enumerate() {
            let Field::Sound(SoundField::Slider(slider)) = field else {
                continue;
            };
            if is_unavailable_field(field, ctx) || is_blocked(field, ctx) {
                continue;
            }
            let current = slider.channel_settings(ctx.settings);
            let RowOutcome::Handled {
                changed,
                start_typing,
            } = self
                .sound_rows
                .get_mut(slider.slot())?
                .handle_mouse_opts(event, current, true, false)
            else {
                continue;
            };
            self.focus[self.tab.index()] = index;
            if start_typing {
                return Some(self.start_typing(index, ctx));
            }
            return Some(
                changed
                    .map(|next| slider.with_channel_settings(ctx.settings, next))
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

    fn focus_row_only(&mut self, index: usize, ctx: &ViewCtx<'_>) -> Effect {
        let field = self.active_fields().get(index).copied();
        if let Some(switch) = field.and_then(|field| blocking_switch_for(field, ctx)) {
            self.focus_field(switch);
            self.refused = true;
            return Effect::None;
        }
        self.focus[self.tab.index()] = index;
        Effect::None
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
