//! Reading the tables of the statistics and the achievements, and a history written for them.

use std::ops::Range;

use oxysol::storage::SqliteStorage;
use oxysol_core::{GameOptions, Variant};
use oxysol_tui::caps::ColorDepth;
use oxysol_tui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};
use oxysol_tui::theme::{Theme, ThemeId, Token};
use oxysol_tui::{AssistCounters, Outcome, Storage};
use ratatui::style::Color;
use rusqlite::{Connection, params};

use super::harness::Harness;
use super::menu::focused;

/// 2023-11-14 22:13 UTC, when the first game of a written history starts.
const FIRST_START_MS: i64 = 1_700_000_000_000;

/// The time from the start of one game of a written history to the next.
const HOUR_MS: i64 = 3_600_000;

const BAR: [&str; 2] = ["█", "░"];

/// A game of a written history.
#[derive(Clone, Copy)]
pub(crate) struct Played {
    pub(crate) variant: Variant,
    pub(crate) seed: u64,
    pub(crate) options: GameOptions,
    pub(crate) undo_allowed: bool,
    /// The outcome, the seconds of play and the moves; `None` for a game in progress.
    pub(crate) end: Option<(Outcome, u64, u32)>,
    pub(crate) restarts: u32,
    pub(crate) assist: AssistCounters,
}

impl Played {
    /// A game won in 100 seconds and 50 moves, with undo allowed.
    pub(crate) fn won(variant: Variant, seed: u64) -> Self {
        Self {
            variant,
            seed,
            options: GameOptions::DEFAULT,
            undo_allowed: true,
            end: Some((Outcome::Won, 100, 50)),
            restarts: 0,
            assist: AssistCounters::default(),
        }
    }
}

/// Adds `games`, the oldest first, to the history of `h`; each starts an hour after the one before.
pub(crate) fn write_history(h: &Harness, games: &[Played]) {
    let mut storage = SqliteStorage::open_file(h.db_file()).expect("the database opens again");
    let clock = Connection::open(h.db_file()).expect("the database opens a third time");
    let mut start = FIRST_START_MS;
    for game in games {
        let id = storage
            .start_game(game.variant, game.seed, game.options, game.undo_allowed)
            .expect("the game enters the history");
        for _ in 0..game.restarts {
            storage.record_restart(id).expect("the restart is counted");
        }
        storage
            .record_assist(id, game.assist)
            .expect("the moves are counted");
        if let Some((outcome, seconds, moves)) = game.end {
            storage
                .finish_game(id, outcome, seconds * 1000, moves)
                .expect("the end is written");
        }
        clock
            .execute(
                "UPDATE games SET started_at = ?1 WHERE id = ?2",
                params![start, id.0],
            )
            .expect("the start is moved");
        start += HOUR_MS;
    }
}

/// Takes `table` out of the database, so that reading it fails.
pub(crate) fn drop_table(h: &Harness, table: &str) {
    Connection::open(h.db_file())
        .expect("the database opens a second time")
        .execute(&format!("DROP TABLE {table}"), [])
        .expect("the table is taken away");
}

/// Opens `item` of the main menu with the keys.
pub(crate) fn open_by_keys(h: &mut Harness, item: &str) {
    h.press_until(KeyCode::Down, |h| focused(h).as_deref() == Some(item));
    h.press(KeyCode::Enter);
}

/// The rows below the line with `header` up to an empty line or the legend of the signs, without
/// the scroll bar and with one space between their words.
pub(crate) fn rows(h: &mut Harness, header: &str) -> Vec<String> {
    let lines = h.lines();
    let below = lines.iter().skip_while(|line| !line.contains(header));
    below
        .skip(1)
        .map(|line| {
            let words = line
                .split_whitespace()
                .filter(|word| !BAR.contains(word) && !matches!(*word, "#" | ":"));
            words.collect::<Vec<_>>().join(" ")
        })
        .take_while(|row| !row.is_empty() && !row.ends_with("not checked"))
        .collect()
}

/// The row that starts with the focus `marker`, without it.
pub(crate) fn focused_of<'a>(rows: &'a [String], marker: &str) -> Option<&'a str> {
    rows.iter()
        .find_map(|row| row.strip_prefix(marker)?.strip_prefix(' '))
}

/// The color of the first drawn `text`.
pub(crate) fn ink_of(h: &mut Harness, text: &str) -> Color {
    let cell = h.find(text).expect("the text shows");
    h.buffer()[cell].fg
}

/// The color of `token` in the theme and at the color depth a harness starts with.
pub(crate) fn theme_color(token: Token) -> Color {
    Theme::new(ThemeId::Dark, ColorDepth::TrueColor).color(token)
}

/// The column of the scroll bar and its rows.
fn scroll_bar(h: &mut Harness) -> (u16, Range<u16>) {
    let buffer = h.buffer();
    let area = buffer.area;
    let is_bar = |cell: &(u16, u16)| BAR.contains(&buffer[*cell].symbol());
    let cells = (0..area.height).flat_map(|row| (0..area.width).map(move |column| (column, row)));
    let bar: Vec<(u16, u16)> = cells.filter(is_bar).collect();
    let (first, last) = (bar.first(), bar.last());
    let first = first.expect("the list has a scroll bar");
    (first.0, first.1..last.expect("the bar ends").1 + 1)
}

/// Asserts that no part of a scroll bar is on the screen.
pub(crate) fn assert_no_scroll_bar(h: &mut Harness) {
    for part in BAR {
        assert_eq!(h.find(part), None);
    }
}

/// The numbers of the visible entries of a list, counted from one, and the selected one.
type Shown = (Range<usize>, usize);

/// Asserts that every key, the wheel and a click on a row move the selection of a list of `total`
/// entries. `shown` reads what the list shows.
pub(crate) fn assert_list_moves(
    h: &mut Harness,
    total: usize,
    mut shown: impl FnMut(&mut Harness) -> Shown,
) {
    let page = shown(h).0.len();
    let last_top = total + 1 - page;
    for (key, selected, top) in [
        (KeyCode::Up, 1, 1),
        (KeyCode::Down, 2, 1),
        (KeyCode::PageUp, 1, 1),
        (KeyCode::PageDown, total.min(1 + page), last_top.min(2)),
        (KeyCode::End, total, last_top),
        (KeyCode::Down, total, last_top),
        (KeyCode::PageDown, total, last_top),
        (
            KeyCode::PageUp,
            1.max(total - page),
            last_top.min(1.max(total - page)),
        ),
        (KeyCode::Home, 1, 1),
    ] {
        h.press(key);
        assert_eq!(shown(h), (top..top + page, selected), "{key:?}");
    }

    let (column, row) = h.find("► ").expect("a row is selected");
    let cell = (column + 3, row + 2);
    for (kind, selected) in [
        (MouseEventKind::ScrollDown, 2),
        (MouseEventKind::ScrollUp, 1),
        (MouseEventKind::ScrollUp, 1),
        (MouseEventKind::Down(MouseButton::Left), 3),
    ] {
        h.mouse(kind, cell);
        assert_eq!(shown(h), (1..1 + page, selected), "{kind:?}");
    }
}

/// Asserts that a click on the scroll bar of a list of `total` entries turns a page, which keeps
/// one entry of the old page in view, and that dragging its thumb scrolls, with the selection always among the visible entries.
pub(crate) fn assert_scroll_bar_moves(
    h: &mut Harness,
    total: usize,
    mut shown: impl FnMut(&mut Harness) -> Shown,
) {
    h.press(KeyCode::Home);
    let page = shown(h).0.len();
    let (column, rows) = scroll_bar(h);
    let (top, bottom) = (rows.start, rows.end - 1);
    let left = MouseButton::Left;
    let mut act = |kind, row| {
        h.mouse(kind, (column, row));
        let (entries, selected) = shown(h);
        assert!(entries.contains(&selected));
        entries
    };
    let next = page.min(total + 1 - page);
    assert_eq!(act(MouseEventKind::Down(left), bottom), next..next + page);
    assert_eq!(act(MouseEventKind::Down(left), top), 1..1 + page);
    act(MouseEventKind::Down(left), top);
    let last = total + 1 - page..total + 1;
    assert_eq!(act(MouseEventKind::Drag(left), bottom), last);
    assert_eq!(act(MouseEventKind::Drag(left), top), 1..1 + page);
    act(MouseEventKind::Up(left), top);
    assert_eq!(act(MouseEventKind::Drag(left), bottom), 1..1 + page);
}
