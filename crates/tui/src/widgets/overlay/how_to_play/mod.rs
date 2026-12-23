//! The "How to play" window: the rules of one game in short sections (goal, layout, moves,
//! controls, tips), with tabs to switch between the games and a scrollable text. Left and Right
//! change the game, Tab and Shift+Tab switch the main Help tab, Up, Down, PageUp, PageDown, Home,
//! End and the mouse wheel scroll, Esc, Enter or the Close button close it. The controls are read
//! from the key table.

#[cfg(test)]
mod bar_tests;
pub(super) mod content;
#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod options_tests;
pub(crate) mod pages;
#[cfg(test)]
mod render_tests;
#[cfg(feature = "dev")]
mod site_rules;
mod state;
#[cfg(test)]
mod tests;
pub(super) mod view;

use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;

#[cfg(feature = "dev")]
pub use self::content::Block;
#[cfg(feature = "dev")]
pub use self::site_rules::{SiteRuleOption, SiteRulePage, SiteRuleSummary, site_rule_pages};
pub use self::state::{HowToPlay, RulesContext};
#[cfg(test)]
pub use self::view::geometry;
pub use self::view::{draw, geometry_for, text_rows_for};
use super::dialog;
use super::help;
use crate::action::Nav;
use crate::layout::InterfaceSize;
use crate::mouse;
use crate::screens::Effect;
use crate::widgets::scrollbar;

const PAGE_LINES: i32 = 19;

/// Handles a key while the window is open at the default scale.
#[cfg(test)]
pub fn handle(
    state: &mut HowToPlay,
    key: &KeyEvent,
    action: Option<Nav>,
    area: Rect,
) -> Option<Effect> {
    handle_for(state, key, action, area, InterfaceSize::default())
}

/// Handles a key while the window is open. `None` keeps it open; `Some(effect)` closes it.
pub fn handle_for(
    state: &mut HowToPlay,
    _key: &KeyEvent,
    action: Option<Nav>,
    area: Rect,
    size: InterfaceSize,
) -> Option<Effect> {
    let scale = view::scale_in(area, size);
    state.set_layout(
        view::text_rows_for(area, size),
        scale.how_to_play.text_width,
    );
    if let Some(scrolling) = super::scroll::key(action, PAGE_LINES) {
        state.scroll = super::scroll::target(state.scroll, state.max_scroll(), scrolling);
        state.capture_anchor();
        return None;
    }
    match action? {
        Nav::Left => state.switch(false),
        Nav::Right => state.switch(true),
        Nav::Select | Nav::Back => return Some(Effect::None),
        Nav::Up
        | Nav::Down
        | Nav::FocusNext
        | Nav::FocusPrevious
        | Nav::Quit
        | Nav::ForceQuit
        | Nav::Help
        | Nav::Rules
        | Nav::PageUp
        | Nav::PageDown
        | Nav::Home
        | Nav::End => {}
    }
    None
}

/// Handles a mouse event: the wheel scrolls, a click on an arrow or a tab switches the game, a
/// click on Close closes the window (`Some`). `area` is the whole screen.
pub fn handle_mouse_for(
    state: &mut HowToPlay,
    area: Rect,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    let scale = view::scale_in(area, size);
    let geometry = geometry_for(area, size);
    let parts = view::parts(geometry.body);
    let text_width = scale.how_to_play.text_width;
    state.set_layout(parts.text.height, text_width);
    if let Some(scrolling) = super::scroll::wheel(event, help::WHEEL_LINES) {
        state.scroll = super::scroll::target(state.scroll, state.max_scroll(), scrolling);
        state.capture_anchor();
    }
    let track = scrollbar::track_of(parts.text);
    let metrics = state.metrics_for(track.height, text_width);
    if let Some(line) = scrollbar::handle_mouse(event, track, metrics, &mut state.drag) {
        state.scroll_to_line(line);
    }
    let cell = mouse::left_press(event)?;
    if dialog::button_at(&geometry, cell).is_some() {
        return Some(Effect::None);
    }
    click_games(
        state,
        view::tabs_for_selected(parts.game_tabs, &scale.how_to_play, state.rules),
        cell,
    );
    None
}

fn click_games(state: &mut HowToPlay, placed: view::Tabs, cell: (u16, u16)) {
    if mouse::contains(placed.previous, cell) {
        state.switch(false);
    } else if mouse::contains(placed.next, cell) {
        state.switch(true);
    } else if let Some((rules, _)) = placed
        .games
        .iter()
        .find(|(_, rect)| mouse::contains(*rect, cell))
    {
        state.show(*rules);
    }
}
