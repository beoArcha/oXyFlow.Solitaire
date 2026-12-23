use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use super::tests::{base_snapshot, codes};
use super::{LayoutWarning, LintCode, LintInput, Severity, check};
use crate::app::snapshot::{DockSnapshot, OverlayKind, RectSnapshot, UiSnapshot};
use crate::headless::trace::{LayoutTrace, TraceEntry, TraceRole};
use crate::settings::DockSide;

const VIEWPORT: Rect = Rect::new(0, 0, 160, 50);
/// Help docked at the right side of the screen.
const DOCK: Rect = Rect::new(100, 0, 60, 50);
/// The key line of the docked window, inside its border.
const DOCK_FOOTER: Rect = Rect::new(101, 48, 58, 1);
/// The `Now:` row of the board, which ends at the docked window.
const NOW_ROW: Rect = Rect::new(0, 48, 100, 1);
/// The title row of the docked window: its top border.
const DOCK_TITLE: Rect = Rect::new(101, 0, 58, 1);

fn lint_beside(
    pane: Rect,
    role: TraceRole,
    row: Rect,
    (x, text): (u16, &str),
    ui: &UiSnapshot,
) -> Vec<LayoutWarning> {
    let mut trace = LayoutTrace::new(VIEWPORT);
    trace.push(TraceEntry::new(TraceRole::Pane, pane, pane.width, false).with_border());
    trace.push(TraceEntry::new(role, row, 0, false));
    let mut buffer = Buffer::empty(VIEWPORT);
    buffer.set_string(x, row.y, text, Style::new());
    check(&LintInput {
        trace: &trace,
        snapshot: ui,
        buffer: &buffer,
        prev_snapshot: None,
        frame_id: 1,
    })
}

fn lint(role: TraceRole, row: Rect, text: (u16, &str), ui: &UiSnapshot) -> Vec<LayoutWarning> {
    lint_beside(DOCK, role, row, text, ui)
}

#[test]
fn text_against_a_pane_border_is_a_warning_with_the_place_of_the_text() {
    let cases = [
        (
            "footer hints",
            TraceRole::Text,
            DOCK_FOOTER,
            (101, "d Dock"),
            6,
        ),
        (
            "close button",
            TraceRole::Text,
            DOCK_FOOTER,
            (148, "Close [Esc]"),
            11,
        ),
        (
            "dock button",
            TraceRole::Text,
            DOCK_TITLE,
            (141, "Dock: right [d]..."),
            18,
        ),
        ("notice", TraceRole::Status, NOW_ROW, (90, "First game"), 10),
        ("wide symbol", TraceRole::Status, NOW_ROW, (96, "中文"), 4),
    ];
    for (what, role, row, (x, text), width) in cases {
        let warnings = lint(role, row, (x, text), &base_snapshot());

        assert_eq!(codes(&warnings), [LintCode::TextTouchesBorder], "{what}");
        assert_eq!(warnings[0].severity, Severity::Warning, "{what}");
        let place = Rect::new(x, row.y, width, 1);
        assert_eq!(warnings[0].rect, RectSnapshot::from(place), "{what}");
    }
}

#[test]
fn text_with_a_free_cell_at_the_border_is_clean() {
    let cases = [
        (
            "footer hints",
            TraceRole::Text,
            DOCK_FOOTER,
            (102, "d Dock"),
        ),
        (
            "close button",
            TraceRole::Text,
            DOCK_FOOTER,
            (147, "Close [Esc]"),
        ),
        ("notice", TraceRole::Status, NOW_ROW, (89, "First game")),
        ("wide symbol", TraceRole::Status, NOW_ROW, (95, "中文")),
        ("blank row", TraceRole::Status, NOW_ROW, (90, "          ")),
    ];
    for (what, role, row, text) in cases {
        let warnings = lint(role, row, text, &base_snapshot());

        assert_eq!(codes(&warnings), [], "{what}");
    }
}

#[test]
fn text_under_an_open_window_is_not_checked() {
    let mut covered = base_snapshot();
    covered.active_overlay = Some(OverlayKind::Pause);

    let warnings = lint(TraceRole::Status, NOW_ROW, (90, "First game"), &covered);

    assert_eq!(codes(&warnings), []);
}

#[test]
fn a_row_at_the_right_of_a_docked_window_needs_a_free_cell_too() {
    let docked_left = Rect::new(0, 0, 60, 50);
    let row = Rect::new(60, 49, 100, 1);
    let ui = base_snapshot();

    let touching = lint_beside(docked_left, TraceRole::Footer, row, (60, "Do: s"), &ui);
    let free = lint_beside(docked_left, TraceRole::Footer, row, (61, "Do: s"), &ui);

    assert_eq!(codes(&touching), [LintCode::TextTouchesBorder]);
    assert_eq!(codes(&free), []);
}

#[test]
fn text_over_the_border_itself_is_found() {
    let row = Rect::new(90, 48, 20, 1);

    for (x, what) in [(95, "across the border"), (100, "from the border on")] {
        let warnings = lint(TraceRole::Text, row, (x, "First game"), &base_snapshot());

        assert_eq!(codes(&warnings), [LintCode::TextTouchesBorder], "{what}");
    }
}

fn with_docked_help(top: OverlayKind) -> UiSnapshot {
    let mut ui = base_snapshot();
    ui.active_overlay = Some(top);
    ui.dock_mode = Some(DockSnapshot {
        side: DockSide::Right,
        docked: true,
        focused: false,
    });
    ui
}

#[test]
fn docked_help_covers_nothing_but_a_question_over_it_covers_the_screen() {
    let text = (90, "First game");

    let beside_help = with_docked_help(OverlayKind::Help);
    let under_a_question = with_docked_help(OverlayKind::Confirm);

    let found = lint(TraceRole::Status, NOW_ROW, text, &beside_help);
    let hidden = lint(TraceRole::Status, NOW_ROW, text, &under_a_question);
    assert_eq!(codes(&found), [LintCode::TextTouchesBorder]);
    assert_eq!(codes(&hidden), []);
}
