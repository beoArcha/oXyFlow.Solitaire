//! The docked help window: a column at one side of the screen, full height, beside the board.
//! It is as wide as the room beyond the board's minimum width (between 30 and 60 columns) and
//! exists only when that room is at least 30 columns. Its state, its placement and its keys and
//! mouse live here; [`dock_view`] draws it and builds its text.

use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use ratatui::layout::{Constraint, Layout, Rect};

use super::help;
use super::nav::HelpWindow;
use super::tabs::HelpTab;
use crate::action::Action;
use crate::i18n::{t, tf};
use crate::input::primary_key;

#[cfg(test)]
mod command_tests;
mod command_text;
#[cfg(test)]
mod dock_tests;
pub mod dock_view;
#[cfg(test)]
mod hint_tests;
use crate::layout::{BOARD_MIN_WIDTH, InterfaceSize};
use crate::mouse;
use crate::screens::Effect;
use crate::settings::DockSide;

/// Narrowest docked window at the default scale, matching the guide panel width.
pub const MIN_WIDTH: u16 = InterfaceSize::M.scale().dock.min_width;
/// Widest docked window at the default scale; wider screens leave the rest to the board.
pub const MAX_WIDTH: u16 = InterfaceSize::M.scale().dock.max_width;
const WHEEL_LINES: i32 = 3;
const ARROW_HIT: u16 = 2;

/// Where the keys go while the help window is open: `focused` is true when the docked window has
/// the keys; the board has them otherwise.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DockState {
    pub focused: bool,
}

/// The rows of a docked window: the tab row, the game row, the text and the footer. The text
/// rectangle includes the scroll bar column on its right.
pub struct Parts {
    pub top: Rect,
    pub games: Rect,
    pub text: Rect,
    pub footer: Rect,
}

/// Columns of a docked window on a screen of `area` at `size`: the room beyond the board's
/// minimum width, between the scale's `min_width` and `max_width`. `None` when the room is too
/// small for the window.
pub fn width_in_for(area: Rect, size: InterfaceSize) -> Option<u16> {
    let dock = size.scale().dock;
    let room = area.width.checked_sub(BOARD_MIN_WIDTH)?;
    (room >= dock.min_width).then_some(room.min(dock.max_width))
}

/// Columns of a docked window on a screen of `area` at the default scale.
#[cfg(test)]
pub fn width_in(area: Rect) -> Option<u16> {
    width_in_for(area, InterfaceSize::default())
}

/// The docked window's rectangle and the rest of the screen beside it, for `side` on `area` at
/// the default interface scale.
pub fn split(area: Rect, side: DockSide) -> Option<(Rect, Rect)> {
    split_for(area, side, InterfaceSize::default())
}

/// The docked window's rectangle and the rest of the screen beside it, for `side` on `area` at
/// `size`. `None` when the window stays centred or the screen is too narrow to dock it.
pub fn split_for(area: Rect, side: DockSide, size: InterfaceSize) -> Option<(Rect, Rect)> {
    let width = width_in_for(area, size)?;
    let rest = area.width - width;
    match side {
        DockSide::Centre => None,
        DockSide::Right => Some((
            Rect::new(area.x + rest, area.y, width, area.height),
            Rect::new(area.x, area.y, rest, area.height),
        )),
        DockSide::Left => Some((
            Rect::new(area.x, area.y, width, area.height),
            Rect::new(area.x + width, area.y, rest, area.height),
        )),
    }
}

/// The rows of a docked window inside its border.
pub fn parts(rect: Rect) -> Parts {
    let inner = Rect::new(
        rect.x.saturating_add(1),
        rect.y.saturating_add(1),
        rect.width.saturating_sub(2),
        rect.height.saturating_sub(2),
    );
    let [top, games, text, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    Parts {
        top,
        games,
        text,
        footer,
    }
}

/// Columns the docked text wraps to: the window inside its border, less the margin and the scroll
/// bar column.
pub fn text_width(rect: Rect) -> u16 {
    parts(rect).text.width.saturating_sub(2)
}

/// The label of the placement button in the title bar, for example `Dock: right [d]`, with the key
/// of [`Action::Dock`] from the key table.
pub fn button_label(side: DockSide) -> String {
    let key = primary_key(Action::Dock).unwrap_or_default();
    tf(
        "help.dock.button",
        &[("side", &t(side.label_key())), ("key", &key)],
    )
}

/// The rectangle of the placement button on the top border of a box at `frame`, just inside the
/// right corner.
pub fn button_rect(frame: Rect, side: DockSide) -> Rect {
    let width = u16::try_from(button_label(side).chars().count()).unwrap_or(u16::MAX);
    let corner = frame.right().saturating_sub(1);
    let x = corner.saturating_sub(width).max(frame.x);
    Rect::new(x, frame.y, width.min(corner.saturating_sub(x)), 1)
}

/// Whether `cell` lies on the placement button of the box at `frame`.
pub fn button_hit(frame: Rect, side: DockSide, cell: (u16, u16)) -> bool {
    mouse::contains(button_rect(frame, side), cell)
}

/// The text of the Close button, as the help window words it.
pub fn close_label() -> String {
    help::buttons()
        .first()
        .map(|button| button.label.clone())
        .unwrap_or_default()
}

/// The rectangle of the Close button on the footer row of a docked window at `rect`, at its right.
pub fn close_rect(rect: Rect) -> Rect {
    let footer = parts(rect).footer;
    let width = u16::try_from(close_label().chars().count())
        .unwrap_or(u16::MAX)
        .min(footer.width);
    Rect::new(footer.right().saturating_sub(width), footer.y, width, 1)
}

/// The largest scroll offset of the docked text, in wrapped lines.
pub fn max_scroll(help: &HelpWindow, rect: Rect) -> u16 {
    let total = dock_view::body(help, text_width(rect)).len();
    let view = usize::from(parts(rect).text.height);
    u16::try_from(total.saturating_sub(view)).unwrap_or(u16::MAX)
}

fn scroll(help: &mut HelpWindow, rect: Rect, lines: i32) {
    let max = i32::from(max_scroll(help, rect));
    let target = i32::from(help.scroll()).saturating_add(lines).clamp(0, max);
    help.set_scroll(u16::try_from(target).unwrap_or(0));
}

fn switch_to(help: &mut HelpWindow, tab: HelpTab) {
    if help.tab != tab {
        help.tab = tab;
    }
}

fn switch_tab(help: &mut HelpWindow, forward: bool) {
    let tab = if forward {
        help.tab.next()
    } else {
        help.tab.previous()
    };
    switch_to(help, tab);
}

/// Left or Right: the next or previous sub-tab on tabs with sub-tabs, the next or previous tab
/// otherwise.
fn step(help: &mut HelpWindow, forward: bool) {
    if help.tab.has_sub_tabs() {
        help.step_sub_tab(forward);
    } else {
        switch_tab(help, forward);
    }
}

/// Handles a key while the docked window has the keys. `None` keeps it open; `Some(effect)`
/// closes it. Tab and Shift+Tab step the tabs, Left and Right the games or the tabs, Up, Down,
/// PageUp, PageDown, Home and End scroll, `?` and `i` jump to the Keys and Rules tabs.
pub fn handle_key(
    help: &mut HelpWindow,
    rect: Rect,
    key: &KeyEvent,
    action: Option<Action>,
) -> Option<Effect> {
    let page = i32::from(parts(rect).text.height.max(2)) - 1;
    match key.code {
        KeyCode::PageUp => scroll(help, rect, -page),
        KeyCode::PageDown => scroll(help, rect, page),
        KeyCode::Home => help.set_scroll(0),
        KeyCode::End => help.set_scroll(max_scroll(help, rect)),
        KeyCode::Tab => switch_tab(help, true),
        KeyCode::BackTab => switch_tab(help, false),
        KeyCode::Esc | KeyCode::Enter => return Some(Effect::None),
        _ => match action? {
            Action::Up => scroll(help, rect, -1),
            Action::Down => scroll(help, rect, 1),
            Action::Left => step(help, false),
            Action::Right => step(help, true),
            Action::Select | Action::Back => return Some(Effect::None),
            other @ (Action::Help | Action::Rules) => {
                if let Some(tab) = HelpTab::from_action(other) {
                    switch_to(help, tab);
                }
            }
            Action::FocusNext
            | Action::FocusPrevious
            | Action::Quit
            | Action::ForceQuit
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
            | Action::PageUp
            | Action::PageDown
            | Action::Home
            | Action::End
            | Action::Search
            | Action::ToggleFavourite
            | Action::ToggleUndo
            | Action::ToggleWinnable
            | Action::NextTab
            | Action::PrevTab
            | Action::Listen
            | Action::CheckWinnable
            | Action::CheckAllWinnable => {}
        },
    }
    None
}

/// The first column and the end column (exclusive) of a row's `◄ name ►` text, centred in `row`.
/// Drawing places the text here and the arrows hit-test against it, so both agree on every width.
pub fn span(row: Rect, name: &str) -> (u16, u16) {
    let total = u16::try_from(name.chars().count())
        .unwrap_or(u16::MAX)
        .saturating_add(4);
    let start = row.x.saturating_add(row.width.saturating_sub(total) / 2);
    (start, start.saturating_add(total))
}

/// The arrow of a row that a click lands on: `Some(true)` for the next one, `Some(false)` for the
/// previous one.
fn arrow_at(row: Rect, name: &str, cell: (u16, u16)) -> Option<bool> {
    if !mouse::contains(row, cell) {
        return None;
    }
    let (start, end) = span(row, name);
    if cell.0 >= start && cell.0 < start.saturating_add(ARROW_HIT) {
        Some(false)
    } else if cell.0 < end && cell.0 >= end.saturating_sub(ARROW_HIT) {
        Some(true)
    } else {
        None
    }
}

/// Handles a mouse event on the docked window at `rect`: the wheel scrolls, the arrows of the tab
/// row and of the game row switch tabs and games, and Close closes the window (`Some`). Events
/// outside `rect` are not the window's.
pub fn handle_mouse(help: &mut HelpWindow, rect: Rect, event: &MouseEvent) -> Option<Effect> {
    let cell = (event.column, event.row);
    if !mouse::contains(rect, cell) {
        return None;
    }
    let delta = super::nav::wheel_delta(event, WHEEL_LINES);
    if delta != 0 {
        scroll(help, rect, delta);
    }
    let press = mouse::left_press(event)?;
    if mouse::contains(close_rect(rect), press) {
        return Some(Effect::None);
    }
    let places = parts(rect);
    if let Some(forward) = arrow_at(places.top, &t(help.tab.label_key()), press) {
        switch_tab(help, forward);
    }
    if let Some(label_key) = help.sub_tab_label_key()
        && let Some(forward) = arrow_at(places.games, &t(label_key), press)
    {
        step(help, forward);
    }
    None
}
