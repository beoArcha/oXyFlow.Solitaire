use oxysol_snapshot::{Grid, Rgb};
use oxysol_tui::i18n::Locale;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};

use super::Body;
use super::stills;
use super::svg::{self, Frame};

const FG: Rgb = Rgb(200, 200, 200);
const BG: Rgb = Rgb(10, 20, 30);

fn grid_of(rows: &[&str]) -> Grid {
    let width = rows
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0);
    let mut buffer = Buffer::empty(Rect::new(0, 0, width as u16, rows.len() as u16));
    for (y, row) in rows.iter().enumerate() {
        buffer.set_string(0, y as u16, row, Style::new().fg(Color::Rgb(1, 2, 3)));
    }
    Grid::from_buffer(&buffer, FG, BG)
}

#[test]
fn an_animation_draws_only_what_changed_and_loops() {
    let frames = vec![
        Frame {
            grid: grid_of(&["abc", "def"]),
            millis: 100,
        },
        Frame {
            grid: grid_of(&["abc", "dXf"]),
            millis: 300,
        },
    ];
    let svg = svg::animation(&frames, "x").expect("two differing frames render an animation");
    assert!(svg.contains("@keyframes k1"));
    assert!(svg.contains("animation-duration:400ms"));
    assert_eq!(svg.matches("class=\"d\"").count(), 1);
    assert!(svg.contains(">X</text>"));
    assert!(svg.contains("prefers-reduced-motion"));
}

#[test]
fn identical_frames_add_no_group_and_no_frames_give_nothing() {
    let frame = || Frame {
        grid: grid_of(&["abc"]),
        millis: 100,
    };
    let svg =
        svg::animation(&[frame(), frame()], "x").expect("identical frames render an animation");
    assert_eq!(svg.matches("class=\"d\"").count(), 0);
    assert!(svg::animation(&[], "x").is_none());
}

fn buffer_text(buffer: &Buffer) -> String {
    let area = buffer.area;
    (0..area.height)
        .map(|y| {
            (0..area.width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn stills_pick_the_named_games() {
    let images = stills::all(Locale::EnUs).expect("stills render");
    let expected = [
        ("klondike", "Klondike, Draw 1"),
        ("spider", "Spider, 2 suits"),
        ("freecell", "FreeCell"),
        ("pyramid", "Pyramid, Relaxed"),
        ("yukon", "Yukon"),
        ("scorpion", "Scorpion"),
        ("wasp", "Wasp"),
        ("three-blind-mice", "Three Blind Mice"),
        ("golf", "Golf"),
        ("tripeaks", "TriPeaks"),
        ("achievements", "Achievements"),
        ("settings", "Settings"),
    ];
    for (name, title) in expected {
        let image = images
            .iter()
            .find(|img| img.name == name)
            .unwrap_or_else(|| panic!("missing still `{name}`"));
        let Body::Still { buffer, .. } = &image.body else {
            panic!("`{name}` should be a still");
        };
        let text = buffer_text(buffer);
        assert!(
            text.contains(title),
            "still `{name}` does not show `{title}`:\n{text}"
        );
    }
}
