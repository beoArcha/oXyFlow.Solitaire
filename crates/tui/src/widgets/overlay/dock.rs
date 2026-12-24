//! The docked help window: a column at one side of the screen, full height, beside the board.
//! It is as wide as the room beyond the board's minimum width, clamped to the active scale's
//! `min_width` and `max_width` (30 and 60 columns at the default scale), and exists only when
//! that room reaches `min_width`. Its state, its placement and its keys and mouse live here;
//! [`dock_view`] draws it and builds its text.

use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use ratatui::layout::{Constraint, Layout, Rect};

use super::dialog;
use super::help;
use super::nav::HelpWindow;
use super::tabs::HelpTab;
use crate::action::{DockCommand, Nav};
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
use crate::effect::Effect;
use crate::layout::{BOARD_MIN_WIDTH, InterfaceSize};
use crate::mouse;
use crate::settings::DockSide;
use crate::widgets::scrollbar::{self, Metrics};

/// Narrowest docked window at the default scale.
pub const MIN_WIDTH: u16 = InterfaceSize::M.scale().dock.min_width;
/// Widest docked window at the default scale; wider screens leave the rest to the board.
pub const MAX_WIDTH: u16 = InterfaceSize::M.scale().dock.max_width;
/// Rows a docked window border takes: one on the top and one on the bottom.
const BORDER_ROWS: u16 = 2;
/// Columns reserved beside the wrapped text: the left margin and the scroll bar column.
const TEXT_SIDE_COLUMNS: u16 = 2;
/// Columns the arrows and spaces add around a row's centred label.
const ROW_ARROW_COLUMNS: u16 = 4;
/// Columns at each end of a centred row's label that register an arrow click.
const ARROW_HIT: u16 = 2;
/// Cells around the title in its span that are not title text: the corner, the two blanks of the
/// span and the one border cell that stays between the title and the placement button.
pub(super) const TITLE_BORDER_CELLS: u16 = 4;
/// Columns at the right end of the top border that the placement button never takes: the corner
/// and the one free cell between the label and the corner.
const BUTTON_END_COLUMNS: u16 = 2;
/// Narrowest title room that keeps the key in the placement button label.
const MIN_TITLE_ROOM: u16 = 2;

/// Where the keys go while the help window is open: `focused` is true when the docked window has
/// the keys; the board has them otherwise. `holds_press` is true from a left press over the docked
/// window to its release: the drags in between are the window's wherever the pointer goes, as those
/// of a press on the board are the board's. Any other input ends it, because a terminal can lose
/// the release.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DockState {
    pub focused: bool,
    pub holds_press: bool,
}

/// The rows of a docked window: the tab row, the game row, the text, the scroll-position row
/// and the footer. The text rectangle includes the scroll bar column on its right.
pub struct Parts {
    pub top: Rect,
    pub games: Rect,
    pub text: Rect,
    pub position: Rect,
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
        rect.width.saturating_sub(dialog::BORDER_COLUMNS),
        rect.height.saturating_sub(BORDER_ROWS),
    );
    let [top, games, text, position, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    Parts {
        top,
        games,
        text,
        position,
        footer,
    }
}

/// Columns the docked text wraps to: the window inside its border, less the margin and the scroll
/// bar column.
pub fn text_width(rect: Rect) -> u16 {
    parts(rect).text.width.saturating_sub(TEXT_SIDE_COLUMNS)
}

/// The label of the placement button in the title bar, for example `Dock: right [d]`, with the key
/// of [`DockCommand::Toggle`] from the key table.
pub fn button_label(side: DockSide) -> String {
    let key = primary_key(DockCommand::Toggle).unwrap_or_default();
    tf(
        "help.dock.button",
        &[("side", &t(side.label_key())), ("key", &key)],
    )
}

/// The label of the placement button when docking is not possible at this width: the key in
/// parentheses instead of brackets, so the unavailable key reads differently without colour.
pub fn unavailable_button_label(side: DockSide) -> String {
    let key = primary_key(DockCommand::Toggle).unwrap_or_default();
    button_label(side).replace(&format!("[{key}]"), &format!("({key})"))
}

/// The placement button label that fits a box at `frame`: the full label, or the label without
/// its key part when the full one would leave the title no room, so the title degrades by
/// shortening its name instead of vanishing.
pub fn button_label_for(frame: Rect, side: DockSide, available: bool) -> String {
    let full = if available {
        button_label(side)
    } else {
        unavailable_button_label(side)
    };
    let room = frame
        .width
        .saturating_sub(dialog::columns_of(&full))
        .saturating_sub(TITLE_BORDER_CELLS + BUTTON_END_COLUMNS);
    if room >= MIN_TITLE_ROOM {
        return full;
    }
    let key = primary_key(DockCommand::Toggle).unwrap_or_default();
    let marked = if available {
        format!("[{key}]")
    } else {
        format!("({key})")
    };
    full.replace(&format!(" {marked}"), "")
        .trim_end()
        .to_owned()
}

/// The rectangle of a placement button with `label` on the top border of a box at `frame`, one
/// cell inside the right corner so a free cell stays between the label and the corner.
pub fn button_rect_for(frame: Rect, label: &str) -> Rect {
    let width = dialog::columns_of(label);
    let corner = frame.right().saturating_sub(BUTTON_END_COLUMNS);
    let x = corner.saturating_sub(width).max(frame.x);
    Rect::new(x, frame.y, width.min(corner.saturating_sub(x)), 1)
}

/// The rectangle of the placement button on the top border of a box at `frame`, for the label
/// that fits there. The bracketed and parenthesised keys are equally wide, so the rectangle is
/// the same whether the key is available or not.
pub fn button_rect(frame: Rect, side: DockSide) -> Rect {
    button_rect_for(frame, &button_label_for(frame, side, true))
}

/// Whether `cell` lies on the placement button of the box at `frame`.
#[cfg(test)]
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

/// The rectangle of the Close button on the footer row of a docked window at `rect`, at its
/// right with one free cell between it and the right border.
pub fn close_rect(rect: Rect) -> Rect {
    let footer = parts(rect).footer;
    let width = dialog::columns_of(&close_label()).min(footer.width);
    Rect::new(
        footer.right().saturating_sub(1).saturating_sub(width),
        footer.y,
        width,
        1,
    )
}

/// The largest scroll offset of the docked text, in wrapped lines.
pub fn max_scroll(help: &HelpWindow, rect: Rect) -> u16 {
    let total = dock_view::body(help, text_width(rect)).len();
    let view = usize::from(parts(rect).text.height);
    u16::try_from(total.saturating_sub(view)).unwrap_or(u16::MAX)
}

fn capture_anchor(help: &mut HelpWindow, rect: Rect) {
    let rows = dock_view::body(help, text_width(rect));
    let counts = super::scroll_anchor::counts_of_rows(&rows);
    match help.tab {
        HelpTab::Keys => help.keys.note_anchor(&counts),
        HelpTab::Rules => help.rules.note_anchor(&counts),
        HelpTab::CommandLine => help.command_line.note_anchor(&counts),
    }
}

fn switch_tab(help: &mut HelpWindow, forward: bool) {
    help.tab = if forward {
        help.tab.next()
    } else {
        help.tab.previous()
    };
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
    action: Option<Nav>,
) -> Option<Effect> {
    let page = i32::from(parts(rect).text.height.saturating_sub(1).max(1));
    if let Some(scrolling) = super::scroll::key(action, page) {
        let max = max_scroll(help, rect);
        help.set_scroll(super::scroll::target(help.scroll(), max, scrolling));
        capture_anchor(help, rect);
        return None;
    }
    match key.code {
        KeyCode::Tab => switch_tab(help, true),
        KeyCode::BackTab => switch_tab(help, false),
        KeyCode::Esc | KeyCode::Enter => return Some(Effect::None),
        _ => match action? {
            Nav::Left => step(help, false),
            Nav::Right => step(help, true),
            Nav::Select | Nav::Back => return Some(Effect::None),
            other @ (Nav::Help | Nav::Rules) => {
                if let Some(tab) = HelpTab::from_nav(other) {
                    help.tab = tab;
                }
            }
            Nav::Up
            | Nav::Down
            | Nav::FocusNext
            | Nav::FocusPrevious
            | Nav::Quit
            | Nav::ForceQuit
            | Nav::PageUp
            | Nav::PageDown
            | Nav::Home
            | Nav::End => {}
        },
    }
    None
}

/// The first column and the end column (exclusive) of a row's `◄ name ►` text, centred in `row`.
/// Drawing places the text here and the arrows hit-test against it, so both agree on every width.
pub fn span(row: Rect, name: &str) -> (u16, u16) {
    let total = dialog::columns_of(name).saturating_add(ROW_ARROW_COLUMNS);
    let start = row.x.saturating_add(row.width.saturating_sub(total) / 2);
    (start, start.saturating_add(total))
}

/// The cells of a row's arrows that take a click: the previous one, then the next one.
fn arrow_rects(row: Rect, name: &str) -> [Rect; 2] {
    let (start, end) = span(row, name);
    [start, end.saturating_sub(ARROW_HIT)]
        .map(|x| Rect::new(x, row.y, ARROW_HIT, row.height).intersection(row))
}

/// The arrows of the tab row of the window docked at `rect`.
pub fn tab_arrows(help: &HelpWindow, rect: Rect) -> [Rect; 2] {
    arrow_rects(parts(rect).top, &t(help.tab.label_key()))
}

/// The arrows of the game row, on the tab that has one.
pub fn game_arrows(help: &HelpWindow, rect: Rect) -> Option<[Rect; 2]> {
    let label_key = help.sub_tab_label_key()?;
    Some(arrow_rects(parts(rect).games, &t(&label_key)))
}

/// The arrow that a click lands on: `Some(true)` for the next one, `Some(false)` for the previous
/// one.
fn arrow_at([previous, next]: [Rect; 2], cell: (u16, u16)) -> Option<bool> {
    if mouse::contains(previous, cell) {
        Some(false)
    } else {
        mouse::contains(next, cell).then_some(true)
    }
}

/// The scroll bar of the window docked at `rect`: the line it scrolls to, if the event scrolls.
fn scroll_bar_line(help: &mut HelpWindow, rect: Rect, event: &MouseEvent) -> Option<u16> {
    let text = parts(rect).text;
    let max = max_scroll(help, rect);
    let view = usize::from(text.height);
    let metrics = Metrics {
        total: usize::from(max) + view,
        view,
        offset: usize::from(help.scroll().min(max)),
    };
    let track = scrollbar::track_of(text);
    let line = scrollbar::handle_mouse(event, track, metrics, &mut help.docked_drag)?;
    Some(u16::try_from(line).unwrap_or(max).min(max))
}

/// Handles a mouse event on the docked window at `rect`: the wheel and the scroll bar scroll, the
/// arrows of the tab row and of the game row switch tabs and games, and Close closes the window
/// (`Some`). A drag of the scroll thumb goes on past the edge; no other event outside `rect` does
/// anything.
pub fn handle_mouse(help: &mut HelpWindow, rect: Rect, event: &MouseEvent) -> Option<Effect> {
    if let Some(line) = scroll_bar_line(help, rect, event) {
        help.set_scroll(line);
        capture_anchor(help, rect);
        return None;
    }
    if !mouse::contains(rect, (event.column, event.row)) {
        return None;
    }
    if let Some(scrolling) = super::scroll::wheel(event, help::WHEEL_LINES) {
        let max = max_scroll(help, rect);
        help.set_scroll(super::scroll::target(help.scroll(), max, scrolling));
        capture_anchor(help, rect);
    }
    let press = mouse::left_press(event)?;
    if mouse::contains(close_rect(rect), press) {
        return Some(Effect::None);
    }
    if let Some(forward) = arrow_at(tab_arrows(help, rect), press) {
        switch_tab(help, forward);
    }
    if let Some(arrows) = game_arrows(help, rect)
        && let Some(forward) = arrow_at(arrows, press)
    {
        step(help, forward);
    }
    None
}
