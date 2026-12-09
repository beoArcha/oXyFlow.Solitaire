//! Dev-only layout trace recorded during each draw pass (decision T-44).
//! Compiled out completely when the `dev` feature is disabled.

use std::cell::RefCell;

use ratatui::layout::Rect;
use serde::Serialize;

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

    /// Attaches a short diagnostic tag identifying the draw site.
    pub const fn with_tag(mut self, tag: &'static str) -> Self {
        self.tag = tag;
        self
    }
}

/// All widget draw observations collected during a single frame.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutTrace {
    pub viewport: Rect,
    pub entries: Vec<TraceEntry>,
}

impl LayoutTrace {
    /// An empty trace for `viewport`.
    pub const fn new(viewport: Rect) -> Self {
        Self {
            viewport,
            entries: Vec::new(),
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

/// Records `entry` into the active [`LayoutTrace`], if a capture is running on this thread.
pub(crate) fn record(entry: TraceEntry) {
    ACTIVE_TRACE.with(|slot| {
        if let Some(trace) = slot.borrow_mut().as_mut() {
            trace.push(entry);
        }
    });
}
