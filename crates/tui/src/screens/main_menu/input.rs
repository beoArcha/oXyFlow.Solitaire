use ratatui::crossterm::event::MouseEvent;

use super::banner::{self, BannerButton, BannerOutcome};
use super::items::{Activation, MenuItem, activation, entries};
use super::{MainMenu, MenuFocus, Stage, language_effect};
use crate::action::Nav;
use crate::app::Modal;
use crate::mouse::wheel_action;
use crate::screens::focus::tab_forward;
use crate::screens::game_select::GameSelect;
use crate::screens::{Effect, ViewCtx};
use crate::widgets::language_picker::Pointed;
use crate::widgets::menu_list::MenuList;
use crate::widgets::too_small::QUIT_PROMPT;

impl MainMenu {
    pub(super) fn handle_items(&mut self, action: Option<Nav>, ctx: &ViewCtx<'_>) -> Effect {
        let entries = entries(ctx.saved.is_some());
        let Some(action) = action else {
            return Effect::None;
        };
        if self.picker.is_open() {
            let chosen = self.picker.on_action(action, ctx.settings.locale);
            return language_effect(chosen, ctx.settings);
        }
        if ctx.settings.low_vision_offered {
            self.clear_banner_focus();
        }
        if let Some(effect) = self.banner_input(action, entries.len(), ctx) {
            return effect;
        }
        if action == Nav::Back {
            return Effect::Open(Modal::confirm(QUIT_PROMPT, Effect::Quit));
        }
        if self.focus == MenuFocus::Language {
            return self.handle_selector(action, entries.len(), ctx);
        }
        if !ctx.settings.low_vision_offered && matches!(action, Nav::Left | Nav::Right) {
            self.focus = MenuFocus::Banner(BannerButton::Yes);
            return Effect::None;
        }
        if action == Nav::Up && self.list.focus() == 0 {
            self.focus = MenuFocus::Language;
            return Effect::None;
        }
        if !ctx.settings.low_vision_offered
            && matches!(action, Nav::Down | Nav::FocusNext)
            && self.list.focus() + 1 >= entries.len()
        {
            self.focus = MenuFocus::Banner(BannerButton::Yes);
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
                .map_or(Effect::None, |item| self.activate(*item)),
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

    fn handle_selector(&mut self, action: Nav, len: usize, ctx: &ViewCtx<'_>) -> Effect {
        let to_last = tab_forward(action)
            .map(|forward| !forward)
            .or_else(|| (action == Nav::Up).then_some(true))
            .or_else(|| (action == Nav::Down).then_some(false));
        if let Some(last) = to_last {
            if last && !ctx.settings.low_vision_offered {
                let button = if action == Nav::FocusPrevious {
                    BannerButton::NotNow
                } else {
                    BannerButton::Yes
                };
                self.focus = MenuFocus::Banner(button);
                return Effect::None;
            }
            self.select_item(last, len);
            return Effect::None;
        }
        let chosen = self.picker.on_action(action, ctx.settings.locale);
        language_effect(chosen, ctx.settings)
    }

    fn select_item(&mut self, last: bool, len: usize) {
        self.focus = MenuFocus::Items;
        self.list = MenuList::new();
        if last {
            self.list.on_action(Nav::Up, len);
        }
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
            Some(item) => self.activate(*item),
            None => Effect::None,
        }
    }

    fn activate(&mut self, item: MenuItem) -> Effect {
        match activation(item) {
            Activation::Effect(effect) => *effect,
            Activation::GamesBeforeSeed => {
                self.stage = Stage::Games(GameSelect::before_seed(self.catalog));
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

    /// The banner's own input while it holds the focus. A key the banner does not use falls through;
    /// a key that closes the banner moves focus out without leaving the menu.
    fn banner_input(&mut self, action: Nav, len: usize, ctx: &ViewCtx<'_>) -> Option<Effect> {
        let current = self.banner_focus()?;
        let mut focused = Some(current);
        let outcome = banner::handle_action(&mut focused, action, ctx)?;
        match outcome {
            BannerOutcome::Stay => {
                if let Some(button) = focused {
                    self.focus = MenuFocus::Banner(button);
                }
                Some(Effect::None)
            }
            BannerOutcome::Effect(effect) => {
                self.focus = MenuFocus::Items;
                Some(*effect)
            }
            BannerOutcome::LeaveToMenu => {
                self.focus = MenuFocus::Items;
                Some(Effect::None)
            }
            BannerOutcome::LeaveAbove => {
                self.select_item(true, len);
                Some(Effect::None)
            }
            BannerOutcome::LeaveBelow => {
                self.focus = MenuFocus::Language;
                Some(Effect::None)
            }
        }
    }
}
