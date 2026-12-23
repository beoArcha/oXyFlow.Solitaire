//! Dev-only layout trace recorded during each draw pass.
//! Compiled out completely when the `dev` feature is disabled.

use std::cell::RefCell;

use ratatui::layout::Rect;
use ratatui::text::Line;
use serde::Serialize;

use crate::widgets::text::columns_of;

/// The UI role of a traced widget draw call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceRole {
    Footer,
    Status,
    Column,
    Modal,
    Tooltip,
    Pane,
    /// One line of text in the cells it may use.
    Text,
    /// The frame or halo around a card.
    Aura,
}

/// One widget draw observation recorded during a frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEntry {
    pub role: TraceRole,
    pub rect: Rect,
    pub wanted_width: u16,
    pub wanted_height: u16,
    pub primary_focus: bool,
    pub hovered: bool,
    /// Whether a border is drawn on the outer cells of `rect`.
    pub bordered: bool,
    pub tag: &'static str,
}

impl TraceEntry {
    /// Creates an entry with `wanted_height` matching `rect.height` and `hovered` false.
    pub const fn new(role: TraceRole, rect: Rect, wanted_width: u16, primary_focus: bool) -> Self {
        Self {
            role,
            rect,
            wanted_width,
            wanted_height: rect.height,
            primary_focus,
            hovered: false,
            bordered: false,
            tag: "",
        }
    }

    /// Sets the height the widget wanted to draw.
    pub const fn with_wanted_height(mut self, wanted_height: u16) -> Self {
        self.wanted_height = wanted_height;
        self
    }

    /// Marks whether this widget drew a mouse hover highlight.
    pub const fn with_hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    /// Marks a pane that draws a border on its outer cells.
    pub const fn with_border(mut self) -> Self {
        self.bordered = true;
        self
    }

    /// Attaches a short diagnostic tag identifying the draw site.
    pub const fn with_tag(mut self, tag: &'static str) -> Self {
        self.tag = tag;
        self
    }
}

/// A setting the frame uses a smaller step of than the player chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fallback {
    pub setting: &'static str,
    /// The text that tells the player about it.
    pub note: String,
    /// Where the screen shows that text.
    pub place: Rect,
}

/// All widget draw observations collected during a single frame.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutTrace {
    pub viewport: Rect,
    pub entries: Vec<TraceEntry>,
    pub fallbacks: Vec<Fallback>,
}

impl LayoutTrace {
    /// An empty trace for `viewport`.
    pub const fn new(viewport: Rect) -> Self {
        Self {
            viewport,
            entries: Vec::new(),
            fallbacks: Vec::new(),
        }
    }

    /// Appends one draw observation to the trace.
    pub fn push(&mut self, entry: TraceEntry) {
        self.entries.push(entry);
    }
}

thread_local! {
    static ACTIVE_TRACE: RefCell<Option<LayoutTrace>> = const { RefCell::new(None) };
}

struct TraceGuard {
    previous: Option<LayoutTrace>,
}

impl Drop for TraceGuard {
    fn drop(&mut self) {
        let previous = self.previous.take();
        ACTIVE_TRACE.with(|slot| {
            *slot.borrow_mut() = previous;
        });
    }
}

/// Runs `draw` while recording widget draw calls into a fresh [`LayoutTrace`] for `viewport`.
pub fn capture<R>(viewport: Rect, draw: impl FnOnce() -> R) -> (R, LayoutTrace) {
    let previous = ACTIVE_TRACE.with(|slot| slot.borrow_mut().replace(LayoutTrace::new(viewport)));
    let _guard = TraceGuard { previous };
    let result = draw();
    let trace = ACTIVE_TRACE
        .with(|slot| slot.borrow_mut().take())
        .unwrap_or_else(|| LayoutTrace::new(viewport));
    (result, trace)
}

fn with_active(change: impl FnOnce(&mut LayoutTrace)) {
    ACTIVE_TRACE.with(|slot| {
        if let Some(trace) = slot.borrow_mut().as_mut() {
            change(trace);
        }
    });
}

/// Records `entry` into the active [`LayoutTrace`], if a capture is running on this thread.
pub(crate) fn record(entry: TraceEntry) {
    with_active(|trace| trace.push(entry));
}

/// Records a line of text that wants `wanted_width` columns of the cells `row`.
pub(crate) fn record_text(tag: &'static str, row: Rect, wanted_width: u16) {
    record(TraceEntry::new(TraceRole::Text, row, wanted_width, false).with_tag(tag));
}

/// Records `lines` drawn from the top of `area`, one row each; blank lines and the lines below
/// `area` are left out.
pub(crate) fn record_lines(tag: &'static str, area: Rect, lines: &[Line<'_>]) {
    for (row, line) in area.rows().zip(lines) {
        let wanted = columns_of(line.to_string().trim_end());
        if wanted > 0 {
            record_text(tag, row, wanted);
        }
    }
}

/// Records that `setting` fell back, which `note` tells the player at `place`.
pub(crate) fn record_fallback(setting: &'static str, note: String, place: Rect) {
    with_active(|trace| {
        trace.fallbacks.push(Fallback {
            setting,
            note,
            place,
        });
    });
}
