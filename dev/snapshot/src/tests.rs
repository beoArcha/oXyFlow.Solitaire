use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};

use super::{
    CELL_HEIGHT, CELL_WIDTH, Canvas, Options, Rgb, SnapshotError, SvgTree, check_canvas, is_drawn,
    png_of, render,
};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const MIN_LETTER_PIXELS: usize = 10;

fn opts(title: Option<&str>) -> Options {
    Options {
        title: title.map(str::to_owned),
        default_fg: Rgb(200, 200, 200),
        default_bg: Rgb(10, 20, 30),
        ..Options::default()
    }
}

fn buffer_of(rows: &[&str]) -> Buffer {
    let width = rows
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0);
    let mut buffer = Buffer::empty(Rect::new(0, 0, width as u16, rows.len() as u16));
    for (y, row) in rows.iter().enumerate() {
        buffer.set_string(0, y as u16, row, Style::new().fg(Color::Rgb(1, 2, 3)));
    }
    buffer
}

#[test]
fn svg_has_exact_cols_by_rows_geometry_and_cell_size() {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 3));
    buffer.set_string(4, 2, "Z", Style::new().fg(Color::Rgb(10, 20, 30)));
    let options = Options {
        cell_width: 11,
        cell_height: 21,
        ..opts(None)
    };
    let svg = render(&buffer, &options);
    assert!(svg.contains("viewBox=\"0 0 55 63\" width=\"55\" height=\"63\""));
    assert!(svg.contains("x=\"44\""));
    assert!(svg.contains(">Z</text>"));
}

#[test]
fn defaults_include_oxysol_mono_and_omit_title_when_none() {
    let svg = render(&buffer_of(&["A"]), &opts(None));
    assert!(svg.contains("font-family=\"&apos;oXySol Mono&apos;,"));
    assert!(!svg.contains("<title>"));
    assert!(!svg.contains("aria-label="));
}

#[test]
fn escapes_text_and_optional_title() {
    let svg = render(&buffer_of(&["a<b'\"&>"]), &opts(Some("T & <'\"1\">")));
    assert!(svg.contains(">a&lt;b&apos;&quot;&amp;&gt;</text>"));
    assert!(svg.contains("<title>T &amp; &lt;&apos;&quot;1&quot;&gt;</title>"));
    assert!(svg.contains("aria-label=\"T &amp; &lt;&apos;&quot;1&quot;&gt;\""));
}

#[test]
fn blanks_and_wide_character_cells_keep_geometry() {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 6, 1));
    buffer.set_string(0, 0, "a", Style::new().fg(Color::Rgb(1, 2, 3)));
    buffer.set_string(1, 0, "界", Style::new().fg(Color::Rgb(1, 2, 3)));
    buffer.set_string(4, 0, "b", Style::new().fg(Color::Rgb(1, 2, 3)));
    let svg = render(&buffer, &opts(None));
    assert!(svg.contains("x=\"0 9\""));
    assert!(svg.contains(">a界</text>"));
    assert!(svg.contains("x=\"36\""));
    assert!(svg.contains(">b</text>"));
}

#[test]
fn modifiers_emit_expected_attributes_and_reversed_swaps_colors() {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 1));
    buffer.set_string(
        0,
        0,
        "B",
        Style::new()
            .fg(Color::Rgb(1, 2, 3))
            .add_modifier(Modifier::BOLD),
    );
    buffer.set_string(
        1,
        0,
        "D",
        Style::new()
            .fg(Color::Rgb(1, 2, 3))
            .add_modifier(Modifier::DIM),
    );
    buffer.set_string(
        2,
        0,
        "U",
        Style::new()
            .fg(Color::Rgb(1, 2, 3))
            .add_modifier(Modifier::UNDERLINED),
    );
    buffer.set_string(
        3,
        0,
        "R",
        Style::new()
            .fg(Color::Rgb(11, 22, 33))
            .bg(Color::Rgb(240, 241, 242))
            .add_modifier(Modifier::REVERSED),
    );
    let svg = render(&buffer, &opts(None));
    assert!(svg.contains("font-weight=\"bold\">B</text>"));
    assert!(svg.contains("fill-opacity=\"0.6\">D</text>"));
    assert!(svg.contains("text-decoration=\"underline\">U</text>"));
    assert!(svg.contains("<rect x=\"27\" y=\"0\" width=\"9\" height=\"19\" fill=\"#0b1621\"/>"));
    assert!(svg.contains("<text x=\"27\" y=\"14\" fill=\"#f0f1f2\">R</text>"));
}

#[test]
fn indexed_and_sixteen_color_cells_resolve_to_expected_rgb() {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 1));
    buffer.set_string(0, 0, "A", Style::new().fg(Color::Red).bg(Color::LightBlue));
    buffer.set_string(
        1,
        0,
        "B",
        Style::new().fg(Color::Indexed(196)).bg(Color::Indexed(232)),
    );
    buffer.set_string(2, 0, "C", Style::new());
    let svg = render(&buffer, &opts(None));
    assert!(svg.contains("fill=\"#3b8eea\"/>"));
    assert!(svg.contains("fill=\"#cd3131\">A</text>"));
    assert!(svg.contains("fill=\"#080808\"/>"));
    assert!(svg.contains("fill=\"#ff0000\">B</text>"));
    assert!(svg.contains("fill=\"#c8c8c8\">C</text>"));
    assert!(svg.contains("<rect width=\"36\" height=\"19\" fill=\"#0a141e\"/>"));
}

#[test]
fn box_and_block_characters_become_paths_not_text() {
    assert!(is_drawn("█"));
    assert!(is_drawn("─"));
    assert!(is_drawn("╔"));
    assert!(!is_drawn("A"));
    assert!(!is_drawn("♠"));
    let svg = render(&buffer_of(&["┌─┐"]), &opts(None));
    assert!(svg.contains("<path fill=\"#010203\""));
    assert!(!svg.contains(">┌─┐<"));
}

#[test]
fn two_renders_of_same_buffer_are_byte_identical() {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 4));
    buffer.set_string(0, 0, "┌──────────┐", Style::new().fg(Color::Yellow));
    buffer.set_string(
        1,
        1,
        "♠ A ♥ K",
        Style::new()
            .fg(Color::Indexed(196))
            .bg(Color::Rgb(250, 250, 244))
            .add_modifier(Modifier::BOLD),
    );
    let options = opts(Some("Deterministic"));
    assert_eq!(render(&buffer, &options), render(&buffer, &options));
}

#[test]
fn png_of_buffer_has_signature_and_scaled_dimensions() {
    let svg = render(&buffer_of(&["A"]), &Options::default());
    let png = png_of(&svg, 1).expect("png at scale 1");
    assert_eq!(&png.bytes[..PNG_SIGNATURE.len()], &PNG_SIGNATURE);
    assert_eq!((png.width, png.height), (CELL_WIDTH, CELL_HEIGHT));
    let decoded = Canvas::decode_png(&png.bytes).expect("decoded png");
    assert_eq!((decoded.width(), decoded.height()), (png.width, png.height));

    let doubled = png_of(&svg, 2).expect("png at scale 2");
    assert_eq!(
        (doubled.width, doubled.height),
        (2 * CELL_WIDTH, 2 * CELL_HEIGHT)
    );
}

#[test]
fn bold_and_italic_text_is_drawn_with_the_regular_face() {
    let svg = concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 9 19\" width=\"9\" height=\"19\">",
        "<rect width=\"9\" height=\"19\" fill=\"#000000\"/>",
        "<text x=\"0\" y=\"14\" fill=\"#ffffff\" font-family=\"'oXySol Mono',monospace\"",
        " font-size=\"15\" font-weight=\"bold\" font-style=\"italic\">W</text></svg>"
    );
    let png = png_of(svg, 1).expect("png of bold italic text");
    let canvas = Canvas::decode_png(&png.bytes).expect("decoded png");
    let lit = (0..9)
        .flat_map(|x| (0..19).map(move |y| (x, y)))
        .filter(|&(x, y)| canvas.pixel(x, y)[0] > 0)
        .count();
    assert!(lit >= MIN_LETTER_PIXELS, "only {lit} lit pixels");
}

#[test]
fn render_size_scales_to_requested_dimensions() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><rect width="8" height="8" fill="#ff0000"/></svg>"##;
    let tree = SvgTree::from_bytes(svg.as_bytes()).expect("svg tree");
    assert_eq!(tree.size(), (8.0, 8.0));
    let canvas = tree.render_size(20, 20).expect("rendered canvas");
    assert_eq!((canvas.width(), canvas.height()), (20, 20));
    assert_eq!(&canvas.data()[..4], &[255, 0, 0, 255]);
}

#[test]
fn the_pixel_limit_is_checked_without_allocating() {
    assert!(check_canvas(10_000, 10_000).is_ok());
    assert!(check_canvas(10_001, 10_000).is_err());
    assert!(matches!(
        check_canvas(u32::MAX, u32::MAX),
        Err(SnapshotError::Canvas { .. })
    ));
}

#[test]
fn a_frame_above_the_pixel_limit_is_refused_before_rasterizing() {
    let svg = concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100000 100000\"",
        " width=\"100000\" height=\"100000\"><rect width=\"1\" height=\"1\"/></svg>"
    );
    let result = png_of(svg, 4);
    assert!(matches!(
        result,
        Err(SnapshotError::Canvas {
            width: 400_000,
            height: 400_000
        })
    ));
}
