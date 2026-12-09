//! The possible moves window: the entries of the side panel as a box over the board, for screens
//! narrower than the panel needs. Up and Down (or Tab) choose an entry or the Close button, Enter
//! or a click runs an active one and closes the window, an inactive one does nothing; the moves key,
//! Esc or the Close button close it. The entries are fixed when the window opens: the board stands
//! still behind it.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::dialog::{self, Button, Geometry};
use super::help;
use crate::action::Action;
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::layout::InterfaceSize;
use crate::mouse::{self, contains};
use crate::screens::focus::{step, tab_forward};
use crate::screens::{Effect, ViewCtx};
use crate::theme::Token;
use crate::widgets::footer::{self, FooterMap, Segment};
use crate::widgets::moves::{MoveEntry, available_first, entry_style, row_text};

/// The open window: the entries as they were when it opened, available ones first, and the index
/// that has the focus (entries, then Close).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovesWindow {
    pub entries: Vec<MoveEntry>,
    pub focus: usize,
    pub(super) refused: bool,
}

impl MovesWindow {
    /// The window over `entries`, the available ones listed first and the focus on the first row.
    pub fn new(entries: Vec<MoveEntry>) -> Self {
        Self {
            entries: available_first(&entries),
            focus: 0,
            refused: false,
        }
    }

    fn rows(&self) -> u16 {
        u16::try_from(self.entries.len() + 1).unwrap_or(u16::MAX)
    }

    fn ring_len(&self) -> usize {
        self.entries.len() + 1
    }

    fn focus_by(&mut self, step_forward: bool) {
        self.focus = step(self.focus, self.ring_len(), step_forward);
    }

    fn run_focused(&mut self) -> Option<Effect> {
        if self.focus == self.entries.len() {
            return Some(Effect::None);
        }
        let entry = self.entries.get(self.focus)?;
        self.refused = !entry.active;
        entry.active.then_some(Effect::Board(entry.action))
    }
}

fn buttons(state: &MovesWindow) -> Vec<Button> {
    let mut list = help::buttons();
    if let Some(close) = list.first_mut() {
        close.focused = state.focus == state.entries.len();
    }
    list
}

/// The box of the window, centered in `area` at `size`; it is as tall as the list.
pub fn geometry_for(area: Rect, state: &MovesWindow, size: InterfaceSize) -> Geometry {
    let resolved = size.fit(|scale| scale.moves_window.box_width <= area.width);
    dialog::boxed_for(
        area,
        resolved.scale().moves_window.box_width,
        state.rows(),
        &buttons(state),
        resolved,
    )
}

fn split(body: Rect) -> (Rect, Rect) {
    let [text, footer] = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(body);
    (text, footer)
}

fn entry_rows(area: Rect, state: &MovesWindow, size: InterfaceSize) -> Vec<Rect> {
    let text = split(geometry_for(area, state, size).body)
        .0
        .inner(Margin::new(1, 0));
    (0..state.entries.len())
        .map(|index| {
            let y = text
                .y
                .saturating_add(u16::try_from(index).unwrap_or(u16::MAX));
            Rect::new(text.x, y, text.width, 1).intersection(text)
        })
        .collect()
}

fn with_reason(entry: &MoveEntry) -> MoveEntry {
    let label = match &entry.reason {
        Some(reason) => format!("{}: {reason}", entry.label),
        None => entry.label.clone(),
    };
    MoveEntry {
        label,
        ..entry.clone()
    }
}

fn key_name(action: Action) -> String {
    primary_key(action).unwrap_or_default()
}

/// Draws the window over `area` and returns its footer buttons.
pub fn draw(frame: &mut Frame, area: Rect, state: &MovesWindow, ctx: &ViewCtx<'_>) -> FooterMap {
    let size = ctx.settings.interface_size;
    let geometry = geometry_for(area, state, size);
    dialog::draw_box(frame, &geometry, &t("board.moves.window_title"), ctx);
    let (_, footer_row) = split(geometry.body);
    for ((index, entry), row) in state
        .entries
        .iter()
        .enumerate()
        .zip(entry_rows(area, state, size))
    {
        let focused = index == state.focus;
        let text = row_text(
            &with_reason(entry),
            focused,
            " ",
            usize::from(row.width),
            ctx,
        );
        frame.render_widget(
            Paragraph::new(Line::styled(text, entry_style(entry, focused, false, ctx))),
            row,
        );
    }
    let hint = tf(
        "board.moves.window_footer",
        &[
            ("up", &key_name(Action::Up)),
            ("down", &key_name(Action::Down)),
            ("select", &key_name(Action::Select)),
        ],
    );
    let close = tf(
        "board.moves.window_close",
        &[
            ("key", &key_name(Action::Moves)),
            ("back", &key_name(Action::Back)),
        ],
    );
    let segments = [
        Segment::plain(hint),
        Segment::plain("   "),
        Segment::button(Action::Moves, close),
    ];
    let muted = ctx.theme.style(Token::TextMuted, Token::Surface);
    let buttons_drawn = footer::draw(
        frame,
        footer_row.inner(Margin::new(1, 0)),
        &segments,
        Alignment::Left,
        muted,
        ctx,
    );
    dialog::draw_buttons(frame, &geometry, &buttons(state), ctx);
    buttons_drawn
}

/// Handles a key while the window is open. `None` keeps it open; `Some(effect)` closes it.
pub fn handle(state: &mut MovesWindow, _key: &KeyEvent, action: Option<Action>) -> Option<Effect> {
    let action = action?;
    if let Some(forward) = tab_forward(action) {
        state.focus_by(forward);
        return None;
    }
    match action {
        Action::Up => state.focus_by(false),
        Action::Down => state.focus_by(true),
        Action::Select => return state.run_focused(),
        Action::Back | Action::Moves => return Some(Effect::None),
        Action::Left
        | Action::Right
        | Action::FocusNext
        | Action::FocusPrevious
        | Action::PageUp
        | Action::PageDown
        | Action::Home
        | Action::End
        | Action::Quit
        | Action::ForceQuit
        | Action::Help
        | Action::Rules
        | Action::Dock
        | Action::DockFocus
        | Action::Guide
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
        | Action::Search
        | Action::ToggleFavourite
        | Action::ToggleUndo
        | Action::ToggleWinnable
        | Action::NextTab
        | Action::PrevTab
        | Action::Listen
        | Action::CheckWinnable
        | Action::CheckAllWinnable => {}
    }
    None
}

/// Handles a mouse event: a click on an active entry runs it, a click on an inactive one only
/// focuses it, a click on Close closes the window.
pub fn handle_mouse_for(
    state: &mut MovesWindow,
    area: Rect,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    let cell = mouse::left_press(event)?;
    let hit = entry_rows(area, state, size)
        .iter()
        .position(|row| contains(*row, cell));
    if let Some(index) = hit {
        state.focus = index;
        return state.run_focused();
    }
    dialog::button_at(&geometry_for(area, state, size), cell).map(|_| {
        state.focus = state.entries.len();
        Effect::None
    })
}

#[cfg(test)]
#[path = "moves_window_tests.rs"]
mod tests;
