//! The focus ring of the statistics screen: the list and the buttons in the order Tab visits them,
//! and what pressing the focused element does.

use super::{Button, StatsScreen, Stop};
use crate::action::Screen;
use crate::effect::Effect;
use crate::widgets::focus::step;

impl StatsScreen {
    /// The focused element: the history list (section 0) by its selected row, or one button
    /// (section 1) by its position in the button row.
    pub(crate) fn focus_place(&self) -> (usize, usize) {
        let button = match self.stop {
            Stop::List => return (0, self.list.selected()),
            Stop::Button(Button::Replay) => 0,
            Stop::Button(Button::Copy) => 1,
            Stop::Button(Button::Check) => 2,
            Stop::Button(Button::CheckAll) => 3,
            Stop::Button(Button::Back) => 4,
        };
        (1, button)
    }

    fn replay(&mut self) -> Effect {
        let Some(record) = self.selected() else {
            return self.refuse();
        };
        Effect::Replay {
            variant: record.variant,
            seed: record.seed,
            options: record.options,
            undo_allowed: record.undo_allowed,
        }
    }

    pub(super) fn copy(&mut self) -> Effect {
        match self.selected() {
            Some(record) => Effect::CopySeed {
                variant: record.variant,
                seed: record.seed,
            },
            None => self.refuse(),
        }
    }

    /// The buttons in the order Tab visits them: the game buttons only when a game can be acted on.
    pub(super) fn visible_buttons(&self) -> Vec<Button> {
        let mut buttons = Vec::with_capacity(5);
        if !self.records.is_empty() {
            buttons.extend([
                Button::Replay,
                Button::Copy,
                Button::Check,
                Button::CheckAll,
            ]);
        }
        buttons.push(Button::Back);
        buttons
    }

    fn stops(&self) -> Vec<Stop> {
        std::iter::once(Stop::List)
            .chain(self.visible_buttons().into_iter().map(Stop::Button))
            .collect()
    }

    pub(super) fn step_focus(&mut self, forward: bool) {
        let stops = self.stops();
        let at = stops
            .iter()
            .position(|stop| *stop == self.stop)
            .unwrap_or(0);
        if let Some(stop) = stops.get(step(at, stops.len(), forward)) {
            self.stop = *stop;
        }
    }

    /// Left and Right: the next button of the row, wrapping at both ends. The list keeps the focus,
    /// because it has nothing beside it.
    pub(super) fn step_button(&mut self, forward: bool) {
        let Stop::Button(current) = self.stop else {
            return;
        };
        let buttons = self.visible_buttons();
        let at = buttons.iter().position(|button| *button == current);
        if let Some(button) = at.and_then(|at| buttons.get(step(at, buttons.len(), forward))) {
            self.stop = Stop::Button(*button);
        }
    }

    pub(super) fn press(&mut self, button: Button) -> Effect {
        match button {
            Button::Replay => self.replay(),
            Button::Copy => self.copy(),
            Button::Check => self.check(false),
            Button::CheckAll => self.check(true),
            Button::Back => Effect::Goto(Screen::MainMenu),
        }
    }

    /// Enter: replays the selected game when the list has the focus, else presses the button.
    pub(super) fn activate(&mut self) -> Effect {
        match self.stop {
            Stop::List => self.replay(),
            Stop::Button(button) => self.press(button),
        }
    }
}
