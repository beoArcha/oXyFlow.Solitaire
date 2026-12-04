use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};

use super::{DEFAULT_FONT_FAMILY, Options, Rgb, is_drawn, render};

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
    assert!(svg.contains(DEFAULT_FONT_FAMILY));
    assert!(svg.contains("'oXySol Mono'"));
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
