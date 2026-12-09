use ratatui::crossterm::event::MouseEvent;

use super::banner;
use super::banner::BannerButton;
use super::items::{Activation, Entry, entries};
use super::{MainMenu, MenuFocus, Stage, language_effect};
use crate::action::Action;
use crate::app::Modal;
use crate::mouse::wheel_action;
use crate::screens::focus::tab_forward;
use crate::screens::game_select::GameSelect;
use crate::screens::{Effect, ViewCtx};
use crate::widgets::language_picker::Pointed;
use crate::widgets::menu_list::MenuList;

impl MainMenu {
    pub(super) fn handle_items(&mut self, action: Option<Action>, ctx: &ViewCtx<'_>) -> Effect {
        let entries = entries(ctx.saved.is_some());
        let Some(action) = action else {
            return Effect::None;
        };
        if self.picker.is_open() {
            let chosen = self.picker.on_action(action, ctx.settings.locale);
            return language_effect(chosen, ctx.settings);
        }
        if action == Action::Back {
            return Effect::Open(Modal::confirm("board.confirm.quit", Effect::Quit));
        }
        if ctx.settings.low_vision_offered {
            self.clear_banner_focus();
        }
        if let Some(effect) = self.banner_input(action, ctx) {
            return effect;
        }
        if self.focus == MenuFocus::Language {
            return self.handle_selector(action, entries.len(), ctx);
        }
        if !ctx.settings.low_vision_offered && matches!(action, Action::Left | Action::Right) {
            self.focus = MenuFocus::Banner(BannerButton::Yes);
            return Effect::None;
        }
        if action == Action::Up && self.list.focus() == 0 {
            self.focus = MenuFocus::Language;
            return Effect::None;
        }
        if let Some(forward) = tab_forward(action)
            && self.leaves_list(forward, entries.len())
        {
            self.focus = MenuFocus::Language;
            return Effect::None;
        }
        match self.list.on_action(action, entries.len()) {
            Some(index) => entries
                .get(index)
                .map_or(Effect::None, |entry| self.activate(entry)),
            None => Effect::None,
        }
    }

    fn leaves_list(&self, forward: bool, len: usize) -> bool {
        if forward {
            self.list.focus() + 1 >= len
        } else {
            self.list.focus() == 0
        }
    }

    fn handle_selector(&mut self, action: Action, len: usize, ctx: &ViewCtx<'_>) -> Effect {
        let to_last = tab_forward(action)
            .map(|forward| !forward)
            .or_else(|| (action == Action::Up).then_some(true))
            .or_else(|| (action == Action::Down).then_some(false));
        if let Some(last) = to_last {
            self.focus = MenuFocus::Items;
            self.list = MenuList::new();
            if last {
                self.list.on_action(Action::Up, len);
            }
            return Effect::None;
        }
        let chosen = self.picker.on_action(action, ctx.settings.locale);
        language_effect(chosen, ctx.settings)
    }

    pub(super) fn handle_items_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Effect {
        match self.picker.on_mouse(event, ctx.settings.locale) {
            Pointed::Handled => return Effect::None,
            Pointed::Focus => {
                self.focus = MenuFocus::Language;
                return Effect::None;
            }
            Pointed::Choose(locale) => {
                self.focus = MenuFocus::Language;
                return language_effect(Some(locale), ctx.settings);
            }
            Pointed::Ignored => {}
        }
        if !ctx.settings.low_vision_offered
            && let Some(button) = self.banner.hit(event)
        {
            self.focus = MenuFocus::Items;
            return banner::effect(button == BannerButton::Yes, ctx);
        }
        let entries = entries(ctx.saved.is_some());
        let clicked = self.list.on_mouse(event, entries.len());
        if clicked.is_some() || wheel_action(event).is_some() {
            self.focus = MenuFocus::Items;
        }
        match clicked.and_then(|index| entries.get(index)) {
            Some(entry) => self.activate(entry),
            None => Effect::None,
        }
    }

    fn activate(&mut self, entry: &Entry) -> Effect {
        match &entry.activation {
            Activation::Effect(effect) => effect.clone(),
            Activation::GamesBeforeSeed => {
                self.stage = Stage::Games(GameSelect::before_seed());
                Effect::None
            }
        }
    }

    /// Forgets a banner focus left behind after the banner was answered or taken away.
    fn clear_banner_focus(&mut self) {
        if self.banner_focus().is_some() {
            self.focus = MenuFocus::Items;
        }
    }

    /// The banner's own input while it holds the focus. A key the banner does not use leaves the
    /// focus where it is; a key that closes the banner returns the focus to the items.
    fn banner_input(&mut self, action: Action, ctx: &ViewCtx<'_>) -> Option<Effect> {
        let current = self.banner_focus()?;
        let mut focused = Some(current);
        let effect = banner::handle_action(&mut focused, action, ctx);
        if effect.is_some() {
            self.focus = match focused {
                Some(button) => MenuFocus::Banner(button),
                None => MenuFocus::Items,
            };
        }
        effect
    }
}
