//! The possible moves window: the entries of the side panel as a box over the board, for screens
//! narrower than the panel needs. Up and Down (or Tab) choose an entry or the Close button, Enter
//! or a click runs an active one and refreshes the list (closing only if the action opens another
//! dialog or leaves the board), an inactive one does nothing; the moves key, Esc or the Close
//! button close it.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::dialog::{self, Button, Geometry};
use super::help;
use crate::action::{Action, BoardCommand, Nav};
use crate::effect::Effect;
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::layout::{InterfaceSize, Scale};
use crate::mouse::{self, contains};
use crate::screens::ViewCtx;
use crate::screens::focus::{step, tab_forward};
use crate::theme::Token;
use crate::widgets::footer::{self, FooterMap, Segment};
use crate::widgets::moves::{MoveEntry, available_first, entry_style, row_text};

/// The open window: the current entries with available ones first, and the index that has the
/// focus (entries, then Close).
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

    /// Replaces `entries` with `available_first(&entries)` and keeps `focus` inside the ring.
    pub fn refresh(&mut self, entries: Vec<MoveEntry>) {
        self.entries = available_first(&entries);
        self.focus = self.focus.min(self.entries.len());
        self.refused = false;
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

/// Columns around the footer row inside the box: one border and one margin on each side.
const FOOTER_COLUMNS: u16 = dialog::BORDER_COLUMNS + 2;
/// Columns between the hint and the close segment of the footer row.
const FOOTER_GAP: usize = 3;

/// The hint and the close segment of the footer row, with the keys of this locale.
fn footer_texts() -> (String, String) {
    let hint = tf(
        "board.moves.window_footer",
        &[
            ("up", &key_name(Nav::Up)),
            ("down", &key_name(Nav::Down)),
            ("select", &key_name(Nav::Select)),
        ],
    );
    let close = tf(
        "board.moves.window_close",
        &[
            ("key", &key_name(BoardCommand::Moves)),
            ("back", &key_name(Nav::Back)),
        ],
    );
    (hint, close)
}

fn footer_width() -> u16 {
    let (hint, close) = footer_texts();
    let line = Line::from(vec![
        Span::raw(hint),
        Span::raw(" ".repeat(FOOTER_GAP)),
        Span::raw(close),
    ]);
    u16::try_from(line.width()).unwrap_or(u16::MAX)
}

/// The width of the box at `scale`: the configured width, widened to what the footer row
/// needs, so the footer is not cut off in any language.
fn box_width(scale: &Scale) -> u16 {
    scale
        .moves_window
        .box_width
        .max(footer_width().saturating_add(FOOTER_COLUMNS))
}

/// The box of the window, centered in `area` at `size`; it is as tall as the list.
pub fn geometry_for(area: Rect, state: &MovesWindow, size: InterfaceSize) -> Geometry {
    let resolved = size.fit(|scale| box_width(scale) <= area.width);
    let width = box_width(resolved.scale()).min(area.width);
    dialog::boxed_for(area, width, state.rows(), &buttons(state), resolved)
}

fn split(body: Rect) -> (Rect, Rect) {
    let [text, footer] = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(body);
    (text, footer)
}

pub(super) fn entry_rows(area: Rect, state: &MovesWindow, size: InterfaceSize) -> Vec<Rect> {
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

fn key_name(action: impl Into<Action>) -> String {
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
    let (hint, close) = footer_texts();
    let segments = [
        Segment::plain(hint),
        Segment::plain(" ".repeat(FOOTER_GAP)),
        Segment::button(BoardCommand::Moves, close),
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
pub fn handle(state: &mut MovesWindow, _key: &KeyEvent, action: Option<Nav>) -> Option<Effect> {
    let action = action?;
    if let Some(forward) = tab_forward(action) {
        state.focus_by(forward);
        return None;
    }
    match action {
        Nav::Up => state.focus_by(false),
        Nav::Down => state.focus_by(true),
        Nav::Select => return state.run_focused(),
        Nav::Back => return Some(Effect::None),
        Nav::Left
        | Nav::Right
        | Nav::FocusNext
        | Nav::FocusPrevious
        | Nav::PageUp
        | Nav::PageDown
        | Nav::Home
        | Nav::End
        | Nav::Quit
        | Nav::ForceQuit
        | Nav::Help
        | Nav::Rules => {}
    }
    None
}

/// Handles a mouse event: a click on an active entry runs it, a click on an inactive one focuses
/// it and marks it refused, and a click on Close closes the window.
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
