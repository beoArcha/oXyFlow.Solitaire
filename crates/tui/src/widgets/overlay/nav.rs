//! The unified help window state and tab navigation: switching between Keys, Rules and Command
//! line while keeping each tab's scroll, the chosen game and the active waste-key mode.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use ratatui::layout::Rect;

use super::how_to_play::HowToPlay;
use super::tabs::{self, HelpTab};
use super::{CommandLine, HELP_TITLE_KEY, HelpKeys, command_line, help, help_keys, how_to_play};
use crate::action::{Nav, Screen};
use crate::effect::Effect;
use crate::game_ui::rules_name_key;
use crate::glyphs::Glyphs;
use crate::i18n::t;
use crate::layout::InterfaceSize;
use crate::mouse;
use crate::settings::WasteKey;
use crate::view::ViewCtx;
use crate::widgets::footer::FooterMap;
use oxysol_core::GameFamily;

/// The single help window holding its active tab, the three tab states and one waste-key mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpWindow {
    pub tab: HelpTab,
    pub keys: HelpKeys,
    pub rules: HowToPlay,
    pub command_line: CommandLine,
    pub waste_key: WasteKey,
    /// The row of the docked window's scroll thumb that the mouse holds.
    pub(super) docked_drag: Option<u16>,
}

impl Default for HelpWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl HelpWindow {
    /// Opens the help window on the Keys tab.
    pub const fn new() -> Self {
        Self {
            tab: HelpTab::Keys,
            keys: HelpKeys::new(),
            rules: HowToPlay::new(GameFamily::Klondike).reached_from_help(),
            command_line: CommandLine::new(),
            waste_key: WasteKey::Automatic,
            docked_drag: None,
        }
    }

    /// Opens the help window on the Rules tab with `rules`.
    pub const fn for_rules(rules: HowToPlay) -> Self {
        Self {
            tab: HelpTab::Rules,
            keys: HelpKeys::new().with_waste_key(rules.waste_key),
            rules,
            command_line: CommandLine::new(),
            waste_key: rules.waste_key,
            docked_drag: None,
        }
    }

    /// Opens the help window on the Command line tab.
    pub const fn for_command_line() -> Self {
        Self {
            tab: HelpTab::CommandLine,
            ..Self::new()
        }
    }

    /// Sets the screen whose bindings are listed in the Keys tab.
    pub const fn with_scope(mut self, scope: Screen) -> Self {
        self.keys.scope = scope;
        self
    }

    /// Updates the screen whose bindings are listed in the Keys tab.
    pub fn set_scope(&mut self, scope: Screen) {
        self.keys.scope = scope;
    }

    /// Sets the effective waste-key mode shown by the Keys and Rules tabs.
    pub const fn with_waste_key(mut self, waste_key: WasteKey) -> Self {
        self.waste_key = waste_key;
        self.keys.waste_key = waste_key;
        self.rules.waste_key = waste_key;
        self
    }

    /// Updates the effective waste-key mode across the window and its tabs.
    pub fn set_waste_key(&mut self, waste_key: WasteKey) {
        self.waste_key = waste_key;
        self.sync_waste_key();
    }

    /// Updates whether the Best move binding is shown in the Keys tab.
    pub fn set_best_move(&mut self, best_move: bool) {
        self.keys.best_move = best_move;
    }

    pub(super) fn sync_waste_key(&mut self) {
        self.keys.waste_key = self.waste_key;
        self.rules.waste_key = self.waste_key;
    }

    /// Localization key for the window title.
    pub const fn title_key(&self) -> &'static str {
        match self.tab {
            HelpTab::Rules => self.rules.title_key(),
            HelpTab::Keys | HelpTab::CommandLine => HELP_TITLE_KEY,
        }
    }

    /// The window title with `{sep}` filled from `glyphs` on the Rules tab.
    pub fn title(&self, glyphs: &Glyphs) -> String {
        match self.tab {
            HelpTab::Rules => self.rules.title(glyphs),
            HelpTab::Keys | HelpTab::CommandLine => t(self.title_key()).into_owned(),
        }
    }

    /// Steps the sub-tabs of the active tab when it owns any.
    pub fn step_sub_tab(&mut self, forward: bool) {
        match self.tab {
            HelpTab::Rules => self.rules.switch(forward),
            HelpTab::Keys | HelpTab::CommandLine => {}
        }
    }

    /// Localization key of the active sub-tab's name, if this tab has sub-tabs.
    pub fn sub_tab_label_key(&self) -> Option<String> {
        match self.tab {
            HelpTab::Rules => Some(rules_name_key(self.rules.rules)),
            HelpTab::Keys | HelpTab::CommandLine => None,
        }
    }

    /// Scroll offset of the active tab.
    pub const fn scroll(&self) -> u16 {
        match self.tab {
            HelpTab::Keys => self.keys.scroll,
            HelpTab::Rules => self.rules.scroll,
            HelpTab::CommandLine => self.command_line.scroll,
        }
    }

    /// Sets the scroll offset of the active tab.
    pub fn set_scroll(&mut self, scroll: u16) {
        match self.tab {
            HelpTab::Keys => self.keys.scroll = scroll,
            HelpTab::Rules => self.rules.scroll = scroll,
            HelpTab::CommandLine => self.command_line.scroll = scroll,
        }
    }

    /// Puts every tab's scroll on its stored anchor for the form it takes in `area`: the docked
    /// rectangle `docked`, or the centred box when it is `None`. The centred Keys tab only
    /// clamps, because its two columns have no single order to count.
    pub fn reanchor(&mut self, area: Rect, size: InterfaceSize, docked: Option<Rect>) {
        self.sync_waste_key();
        match docked {
            Some(rect) => {
                let view = super::dock::parts(rect).text.height;
                for tab in [HelpTab::Keys, HelpTab::Rules, HelpTab::CommandLine] {
                    let mut probe = *self;
                    probe.tab = tab;
                    let rows = super::dock::dock_view::body(&probe, super::dock::text_width(rect));
                    let counts = super::scroll_anchor::counts_of_rows(&rows);
                    match tab {
                        HelpTab::Keys => self.keys.reanchor_docked(&counts, view),
                        HelpTab::Rules => self.rules.apply_anchor(&counts, view),
                        HelpTab::CommandLine => self.command_line.apply_anchor(&counts, view),
                    }
                }
            }
            None => {
                let scale = help::scale_in(area, size);
                let rows = how_to_play::content::rows_for_mode(
                    self.rules.rules,
                    self.rules.options,
                    self.rules.waste_key,
                    scale.how_to_play.text_width,
                );
                let counts = super::scroll_anchor::counts_of_rows(&rows);
                self.rules
                    .apply_anchor(&counts, how_to_play::text_rows_for(area, size));
                let counts = super::scroll_anchor::counts_of_lines(&command_line::lines());
                self.command_line
                    .apply_anchor(&counts, help::view_rows_for(area, size));
                self.keys.reanchor_centred(help::view_rows_for(area, size));
            }
        }
    }
}

/// The tab a key switches to. Tab and Shift+Tab step between the main Help tabs from every tab;
/// Left and Right step the top tabs when the active tab has no sub-tabs. The Help and Rules keys
/// jump directly.
pub fn target(tab: HelpTab, key: &KeyEvent, action: Option<Nav>) -> Option<HelpTab> {
    match key.code {
        KeyCode::Tab => return Some(tab.next()),
        KeyCode::BackTab => return Some(tab.previous()),
        _ => {}
    }
    let action = action?;
    if let Some(target) = HelpTab::from_nav(action) {
        return (target != tab).then_some(target);
    }
    if !tab.has_sub_tabs() {
        if action == Nav::Right {
            return Some(tab.next());
        }
        if action == Nav::Left {
            return Some(tab.previous());
        }
    }
    None
}

pub fn close_help(key: &KeyEvent, action: Option<Nav>) -> Option<Effect> {
    let closes = matches!(key.code, KeyCode::Esc | KeyCode::Enter)
        || matches!(action, Some(Nav::Select | Nav::Back));
    closes.then_some(Effect::None)
}

/// The tab a click on the top row leads to: a tab, or an arrow while the row shows its arrows.
/// `body` is the box body of the window, the same rectangle drawing uses.
pub fn clicked_tab(current: HelpTab, body: Rect, event: &MouseEvent) -> Option<HelpTab> {
    let cell = mouse::left_press(event)?;
    let row = tabs::top_row(body);
    let placed = tabs::top_tabs(row);
    let arrows_shown = !current.has_sub_tabs();
    placed
        .tab_at(cell)
        .or_else(|| placed.arrow_target(current, cell).filter(|_| arrows_shown))
        .filter(|tab| *tab != current)
}

/// Draws the active tab of the centred help window.
pub fn draw(frame: &mut Frame, area: Rect, state: &HelpWindow, ctx: &ViewCtx<'_>) -> FooterMap {
    let mut synced = *state;
    synced.sync_waste_key();
    match synced.tab {
        HelpTab::Keys => help::draw(frame, area, &synced.keys, ctx),
        HelpTab::Rules => how_to_play::draw(frame, area, &synced.rules, ctx),
        HelpTab::CommandLine => command_line::draw(frame, area, &synced.command_line, ctx),
    }
}

/// Handles a key while the centred help window is open.
pub fn handle_for(
    state: &mut HelpWindow,
    key: &KeyEvent,
    action: Option<Nav>,
    area: Rect,
    size: InterfaceSize,
) -> Option<Effect> {
    if let Some(target) = target(state.tab, key, action) {
        state.tab = target;
        return None;
    }
    state.sync_waste_key();
    match state.tab {
        HelpTab::Keys => help_keys::handle_key_for(&mut state.keys, key, action, area, size),
        HelpTab::Rules => how_to_play::handle_for(&mut state.rules, key, action, area, size),
        HelpTab::CommandLine => {
            command_line::handle_for(&mut state.command_line, key, action, area, size)
        }
    }
}

/// Handles a mouse event while the centred help window is open.
pub fn handle_mouse_for(
    state: &mut HelpWindow,
    area: Rect,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    let body = help::geometry_for(area, size).body;
    if let Some(target) = clicked_tab(state.tab, body, event) {
        state.tab = target;
        return None;
    }
    state.sync_waste_key();
    match state.tab {
        HelpTab::Keys => help_keys::handle_mouse_for(&mut state.keys, area, event, size),
        HelpTab::Rules => how_to_play::handle_mouse_for(&mut state.rules, area, event, size),
        HelpTab::CommandLine => {
            command_line::handle_mouse_for(&mut state.command_line, area, event, size)
        }
    }
}
