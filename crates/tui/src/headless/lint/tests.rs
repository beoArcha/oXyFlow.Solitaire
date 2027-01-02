use oxysol_core::Variant;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Paragraph;
use ratatui::widgets::Widget;

use super::{LayoutWarning, LintCode, LintInput, Severity, check};
use crate::app::snapshot::{
    CellPos, DockSnapshot, GameStats, OverlayKind, RectSnapshot, ScreenKind, UiSnapshot,
};
use crate::settings::DockSide;
use crate::trace::{LayoutTrace, TraceEntry, TraceRole};

pub(super) fn base_snapshot() -> UiSnapshot {
    UiSnapshot {
        screen: ScreenKind::Board,
        mode: None,
        active_overlay: None,
        overlay_rect: None,
        dock_mode: None,
        focus: None,
        hover: None,
        tooltip_visible: false,
        status_line: None,
        last_error: None,
        game_stats: Some(GameStats {
            variant: Variant::Klondike(oxysol_core::DrawCount::One),
            seed: 1,
            moves: 0,
            elapsed_ms: 0,
            undo_allowed: true,
            restarts: 0,
            won: false,
        }),
        legal_actions: None,
        actions: None,
        win: None,
    }
}

pub(super) fn codes(warnings: &[LayoutWarning]) -> Vec<LintCode> {
    warnings.iter().map(|warning| warning.code).collect()
}

#[test]
fn overlay_tooltip_leak_is_detected_for_tooltip_and_background_hover() {
    let viewport = Rect::new(0, 0, 120, 40);
    let modal_rect = Rect::new(20, 6, 80, 24);
    let tooltip_rect = Rect::new(1, 3, 16, 3);
    let footer_rect = Rect::new(0, 39, 120, 1);

    let mut trace = LayoutTrace::new(viewport);
    trace.push(TraceEntry::new(TraceRole::Modal, modal_rect, 80, false));
    trace.push(
        TraceEntry::new(TraceRole::Tooltip, tooltip_rect, 16, false)
            .with_wanted_height(3)
            .with_tag("language_tooltip"),
    );

    let mut snapshot = base_snapshot();
    snapshot.screen = ScreenKind::MainMenu;
    snapshot.active_overlay = Some(OverlayKind::Help);
    snapshot.overlay_rect = Some(RectSnapshot::from(modal_rect));

    let buffer = Buffer::empty(viewport);
    let warnings = check(&LintInput {
        trace: &trace,
        snapshot: &snapshot,
        buffer: &buffer,
        prev_snapshot: None,
        frame_id: 3,
    });
    assert_eq!(codes(&warnings), [LintCode::OverlayTooltipLeak]);
    assert_eq!(warnings[0].severity, Severity::Error);
    assert_eq!(warnings[0].frame_id, 3);
    assert_eq!(warnings[0].rect, RectSnapshot::from(tooltip_rect));

    let mut hover_trace = LayoutTrace::new(viewport);
    hover_trace.push(TraceEntry::new(TraceRole::Modal, modal_rect, 80, false));
    hover_trace.push(
        TraceEntry::new(TraceRole::Footer, footer_rect, 40, false)
            .with_hovered(true)
            .with_tag("footer"),
    );
    snapshot.hover = Some(CellPos { x: 10, y: 39 });
    let hover_warnings = check(&LintInput {
        trace: &hover_trace,
        snapshot: &snapshot,
        buffer: &buffer,
        prev_snapshot: None,
        frame_id: 4,
    });
    assert_eq!(codes(&hover_warnings), [LintCode::OverlayTooltipLeak]);
    assert_eq!(hover_warnings[0].rect, RectSnapshot::from(footer_rect));

    snapshot.dock_mode = Some(DockSnapshot {
        side: DockSide::Right,
        docked: true,
        focused: false,
    });
    let docked_warnings = check(&LintInput {
        trace: &trace,
        snapshot: &snapshot,
        buffer: &buffer,
        prev_snapshot: None,
        frame_id: 5,
    });
    assert!(docked_warnings.is_empty());
}

#[test]
fn dual_active_focus_is_detected_when_two_panes_draw_primary_focus() {
    let viewport = Rect::new(0, 0, 160, 50);
    let menu_rect = Rect::new(0, 10, 110, 10);
    let dock_rect = Rect::new(110, 0, 50, 50);

    let mut trace = LayoutTrace::new(viewport);
    trace.push(TraceEntry::new(TraceRole::Pane, menu_rect, 30, true).with_tag("menu_list"));
    trace.push(TraceEntry::new(TraceRole::Pane, dock_rect, 50, true).with_tag("dock_help"));

    let mut snapshot = base_snapshot();
    snapshot.screen = ScreenKind::MainMenu;
    snapshot.active_overlay = Some(OverlayKind::Help);
    snapshot.dock_mode = Some(DockSnapshot {
        side: DockSide::Right,
        docked: true,
        focused: true,
    });
    let buffer = Buffer::empty(viewport);

    let warnings = check(&LintInput {
        trace: &trace,
        snapshot: &snapshot,
        buffer: &buffer,
        prev_snapshot: None,
        frame_id: 2,
    });
    assert_eq!(codes(&warnings), [LintCode::DualActiveFocus]);
    assert_eq!(warnings[0].severity, Severity::Warning);
    assert_eq!(warnings[0].rect, RectSnapshot::from(dock_rect));

    trace.entries[0].primary_focus = false;
    let clean = check(&LintInput {
        trace: &trace,
        snapshot: &snapshot,
        buffer: &buffer,
        prev_snapshot: None,
        frame_id: 3,
    });
    assert!(clean.is_empty());
}

#[test]
fn rect_clip_or_overflow_is_detected_across_offenders() {
    let viewport = Rect::new(0, 0, 100, 30);
    let snapshot = base_snapshot();
    let buffer = Buffer::empty(viewport);

    let cases = [
        (
            "footer",
            TraceEntry::new(TraceRole::Footer, Rect::new(0, 29, 70, 1), 82, false),
        ),
        (
            "now_row",
            TraceEntry::new(TraceRole::Status, Rect::new(0, 28, 70, 1), 76, false),
        ),
        (
            "column",
            TraceEntry::new(TraceRole::Column, Rect::new(10, 8, 9, 18), 9, false)
                .with_wanted_height(22),
        ),
        (
            "modal",
            TraceEntry::new(TraceRole::Modal, Rect::new(15, 2, 95, 26), 95, false),
        ),
    ];

    for (tag, entry) in cases {
        let mut trace = LayoutTrace::new(viewport);
        trace.push(entry.clone().with_tag(tag));
        let warnings = check(&LintInput {
            trace: &trace,
            snapshot: &snapshot,
            buffer: &buffer,
            prev_snapshot: None,
            frame_id: 7,
        });
        assert_eq!(codes(&warnings), [LintCode::RectClipOrOverflow], "{tag}");
        assert_eq!(warnings[0].severity, Severity::Error, "{tag}");
        assert_eq!(warnings[0].rect, RectSnapshot::from(entry.rect), "{tag}");
    }
}

#[test]
fn modal_geometry_jump_is_detected_when_switching_help_tabs() {
    let viewport = Rect::new(0, 0, 100, 30);
    let keys_rect = Rect::new(6, 1, 88, 28);
    let rules_rect = Rect::new(6, 2, 88, 26);

    let mut prev = base_snapshot();
    prev.screen = ScreenKind::MainMenu;
    prev.active_overlay = Some(OverlayKind::Help);
    prev.overlay_rect = Some(RectSnapshot::from(keys_rect));

    let mut curr = prev.clone();
    curr.active_overlay = Some(OverlayKind::HowToPlay);
    curr.overlay_rect = Some(RectSnapshot::from(rules_rect));

    let mut trace = LayoutTrace::new(viewport);
    trace.push(TraceEntry::new(TraceRole::Modal, rules_rect, 88, false));
    let buffer = Buffer::empty(viewport);

    let warnings = check(&LintInput {
        trace: &trace,
        snapshot: &curr,
        buffer: &buffer,
        prev_snapshot: Some(&prev),
        frame_id: 1,
    });
    assert_eq!(codes(&warnings), [LintCode::ModalGeometryJump]);
    assert_eq!(warnings[0].severity, Severity::Error);
    assert_eq!(warnings[0].rect, RectSnapshot::from(rules_rect));

    curr.overlay_rect = Some(RectSnapshot::from(keys_rect));
    trace.entries[0].rect = keys_rect;
    let clean = check(&LintInput {
        trace: &trace,
        snapshot: &curr,
        buffer: &buffer,
        prev_snapshot: Some(&prev),
        frame_id: 2,
    });
    assert!(clean.is_empty());
}

#[test]
fn sticky_hover_after_key_is_detected_when_hover_cleared_but_still_drawn() {
    let viewport = Rect::new(0, 0, 120, 40);
    let footer_rect = Rect::new(0, 39, 120, 1);

    let mut prev = base_snapshot();
    prev.hover = Some(CellPos { x: 18, y: 39 });

    let mut curr = base_snapshot();
    curr.hover = None;

    let mut trace = LayoutTrace::new(viewport);
    trace.push(
        TraceEntry::new(TraceRole::Footer, footer_rect, 50, false)
            .with_hovered(true)
            .with_tag("footer"),
    );
    let buffer = Buffer::empty(viewport);

    let warnings = check(&LintInput {
        trace: &trace,
        snapshot: &curr,
        buffer: &buffer,
        prev_snapshot: Some(&prev),
        frame_id: 9,
    });
    assert_eq!(codes(&warnings), [LintCode::StickyHoverAfterKey]);
    assert_eq!(warnings[0].severity, Severity::Warning);
    assert_eq!(warnings[0].rect, RectSnapshot::from(footer_rect));

    curr.hover = Some(CellPos { x: 18, y: 39 });
    let clean = check(&LintInput {
        trace: &trace,
        snapshot: &curr,
        buffer: &buffer,
        prev_snapshot: Some(&prev),
        frame_id: 10,
    });
    assert!(clean.is_empty());
}

#[test]
fn sticky_hover_is_reported_when_the_pointer_moved_away_from_the_hovered_widget() {
    let viewport = Rect::new(0, 0, 120, 40);
    let mut prev = base_snapshot();
    prev.hover = Some(CellPos { x: 18, y: 39 });
    let mut curr = base_snapshot();
    curr.hover = Some(CellPos { x: 60, y: 20 });
    let mut trace = LayoutTrace::new(viewport);
    trace.push(
        TraceEntry::new(TraceRole::Footer, Rect::new(0, 39, 40, 1), 40, false)
            .with_hovered(true)
            .with_tag("footer"),
    );
    let buffer = Buffer::empty(viewport);
    let warnings = check(&LintInput {
        trace: &trace,
        snapshot: &curr,
        buffer: &buffer,
        prev_snapshot: Some(&prev),
        frame_id: 11,
    });
    assert_eq!(codes(&warnings), [LintCode::StickyHoverAfterKey]);
    assert_eq!(
        warnings[0].message,
        "Footer `footer` still drawn hovered after pointer left"
    );
    assert_eq!(
        warnings[0].rect,
        RectSnapshot::from(Rect::new(0, 39, 40, 1))
    );
}

#[test]
fn a_tooltip_hover_the_snapshot_says_is_visible_is_not_sticky() {
    let viewport = Rect::new(0, 0, 120, 40);
    let tooltip_rect = Rect::new(1, 3, 16, 3);
    let mut prev = base_snapshot();
    prev.hover = Some(CellPos { x: 2, y: 1 });
    let mut curr = base_snapshot();
    curr.screen = ScreenKind::MainMenu;
    curr.tooltip_visible = true;
    let mut trace = LayoutTrace::new(viewport);
    trace.push(
        TraceEntry::new(TraceRole::Tooltip, tooltip_rect, 16, false)
            .with_wanted_height(3)
            .with_hovered(true)
            .with_tag("language_tooltip"),
    );
    let buffer = Buffer::empty(viewport);
    let clean = check(&LintInput {
        trace: &trace,
        snapshot: &curr,
        buffer: &buffer,
        prev_snapshot: Some(&prev),
        frame_id: 12,
    });
    assert!(clean.is_empty());

    curr.tooltip_visible = false;
    let warnings = check(&LintInput {
        trace: &trace,
        snapshot: &curr,
        buffer: &buffer,
        prev_snapshot: Some(&prev),
        frame_id: 13,
    });
    assert_eq!(codes(&warnings), [LintCode::StickyHoverAfterKey]);
}

#[test]
fn status_footer_collision_is_detected_on_overlap_and_row_bleed() {
    let viewport = Rect::new(0, 0, 100, 30);
    let status_rect = Rect::new(0, 28, 70, 1);
    let overlapping_footer = Rect::new(50, 28, 50, 1);

    let mut overlap_trace = LayoutTrace::new(viewport);
    overlap_trace.push(TraceEntry::new(TraceRole::Status, status_rect, 40, false).with_tag("now"));
    overlap_trace
        .push(TraceEntry::new(TraceRole::Footer, overlapping_footer, 40, false).with_tag("do"));

    let snapshot = base_snapshot();
    let buffer = Buffer::empty(viewport);

    let warnings = check(&LintInput {
        trace: &overlap_trace,
        snapshot: &snapshot,
        buffer: &buffer,
        prev_snapshot: None,
        frame_id: 6,
    });
    assert_eq!(codes(&warnings), [LintCode::StatusFooterCollision]);
    assert_eq!(warnings[0].severity, Severity::Error);
    assert_eq!(
        warnings[0].rect,
        RectSnapshot::from(Rect::new(50, 28, 20, 1))
    );

    let footer_rect = Rect::new(0, 29, 100, 1);
    let mut bleed_trace = LayoutTrace::new(viewport);
    bleed_trace.push(TraceEntry::new(TraceRole::Status, status_rect, 40, false));
    bleed_trace.push(TraceEntry::new(TraceRole::Footer, footer_rect, 50, false));

    let mut bleed_snapshot = base_snapshot();
    let error = "Illegal move: cards cannot go there";
    bleed_snapshot.last_error = Some(error.to_owned());
    let mut bleed_buffer = Buffer::empty(viewport);
    Paragraph::new(error).render(footer_rect, &mut bleed_buffer);

    let bleed_warnings = check(&LintInput {
        trace: &bleed_trace,
        snapshot: &bleed_snapshot,
        buffer: &bleed_buffer,
        prev_snapshot: None,
        frame_id: 7,
    });
    assert_eq!(codes(&bleed_warnings), [LintCode::StatusFooterCollision]);
    assert_eq!(bleed_warnings[0].rect, RectSnapshot::from(footer_rect));
}
