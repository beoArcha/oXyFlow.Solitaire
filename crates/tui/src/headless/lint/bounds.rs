//! Geometry, clipping, modal-jump and status/footer collision rules for the layout linter.

use super::rules::{
    buffer_row_text, is_docked, overlay_rect, push_warning, rect_from_snapshot, rect_inside,
    rects_intersect,
};
use super::{LayoutWarning, LintCode, LintInput};
use crate::app::snapshot::OverlayKind;
use crate::headless::trace::{TraceEntry, TraceRole};

/// Shortest error message checked for bleed onto the footer, avoiding incidental short matches.
const MIN_ERROR_BLEED_LEN: usize = 4;

fn is_help_tab(overlay: OverlayKind) -> bool {
    matches!(
        overlay,
        OverlayKind::Help | OverlayKind::HowToPlay | OverlayKind::CommandLine
    )
}

pub(super) fn rect_clip_or_overflow(input: &LintInput<'_>, out: &mut Vec<LayoutWarning>) {
    let viewport = input.trace.viewport;
    let has_viewport = viewport.width > 0 && viewport.height > 0;
    for entry in &input.trace.entries {
        if has_viewport
            && entry.rect.width > 0
            && entry.rect.height > 0
            && !rect_inside(entry.rect, viewport)
        {
            push_warning(
                out,
                LintCode::RectClipOrOverflow,
                entry.rect,
                input.frame_id,
                format!(
                    "{:?} `{}` rect {:?} overflows viewport {:?}",
                    entry.role, entry.tag, entry.rect, viewport
                ),
            );
            continue;
        }
        if entry.wanted_width > entry.rect.width || entry.wanted_height > entry.rect.height {
            push_warning(
                out,
                LintCode::RectClipOrOverflow,
                entry.rect,
                input.frame_id,
                format!(
                    "{:?} `{}` content ({}x{}) clipped by rect ({}x{})",
                    entry.role,
                    entry.tag,
                    entry.wanted_width,
                    entry.wanted_height,
                    entry.rect.width,
                    entry.rect.height
                ),
            );
        }
    }
}

pub(super) fn modal_geometry_jump(input: &LintInput<'_>, out: &mut Vec<LayoutWarning>) {
    let Some(prev) = input.prev_snapshot else {
        return;
    };
    let (Some(prev_ov), Some(curr_ov)) = (prev.active_overlay, input.snapshot.active_overlay)
    else {
        return;
    };
    if prev_ov == curr_ov || !(is_help_tab(prev_ov) && is_help_tab(curr_ov)) {
        return;
    }
    if prev.dock_mode != input.snapshot.dock_mode || prev.screen != input.snapshot.screen {
        return;
    }
    let trace_modal = input
        .trace
        .entries
        .iter()
        .rev()
        .find(|entry| entry.role == TraceRole::Modal)
        .map(|entry| entry.rect);
    let curr_rect = trace_modal.or_else(|| overlay_rect(input));
    let Some(prev_rect) = prev.overlay_rect.map(rect_from_snapshot) else {
        return;
    };
    let Some(curr_rect) = curr_rect else {
        return;
    };
    if prev_rect != curr_rect {
        push_warning(
            out,
            LintCode::ModalGeometryJump,
            curr_rect,
            input.frame_id,
            format!(
                "modal geometry changed from {:?} to {:?} when switching tabs ({prev_ov:?} -> {curr_ov:?})",
                prev_rect, curr_rect
            ),
        );
    }
}

pub(super) fn status_footer_collision(input: &LintInput<'_>, out: &mut Vec<LayoutWarning>) {
    let modal = (!is_docked(input) && input.snapshot.active_overlay.is_some())
        .then(|| overlay_rect(input))
        .flatten();
    let statuses: Vec<&TraceEntry> = input
        .trace
        .entries
        .iter()
        .filter(|entry| entry.role == TraceRole::Status)
        .collect();
    let footers: Vec<&TraceEntry> = input
        .trace
        .entries
        .iter()
        .filter(|entry| entry.role == TraceRole::Footer)
        .collect();
    for status in &statuses {
        for footer in &footers {
            if modal.is_some_and(|ov| rect_inside(footer.rect, ov) && !rect_inside(status.rect, ov))
            {
                continue;
            }
            if rects_intersect(status.rect, footer.rect) {
                push_warning(
                    out,
                    LintCode::StatusFooterCollision,
                    status.rect.intersection(footer.rect),
                    input.frame_id,
                    format!(
                        "status `{}` ({:?}) overlaps footer `{}` ({:?})",
                        status.tag, status.rect, footer.tag, footer.rect
                    ),
                );
                continue;
            }
            if status.rect.y != footer.rect.y
                && let Some(err) = &input.snapshot.last_error
                && err.chars().count() >= MIN_ERROR_BLEED_LEN
                && buffer_row_text(input.buffer, footer.rect).contains(err.as_str())
            {
                push_warning(
                    out,
                    LintCode::StatusFooterCollision,
                    footer.rect,
                    input.frame_id,
                    format!("error text `{err}` bled onto footer row {:?}", footer.rect),
                );
            }
        }
    }
}
