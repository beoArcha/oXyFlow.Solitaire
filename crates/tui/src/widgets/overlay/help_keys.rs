//! The Keys tab of the help window, scrollable: the state of its scroll and its scroll bar, and its
//! keys and mouse. It is drawn by [`super::help`], whose two columns it scrolls together.

use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;

use super::dialog;
use super::help::{Columns, Section, VIEW_ROWS, WHEEL_LINES, geometry_for, parts, view_rows_for};
use super::nav;
use super::scroll;
use crate::action::Nav;
use crate::app::Screen;
use crate::layout::InterfaceSize;
use crate::mouse;
use crate::screens::Effect;
use crate::settings::WasteKey;
use crate::widgets::scrollbar::{self, Metrics};

const PAGE_LINES: i32 = 20;

/// The Keys tab of the help window: its first visible line and the text rows the box shows. Both
/// columns scroll together, and the tab scrolls only when the taller column does not fit the box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpKeys {
    pub scroll: u16,
    pub anchor: usize,
    anchor_valid: bool,
    drag: Option<u16>,
    view: u16,
    pub scope: Screen,
    pub waste_key: WasteKey,
    pub best_move: bool,
}

impl Default for HelpKeys {
    fn default() -> Self {
        Self::new()
    }
}

/// Lines of a column: each topic's heading and its rows.
fn height(sections: &[Section]) -> usize {
    sections.iter().map(|section| 1 + section.rows.len()).sum()
}

impl HelpKeys {
    /// The Keys tab opened at the top with the default board scope and waste-key mode.
    pub const fn new() -> Self {
        Self {
            scroll: 0,
            anchor: 0,
            anchor_valid: true,
            drag: None,
            view: VIEW_ROWS as u16,
            scope: Screen::Board,
            waste_key: WasteKey::Automatic,
            best_move: true,
        }
    }

    /// Sets the screen whose bindings are listed in the Keys tab.
    pub const fn with_scope(mut self, scope: Screen) -> Self {
        self.scope = scope;
        self
    }

    /// Sets the effective waste-key mode shown in the Keys list.
    pub const fn with_waste_key(mut self, waste_key: WasteKey) -> Self {
        self.waste_key = waste_key;
        self
    }

    /// Sets whether the Best move binding is shown in the Keys list.
    pub const fn with_best_move(mut self, best_move: bool) -> Self {
        self.best_move = best_move;
        self
    }

    /// The lines of the taller column, the scroll bar's total.
    fn total(&self) -> usize {
        let columns = Columns::new_with(
            InterfaceSize::default().scale().help.key_padding,
            self.scope,
            self.waste_key,
            self.best_move,
        );
        height(&columns.left).max(height(&columns.right))
    }

    /// The largest scroll: the taller column ends on the last text row.
    pub fn max_scroll(&self) -> u16 {
        u16::try_from(self.total().saturating_sub(usize::from(self.view))).unwrap_or(u16::MAX)
    }

    /// Takes the number of text rows the box shows at the current size.
    fn set_view(&mut self, rows: u16) {
        self.view = rows;
    }

    fn scroll_to_line(&mut self, line: usize) {
        let clamped = line.min(usize::from(self.max_scroll()));
        self.scroll = u16::try_from(clamped).unwrap_or(0);
        self.anchor_valid = false;
    }

    /// Takes the docked anchor of the current scroll from `counts`, one non-blank count per row.
    pub(super) fn note_anchor(&mut self, counts: &[usize]) {
        self.anchor = super::scroll_anchor::anchor_of(counts, usize::from(self.scroll));
        self.anchor_valid = true;
    }

    /// Forgets the docked anchor after a scroll in the centred two columns, which have no single
    /// order to count.
    pub(super) fn invalidate_anchor(&mut self) {
        self.anchor_valid = false;
    }

    /// Clamps the centred scroll to `view` rows; its lines do not rewrap, so the offset keeps
    /// its place.
    pub(super) fn reanchor_centred(&mut self, view: u16) {
        self.set_view(view);
        self.scroll = self.scroll.min(self.max_scroll());
    }

    /// Puts the docked scroll on the stored anchor in `counts`, clamped to `view` rows; without a
    /// valid anchor it keeps the offset, clamped, and takes the anchor there.
    pub(super) fn reanchor_docked(&mut self, counts: &[usize], view: u16) {
        self.set_view(view);
        if self.anchor_valid {
            let offset = super::scroll_anchor::offset_of(counts, self.anchor, usize::from(view));
            self.scroll = u16::try_from(offset).unwrap_or(0);
        } else {
            let max = counts.len().saturating_sub(usize::from(view));
            let clamped = usize::from(self.scroll).min(max);
            self.scroll = u16::try_from(clamped).unwrap_or(0);
            self.note_anchor(counts);
        }
    }

    pub(super) fn metrics(&self) -> Metrics {
        Metrics {
            total: self.total(),
            view: usize::from(self.view),
            offset: usize::from(self.scroll),
        }
    }
}

/// Handles a key while the Keys tab is open: Up, Down, PageUp, PageDown, Home and End scroll; Esc,
/// Enter, Select and Back close the window (`Some`). Tab and the other keys are the tab keys.
pub fn handle_key_for(
    state: &mut HelpKeys,
    key: &KeyEvent,
    action: Option<Nav>,
    area: Rect,
    size: InterfaceSize,
) -> Option<Effect> {
    state.set_view(view_rows_for(area, size));
    if let Some(scrolling) = scroll::key(action, PAGE_LINES) {
        let before = state.scroll;
        state.scroll = scroll::target(state.scroll, state.max_scroll(), scrolling);
        if state.scroll != before {
            state.invalidate_anchor();
        }
        return None;
    }
    nav::close_help(key, action)
}

/// Handles a mouse event: the wheel and the scroll bar scroll, a click on Close closes the window.
pub fn handle_mouse_for(
    state: &mut HelpKeys,
    area: Rect,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    let geometry = geometry_for(area, size);
    let (_, text, _, _) = parts(geometry.body);
    state.set_view(text.height);
    if let Some(scrolling) = scroll::wheel(event, WHEEL_LINES) {
        let before = state.scroll;
        state.scroll = scroll::target(state.scroll, state.max_scroll(), scrolling);
        if state.scroll != before {
            state.invalidate_anchor();
        }
    }
    let track = scrollbar::track_of(text);
    let metrics = state.metrics();
    if let Some(line) = scrollbar::handle_mouse(event, track, metrics, &mut state.drag) {
        state.scroll_to_line(line);
    }
    let cell = mouse::left_press(event)?;
    dialog::button_at(&geometry, cell).map(|_| Effect::None)
}
