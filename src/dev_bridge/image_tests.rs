use oxysol_snapshot::{ANSI16_PALETTE, CELL_HEIGHT, CELL_WIDTH, Canvas, SnapshotError, SvgTree};
use oxysol_tui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use oxysol_tui::theme::ansi::ANSI16_REFERENCE;
use oxysol_tui::{Headless, HeadlessConfig, Input};

use super::images::{self, ImageError};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const MIN_LETTER_PIXELS: usize = 10;

fn menu_frame() -> Headless {
    Headless::new(HeadlessConfig::default()).expect("headless session")
}

fn decode(png: &[u8]) -> Canvas {
    match Canvas::decode_png(png) {
        Ok(canvas) => canvas,
        Err(error) => panic!("decoded PNG: {error}"),
    }
}

fn letter_cell(headless: &Headless) -> Option<(u32, u32)> {
    let area = headless.buffer().area;
    (0..area.height).find_map(|y| {
        (0..area.width).find_map(|x| {
            let symbol = headless.buffer()[(x, y)].symbol();
            let is_letter = !symbol.is_empty() && symbol.chars().all(char::is_alphabetic);
            is_letter.then_some((u32::from(x), u32::from(y)))
        })
    })
}

#[test]
fn png_has_signature_and_the_grid_size_at_scale_one_and_two() {
    let headless = menu_frame();
    let svg = images::svg_of(&headless, None);
    let png = images::png_of(&svg, 1).expect("png at scale 1");
    assert_eq!(&png.bytes[..PNG_SIGNATURE.len()], &PNG_SIGNATURE);
    assert_eq!(png.width, 120 * CELL_WIDTH);
    assert_eq!(png.height, 40 * CELL_HEIGHT);
    let decoded = decode(&png.bytes);
    assert_eq!((decoded.width(), decoded.height()), (png.width, png.height));

    let doubled = images::png_of(&svg, 2).expect("png at scale 2");
    assert_eq!(doubled.width, 2 * png.width);
    assert_eq!(doubled.height, 2 * png.height);
    let decoded = decode(&doubled.bytes);
    assert_eq!(
        (decoded.width(), decoded.height()),
        (doubled.width, doubled.height)
    );
}

#[test]
fn svg_parses_and_has_the_grid_view_box() {
    let headless = menu_frame();
    let svg = images::svg_of(&headless, None);
    let expected = format!("viewBox=\"0 0 {} {}\"", 120 * CELL_WIDTH, 40 * CELL_HEIGHT);
    assert!(svg.contains(&expected), "missing {expected}");
    let tree = SvgTree::parse(&svg).expect("parsed SVG");
    assert_eq!(
        tree.size(),
        ((120 * CELL_WIDTH) as f32, (40 * CELL_HEIGHT) as f32)
    );
    assert_eq!(
        images::svg_size(&headless),
        (120 * CELL_WIDTH, 40 * CELL_HEIGHT)
    );
}

#[test]
fn same_frame_gives_identical_svg_bytes_and_png_size() {
    let headless = menu_frame();
    let first = images::svg_of(&headless, None);
    let second = images::svg_of(&headless, None);
    assert_eq!(first.as_bytes(), second.as_bytes());
    let first_png = images::png_of(&first, 1).expect("first png");
    let second_png = images::png_of(&second, 1).expect("second png");
    assert_eq!(
        (first_png.width, first_png.height),
        (second_png.width, second_png.height)
    );
}

#[test]
fn text_is_drawn_inside_a_cell_with_a_letter() {
    let headless = menu_frame();
    let (column, row) = letter_cell(&headless).expect("a cell with a letter on the menu");
    let png = images::png_of(&images::svg_of(&headless, None), 1).expect("png");
    let canvas = decode(&png.bytes);
    let left = column * CELL_WIDTH;
    let top = row * CELL_HEIGHT;
    let background = canvas.pixel(left, top);
    let mut differing = 0;
    for y in top..top + CELL_HEIGHT {
        for x in left..left + CELL_WIDTH {
            if canvas.pixel(x, y) != background {
                differing += 1;
            }
        }
    }
    assert!(
        differing >= MIN_LETTER_PIXELS,
        "only {differing} pixels differ in the letter cell at ({column}, {row})"
    );
}

#[test]
fn write_atomic_replaces_a_file_and_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let target = dir.path().join("frame.svg");
    images::write_atomic(&target, b"first").expect("first write");
    images::write_atomic(&target, b"second").expect("replacement");
    assert_eq!(std::fs::read(&target).expect("read back"), b"second");
    let names: Vec<_> = std::fs::read_dir(dir.path())
        .expect("list folder")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("frame.svg")]);
}

#[test]
fn write_atomic_into_a_missing_folder_is_an_error_and_creates_nothing() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let missing = dir.path().join("missing");
    let target = missing.join("frame.png");
    let result = images::write_atomic(&target, b"bytes");
    assert!(matches!(result, Err(ImageError::MissingFolder { .. })));
    assert!(!missing.exists());
    assert!(!dir.path().join(".frame.png").exists());
}

#[test]
fn a_key_step_changes_the_svg_of_the_frame() {
    let mut headless = menu_frame();
    let before = images::svg_of(&headless, None);
    let key = KeyEvent::new(KeyCode::Down, KeyModifiers::NONE);
    headless.step(Input::Key(key)).expect("key step");
    assert_ne!(before, images::svg_of(&headless, None));
}

#[test]
fn write_atomic_refuses_a_path_without_a_file_name() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let result = images::write_atomic(&dir.path().join(".."), b"bytes");
    assert!(matches!(result, Err(ImageError::NoFileName { .. })));
    let names: Vec<_> = std::fs::read_dir(dir.path())
        .expect("list folder")
        .collect();
    assert!(names.is_empty());
}

#[test]
fn a_frame_above_the_pixel_limit_is_refused_before_rasterizing() {
    let svg = concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100000 100000\"",
        " width=\"100000\" height=\"100000\"><rect width=\"1\" height=\"1\"/></svg>"
    );
    let result = images::png_of(svg, 4);
    assert!(matches!(
        result,
        Err(ImageError::Snapshot(SnapshotError::Canvas {
            width: 400_000,
            height: 400_000
        }))
    ));
}

#[test]
fn ansi16_reference_matches_svg_exporter_system_palette() {
    assert_eq!(ANSI16_REFERENCE, ANSI16_PALETTE);
}

fn run_bridge_json(
    session: &mut super::BridgeSession,
    command: serde_json::Value,
) -> serde_json::Value {
    let response = session.process_line(&command.to_string()).response;
    assert!(response.ok, "{response:?}");
    serde_json::to_value(response).expect("json response")
}

#[test]
fn capture_pointer_marks_last_mouse_cell_without_changing_buffer_or_state() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let plain_svg = dir.path().join("plain.svg");
    let plain_png = dir.path().join("plain.png");
    let marked_svg = dir.path().join("marked.svg");
    let marked_png = dir.path().join("marked.png");
    let drag_svg = dir.path().join("drag.svg");
    let mut session = super::BridgeSession::new(None);
    run_bridge_json(
        &mut session,
        serde_json::json!({ "cmd": "start", "game": "klondike", "seed": 12345 }),
    );

    let click_response = run_bridge_json(
        &mut session,
        serde_json::json!({
            "cmd": "mouse",
            "action": "click",
            "x": 10,
            "y": 8,
            "include_text": true,
            "capture": {
                "svg_path": plain_svg,
                "png_path": plain_png,
            }
        }),
    );
    let expected_after_click = images::svg_of(session.headless.as_ref().expect("headless"), None);
    let expected_after_click_png = images::png_of(&expected_after_click, 1).expect("expected png");
    let before_buffer = session
        .headless
        .as_ref()
        .expect("headless")
        .buffer()
        .clone();

    let marked_response = run_bridge_json(
        &mut session,
        serde_json::json!({
            "cmd": "snapshot",
            "include_text": true,
            "svg_path": marked_svg,
            "png_path": marked_png,
            "pointer": true,
        }),
    );
    let after_buffer = session
        .headless
        .as_ref()
        .expect("headless")
        .buffer()
        .clone();
    let drag_response = run_bridge_json(
        &mut session,
        serde_json::json!({
            "cmd": "mouse",
            "action": "drag",
            "x": 10,
            "y": 8,
            "to_x": 14,
            "to_y": 11,
            "capture": {
                "svg_path": drag_svg,
                "pointer": true,
            }
        }),
    );

    assert_eq!(
        std::fs::read_to_string(&plain_svg).expect("plain svg"),
        expected_after_click
    );
    assert_eq!(
        std::fs::read(&plain_png).expect("plain png"),
        expected_after_click_png.bytes
    );
    let marked_svg_text = std::fs::read_to_string(&marked_svg).expect("marked svg");
    assert!(marked_svg_text.contains("data-pointer=\"10,8\""));
    assert_ne!(
        std::fs::read(&marked_png).expect("marked png"),
        expected_after_click_png.bytes
    );
    assert_eq!(marked_response["text_frame"], click_response["text_frame"]);
    assert_eq!(marked_response["state"], click_response["state"]);
    assert_eq!(after_buffer, before_buffer);
    let drag_svg_text = std::fs::read_to_string(&drag_svg).expect("drag svg");
    assert!(drag_svg_text.contains("data-pointer=\"14,11\""));
    assert_eq!(drag_response["ok"], true);
}

#[test]
fn capture_pointer_omits_mark_before_mouse_after_shrinking_resize_and_after_restart() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let before_mouse_svg = dir.path().join("before.svg");
    let resized_plain_svg = dir.path().join("resized-plain.svg");
    let resized_mark_svg = dir.path().join("resized-mark.svg");
    let restarted_svg = dir.path().join("restarted.svg");
    let mut session = super::BridgeSession::new(None);
    run_bridge_json(
        &mut session,
        serde_json::json!({ "cmd": "start", "game": "klondike", "seed": 12345, "cols": 120, "rows": 40 }),
    );
    let start_svg = images::svg_of(session.headless.as_ref().expect("headless"), None);

    run_bridge_json(
        &mut session,
        serde_json::json!({
            "cmd": "snapshot",
            "svg_path": before_mouse_svg,
            "pointer": true,
        }),
    );
    run_bridge_json(
        &mut session,
        serde_json::json!({ "cmd": "mouse", "action": "click", "x": 115, "y": 35 }),
    );
    run_bridge_json(
        &mut session,
        serde_json::json!({ "cmd": "resize", "cols": 100, "rows": 30 }),
    );
    run_bridge_json(
        &mut session,
        serde_json::json!({ "cmd": "snapshot", "svg_path": resized_plain_svg }),
    );
    run_bridge_json(
        &mut session,
        serde_json::json!({ "cmd": "snapshot", "svg_path": resized_mark_svg, "pointer": true }),
    );
    run_bridge_json(
        &mut session,
        serde_json::json!({
            "cmd": "start",
            "game": "klondike",
            "seed": 12345,
            "cols": 120,
            "rows": 40,
            "capture": { "svg_path": restarted_svg, "pointer": true },
        }),
    );

    assert_eq!(
        std::fs::read_to_string(&before_mouse_svg).expect("before"),
        start_svg
    );
    assert_eq!(
        std::fs::read_to_string(&resized_mark_svg).expect("resized mark"),
        std::fs::read_to_string(&resized_plain_svg).expect("resized plain")
    );
    assert_eq!(
        std::fs::read_to_string(&restarted_svg).expect("restarted"),
        start_svg
    );
}
