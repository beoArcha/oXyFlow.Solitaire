//! Layout linter: evaluates a rendered frame's trace, UI snapshot, buffer and previous snapshot
//! against eight layout and focus rules.

#[cfg(test)]
mod border_tests;
mod borders;
mod bounds;
#[cfg(test)]
mod bridge_tests;
mod fallback;
#[cfg(test)]
mod fallback_tests;
#[cfg(test)]
mod pane_tests;
mod rules;
#[cfg(test)]
mod tests;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use serde::Serialize;

use super::Headless;
use super::trace::{LayoutTrace, TraceEntry, TraceRole};
use crate::app::snapshot::{RectSnapshot, UiSnapshot};

/// Fixed severity of a layout linter rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

/// The eight layout linter rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LintCode {
    OverlayTooltipLeak,
    DualActiveFocus,
    RectClipOrOverflow,
    ModalGeometryJump,
    StickyHoverAfterKey,
    StatusFooterCollision,
    TextTouchesBorder,
    HiddenFallback,
}

impl LintCode {
    /// Fixed severity assigned to this rule.
    pub const fn severity(self) -> Severity {
        match self {
            Self::OverlayTooltipLeak
            | Self::RectClipOrOverflow
            | Self::ModalGeometryJump
            | Self::StatusFooterCollision => Severity::Error,
            Self::DualActiveFocus
            | Self::StickyHoverAfterKey
            | Self::TextTouchesBorder
            | Self::HiddenFallback => Severity::Warning,
        }
    }

    /// Stable wire name of this rule.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OverlayTooltipLeak => "OVERLAY_TOOLTIP_LEAK",
            Self::DualActiveFocus => "DUAL_ACTIVE_FOCUS",
            Self::RectClipOrOverflow => "RECT_CLIP_OR_OVERFLOW",
            Self::ModalGeometryJump => "MODAL_GEOMETRY_JUMP",
            Self::StickyHoverAfterKey => "STICKY_HOVER_AFTER_KEY",
            Self::StatusFooterCollision => "STATUS_FOOTER_COLLISION",
            Self::TextTouchesBorder => "TEXT_TOUCHES_BORDER",
            Self::HiddenFallback => "HIDDEN_FALLBACK",
        }
    }
}

/// One diagnostic produced by the layout linter for a rendered frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayoutWarning {
    pub code: LintCode,
    pub severity: Severity,
    pub message: String,
    pub rect: RectSnapshot,
    pub frame_id: u64,
}

/// The four inputs evaluated by the layout linter after a rendered step, plus its `frame_id`.
pub struct LintInput<'a> {
    pub trace: &'a LayoutTrace,
    pub snapshot: &'a UiSnapshot,
    pub buffer: &'a Buffer,
    pub prev_snapshot: Option<&'a UiSnapshot>,
    pub frame_id: u64,
}

/// Runs all eight layout lint rules against `input` and returns every warning found.
pub fn check(input: &LintInput<'_>) -> Vec<LayoutWarning> {
    let mut warnings = Vec::new();
    rules::overlay_tooltip_leak(input, &mut warnings);
    rules::dual_active_focus(input, &mut warnings);
    bounds::rect_clip_or_overflow(input, &mut warnings);
    bounds::modal_geometry_jump(input, &mut warnings);
    rules::sticky_hover_after_key(input, &mut warnings);
    bounds::status_footer_collision(input, &mut warnings);
    borders::text_touches_border(input, &mut warnings);
    fallback::hidden_fallback(input, &mut warnings);
    warnings
}

impl Headless {
    /// Records `frames` (at least one) synthetic frames whose footer is drawn hovered with no
    /// active pointer, for the warning-plumbing tests of the dev bridge. Even frames share one tag
    /// and odd frames another, so a multi-frame command has both a repeated and a distinct finding.
    pub fn record_synthetic_hover_frames(&mut self, frames: u16) -> Vec<LayoutWarning> {
        let mut warnings = Vec::new();
        for index in 0..frames.max(1) {
            let prev = self.snapshot();
            let viewport = self.last_trace.viewport;
            let footer = Rect::new(
                viewport.x,
                viewport.bottom().saturating_sub(1),
                viewport.width,
                1,
            );
            let tag = if index % 2 == 0 {
                "synthetic_footer"
            } else {
                "synthetic_footer_alt"
            };
            let entry = TraceEntry::new(TraceRole::Footer, footer, footer.width, false)
                .with_hovered(true)
                .with_tag(tag);
            let mut trace = LayoutTrace::new(viewport);
            trace.push(entry);
            self.record_frame(prev, Some(trace));
            super::collect_warnings(&mut warnings, &self.warnings);
        }
        warnings
    }
}
