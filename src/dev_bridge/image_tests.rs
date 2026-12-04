use oxysol_tui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use oxysol_tui::headless::svg::{CELL_HEIGHT, CELL_WIDTH};
use oxysol_tui::{Headless, HeadlessConfig, Input};
use resvg::tiny_skia::Pixmap;
use resvg::usvg;

use super::images::{self, ImageError};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const MIN_LETTER_PIXELS: usize = 10;

fn menu_frame() -> Headless {
    Headless::new(HeadlessConfig::default()).expect("headless session")
}

fn decode(png: &[u8]) -> Pixmap {
    match Pixmap::decode_png(png) {
        Ok(pixmap) => pixmap,
        Err(error) => panic!("decoded PNG: {error}"),
    }
}

fn pixel(pixmap: &Pixmap, x: u32, y: u32) -> [u8; 4] {
    let index = (y * pixmap.width() + x) as usize;
    let color = pixmap.pixels()[index];
    [color.red(), color.green(), color.blue(), color.alpha()]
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
    let svg = images::svg_of(&headless);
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
    let svg = images::svg_of(&headless);
    let expected = format!("viewBox=\"0 0 {} {}\"", 120 * CELL_WIDTH, 40 * CELL_HEIGHT);
    assert!(svg.contains(&expected), "missing {expected}");
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).expect("parsed SVG");
    assert_eq!(tree.size().width(), (120 * CELL_WIDTH) as f32);
    assert_eq!(tree.size().height(), (40 * CELL_HEIGHT) as f32);
    assert_eq!(
        images::svg_size(&headless),
        (120 * CELL_WIDTH, 40 * CELL_HEIGHT)
    );
}

#[test]
fn same_frame_gives_identical_svg_bytes_and_png_size() {
    let headless = menu_frame();
    let first = images::svg_of(&headless);
    let second = images::svg_of(&headless);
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
    let png = images::png_of(&images::svg_of(&headless), 1).expect("png");
    let pixmap = decode(&png.bytes);
    let left = column * CELL_WIDTH;
    let top = row * CELL_HEIGHT;
    let background = pixel(&pixmap, left, top);
    let mut differing = 0;
    for y in top..top + CELL_HEIGHT {
        for x in left..left + CELL_WIDTH {
            if pixel(&pixmap, x, y) != background {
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
    let before = images::svg_of(&headless);
    let key = KeyEvent::new(KeyCode::Down, KeyModifiers::NONE);
    headless.step(Input::Key(key)).expect("key step");
    assert_ne!(before, images::svg_of(&headless));
}

#[test]
fn bold_and_italic_text_is_drawn_with_the_regular_face() {
    let svg = concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 9 19\" width=\"9\" height=\"19\">",
        "<rect width=\"9\" height=\"19\" fill=\"#000000\"/>",
        "<text x=\"0\" y=\"14\" fill=\"#ffffff\" font-family=\"'oXySol Mono',monospace\"",
        " font-size=\"15\" font-weight=\"bold\" font-style=\"italic\">W</text></svg>"
    );
    let png = images::png_of(svg, 1).expect("png of bold italic text");
    let pixmap = decode(&png.bytes);
    let lit = (0..9)
        .flat_map(|x| (0..19).map(move |y| (x, y)))
        .filter(|&(x, y)| pixel(&pixmap, x, y)[0] > 0)
        .count();
    assert!(lit >= MIN_LETTER_PIXELS, "only {lit} lit pixels");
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
fn the_pixel_limit_is_checked_without_allocating() {
    assert!(images::check_canvas(10_000, 10_000).is_ok());
    assert!(images::check_canvas(10_001, 10_000).is_err());
    assert!(matches!(
        images::check_canvas(u32::MAX, u32::MAX),
        Err(ImageError::Canvas { .. })
    ));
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
        Err(ImageError::Canvas {
            width: 400_000,
            height: 400_000
        })
    ));
}

#[test]
fn a_failed_write_message_carries_the_cause_once() {
    let cause = std::io::Error::other("the system cannot find the path");
    let error = ImageError::Write {
        path: std::path::PathBuf::from("frame.svg"),
        source: cause,
    };
    assert_eq!(
        super::describe(&error),
        "cannot write `frame.svg`: the system cannot find the path"
    );
    let encode = ImageError::Encode(std::io::Error::other("cannot encode the PNG"));
    assert_eq!(super::describe(&encode), "cannot encode the PNG");
}
