use ratatui::crossterm::event::MouseEvent;

use super::list::nearest_visible;
use super::options::Step;
use super::tabs::Tab;
use super::view::is_unavailable_field;
use super::{SettingsScreen, activate_field, change_field};
use crate::action::Action;
use crate::mouse::{contains, left_press, wheel_action};
use crate::screens::{Effect, ViewCtx};
use crate::widgets::scrollbar::{self, Metrics};

impl SettingsScreen {
    fn scroll_with_mouse(&mut self, event: &MouseEvent) -> bool {
        let tab_index = self.tab.index();
        let total = self.active_fields().len();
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
            self.focus[tab_index] =
                nearest_visible(total, self.first_shown[tab_index], view, self.focus_index());
            return true;
        }
        !was_dragging && self.drag.is_some()
    }

    /// Handles slider drags, wheel scrolling, tabs, arrows and row clicks. A press or the wheel
    /// cancels an open typed field, so it never stays open on a row that lost the focus.
    pub fn handle_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Effect {
        if left_press(event).is_some() || wheel_action(event).is_some() {
            self.typed = None;
        }
        if let Some(effect) = self.slider_mouse(event, ctx) {
            return effect;
        }
        if let Some(action) = wheel_action(event) {
            self.move_focus(action == Action::Down);
            return Effect::None;
        }
        if self.scroll_with_mouse(event) {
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

    fn slider_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Option<Effect> {
        for slot in 0..self.sliders.len() {
            let value = self.sliders.get_mut(slot)?.mouse_value(event);
            let Some(value) = value else {
                continue;
            };
            let (index, field) = self
                .active_fields()
                .iter()
                .copied()
                .enumerate()
                .find(|(_, field)| field.slider_index() == Some(slot))?;
            self.focus[self.tab.index()] = index;
            if is_unavailable_field(field, ctx) {
                return Some(Effect::None);
            }
            return Some(self.set_slider_value(field, value, ctx));
        }
        None
    }

    fn tab_hit(&self, cell: (u16, u16)) -> Option<Tab> {
        let bar = self.tab_bar?;
        bar.arrow_target(self.tab, cell)
            .or_else(|| bar.tab_at(cell))
    }

    fn step_row(&mut self, index: usize, step: Step, ctx: &ViewCtx<'_>) -> Effect {
        self.focus[self.tab.index()] = index;
        let field = self.active_fields().get(index).copied();
        change_field(field, step, ctx)
    }

    fn activate_row(&mut self, index: usize, ctx: &ViewCtx<'_>) -> Effect {
        self.focus[self.tab.index()] = index;
        let field = self.active_fields().get(index).copied();
        if field.is_some_and(|field| field.is_slider()) {
            self.start_typing(index, ctx)
        } else {
            activate_field(field, ctx)
        }
    }
}
