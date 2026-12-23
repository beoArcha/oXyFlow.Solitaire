//! Shared geometry helpers and overlay, focus and hover rules for the layout linter.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::{LayoutWarning, LintCode, LintInput};
use crate::app::snapshot::{OverlayKind, RectSnapshot};
use crate::headless::trace::{TraceEntry, TraceRole};
use crate::mouse::contains;

pub(super) fn push_warning(
    out: &mut Vec<LayoutWarning>,
    code: LintCode,
    rect: Rect,
    frame_id: u64,
    message: String,
) {
    out.push(LayoutWarning {
        code,
        severity: code.severity(),
        message,
        rect: RectSnapshot::from(rect),
        frame_id,
    });
}

pub(super) const fn is_help_tab(overlay: OverlayKind) -> bool {
    matches!(
        overlay,
        OverlayKind::Help | OverlayKind::HowToPlay | OverlayKind::CommandLine
    )
}

/// Whether a window lies over the screen, so what is under it is hidden on purpose. Docked help
/// stands beside the screen, but another window can lie over both.
pub(super) fn is_covered(input: &LintInput<'_>) -> bool {
    let docked = input.snapshot.dock_mode.is_some_and(|dock| dock.docked);
    input
        .snapshot
        .active_overlay
        .is_some_and(|overlay| !(docked && is_help_tab(overlay)))
}

pub(super) fn rect_from_snapshot(rect: RectSnapshot) -> Rect {
    Rect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    }
}

pub(super) fn overlay_rect(input: &LintInput<'_>) -> Option<Rect> {
    input.snapshot.overlay_rect.map(rect_from_snapshot)
}

pub(super) fn rect_inside(inner: Rect, outer: Rect) -> bool {
    inner.width > 0
        && inner.height > 0
        && inner.x >= outer.x
        && inner.y >= outer.y
        && inner.right() <= outer.right()
        && inner.bottom() <= outer.bottom()
}

pub(super) fn rects_intersect(a: Rect, b: Rect) -> bool {
    a.width > 0
        && a.height > 0
        && b.width > 0
        && b.height > 0
        && a.x < b.right()
        && b.x < a.right()
        && a.y < b.bottom()
        && b.y < a.bottom()
}

pub(super) fn buffer_row_text(buffer: &Buffer, rect: Rect) -> String {
    let mut text = String::new();
    let max_x = rect.right().min(buffer.area.right());
    let max_y = rect.bottom().min(buffer.area.bottom());
    for y in rect.y.max(buffer.area.y)..max_y {
        for x in rect.x.max(buffer.area.x)..max_x {
            text.push_str(buffer[(x, y)].symbol());
        }
    }
    text
}

fn entry_in_modal(entry: &TraceEntry, modal: Option<Rect>) -> bool {
    entry.role == TraceRole::Modal || modal.is_some_and(|ov| rect_inside(entry.rect, ov))
}

pub(super) fn overlay_tooltip_leak(input: &LintInput<'_>, out: &mut Vec<LayoutWarning>) {
    if !is_covered(input) {
        return;
    }
    let modal = overlay_rect(input);
    let mut reported_tooltip = false;
    for entry in &input.trace.entries {
        if entry.role == TraceRole::Tooltip {
            reported_tooltip = true;
            push_warning(
                out,
                LintCode::OverlayTooltipLeak,
                entry.rect,
                input.frame_id,
                format!("tooltip `{}` drawn while overlay is active", entry.tag),
            );
        } else if entry.hovered && !entry_in_modal(entry, modal) {
            push_warning(
                out,
                LintCode::OverlayTooltipLeak,
                entry.rect,
                input.frame_id,
                format!(
                    "background element `{}` drawn hovered while overlay is active",
                    entry.tag
                ),
            );
        }
    }
    if !reported_tooltip && input.snapshot.tooltip_visible {
        push_warning(
            out,
            LintCode::OverlayTooltipLeak,
            input.trace.viewport,
            input.frame_id,
            "tooltip visible in snapshot while overlay is active".to_owned(),
        );
    }
}

pub(super) fn dual_active_focus(input: &LintInput<'_>, out: &mut Vec<LayoutWarning>) {
    let active_panes: Vec<&TraceEntry> = input
        .trace
        .entries
        .iter()
        .filter(|entry| entry.role == TraceRole::Pane && entry.primary_focus)
        .collect();
    if active_panes.len() < 2 {
        return;
    }
    let names: Vec<&str> = active_panes
        .iter()
        .map(|entry| {
            if entry.tag.is_empty() {
                "pane"
            } else {
                entry.tag
            }
        })
        .collect();
    let second = active_panes[1];
    push_warning(
        out,
        LintCode::DualActiveFocus,
        second.rect,
        input.frame_id,
        format!(
            "multiple panes show primary focus highlight: {}",
            names.join(", ")
        ),
    );
}

fn hover_is_current(entry: &TraceEntry, input: &LintInput<'_>) -> bool {
    if entry.role == TraceRole::Tooltip && input.snapshot.tooltip_visible {
        return true;
    }
    input
        .snapshot
        .hover
        .is_some_and(|cell| contains(entry.rect, (cell.x, cell.y)))
}

pub(super) fn sticky_hover_after_key(input: &LintInput<'_>, out: &mut Vec<LayoutWarning>) {
    let after_hover = input.prev_snapshot.is_some_and(|prev| prev.hover.is_some());
    for entry in &input.trace.entries {
        if !entry.hovered || hover_is_current(entry, input) {
            continue;
        }
        let context = match (input.snapshot.hover, after_hover) {
            (None, true) => "after pointer cleared",
            (None, false) => "without active pointer hover",
            (Some(_), _) => "after pointer left",
        };
        push_warning(
            out,
            LintCode::StickyHoverAfterKey,
            entry.rect,
            input.frame_id,
            format!(
                "{:?} `{}` still drawn hovered {context}",
                entry.role, entry.tag
            ),
        );
    }
}
