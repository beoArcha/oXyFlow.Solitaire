//! Opening the player window and reading what it shows.

use std::time::Duration;

use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::{AudioStatus, Modal, Screen, SoundCue};
use tempfile::TempDir;

use super::board::{assert_hidden, assert_shown, returning};
use super::harness::{Harness, Setup};
use super::settings::{focus_row, open_settings};
use super::sound::library;

pub(crate) type Input = fn(&mut Harness);

/// The places of the focus, in the order of Tab (when Equalizer is a preset).
pub(crate) const FIELDS: [&str; 10] = [
    "list",
    "Sound style",
    "Maximum volume",
    "bar",
    "Speed",
    "Equalizer",
    "Previous",
    "Play",
    "Next",
    "Close",
];

/// The key that a field names in front of its word, if it has one.
fn key_of(field: &str) -> Option<&'static str> {
    match field {
        "Sound style" => Some("t"),
        "Previous" => Some("Up"),
        "Play" => Some("p"),
        "Next" => Some("Down"),
        "Close" => Some("Esc"),
        _ => None,
    }
}

/// Where the signs of the chosen piece and of the playing one and the title stand, counted from the
/// border of the window.
const CHOSEN_COLUMN: usize = 1;
const PLAYING_COLUMN: usize = 2;
const TITLE_COLUMN: usize = 4;

pub(crate) const STOPPED: &str = "Nothing is playing.";
pub(crate) const NO_DEVICE: &str = "Sound is unavailable: no working audio device was found.";
pub(crate) const TAB: &str = "Tab: Next field";

/// The Sound tab with the focus on the row Player window.
pub(crate) fn on_the_row(setup: Setup, folder: &TempDir) -> Harness {
    let mut h = Setup {
        pieces: library(),
        ..setup
    }
    .open(folder.path());
    open_settings(&mut h, "Sound");
    focus_row(&mut h, "Player window");
    h
}

/// The open window, with the music switched on.
pub(crate) fn player(folder: &TempDir) -> Harness {
    let setup = returning(|settings| settings.audio.game_music.enabled = true);
    let mut h = on_the_row(setup, folder);
    h.press(KeyCode::Enter);
    assert!(is_open(&h));
    h
}

/// The open window of a game without a sound output.
pub(crate) fn silent_player(folder: &TempDir) -> Harness {
    let setup = Setup {
        audio_status: AudioStatus::NoDevice,
        ..returning(|_| {})
    };
    let mut h = on_the_row(setup, folder);
    h.press(KeyCode::Enter);
    assert!(is_open(&h));
    h
}

pub(crate) fn is_open(h: &Harness) -> bool {
    matches!(h.modal(), Some(Modal::Player(_)))
}

/// The title of the piece at `place` of the list.
pub(crate) fn title(place: usize) -> String {
    library().swap_remove(place).title
}

/// The title of the last piece of the list.
pub(crate) fn last_title() -> String {
    title(library().len() - 1)
}

/// The ids of the pieces at `places` of the list, in this order.
pub(crate) fn ids<const N: usize>(places: [usize; N]) -> Vec<String> {
    places.map(|place| library().swap_remove(place).id).into()
}

pub(crate) fn length_of(title: &str) -> Duration {
    let mut pieces = library().into_iter();
    let piece = pieces.find(|piece| piece.title == title);
    piece.expect("the library has the piece").length
}

/// The length of the piece `title` in minutes and seconds.
pub(crate) fn clock(title: &str) -> String {
    let seconds = length_of(title).as_secs();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The title and the drawn line of the listed piece with `sign` in `column`.
fn signed_piece(lines: &[String], column: usize, sign: char) -> Option<(String, usize)> {
    let rows = lines.iter().enumerate();
    let mut signed = rows.filter_map(|(at, line)| {
        let (_, row) = line.split_once('║')?;
        (row.chars().nth(column) == Some(sign)).then_some((row, at))
    });
    let pieces = library();
    signed.find_map(|(row, at)| {
        let cells: String = row.chars().skip(TITLE_COLUMN).collect();
        let (title, _) = cells.split_once("  ")?;
        let listed = pieces.iter().any(|piece| piece.title == title);
        listed.then(|| (title.to_owned(), at))
    })
}

pub(crate) fn chosen(h: &mut Harness) -> String {
    let piece = signed_piece(&h.lines(), CHOSEN_COLUMN, '►');
    piece.expect("the chosen piece shows").0
}

pub(crate) fn playing(h: &mut Harness) -> Option<String> {
    Some(signed_piece(&h.lines(), PLAYING_COLUMN, '♫')?.0)
}

/// The field that is drawn with the focus: a marker stands before a row or a button, and the chosen
/// piece of the list has the ground of the focus.
pub(crate) fn focus(h: &mut Harness) -> &'static str {
    let lines = h.lines();
    let (_, row) = signed_piece(&lines, CHOSEN_COLUMN, '►').expect("the chosen piece shows");
    let sign = lines[row].chars().position(|sign| sign == '►');
    let cell = sign.and_then(|column| u16::try_from(column).ok());
    let cell = cell.zip(u16::try_from(row).ok());
    let (column, row) = cell.expect("the sign is on the screen");
    let buffer = h.buffer();
    let on_the_list = buffer[(column, row)].bg != buffer[(column - 1, row)].bg;
    let text = lines.join("\n").replace("p: Stop", "p: Play");
    let has_focus = |field: &&str| match *field {
        "list" => on_the_list,
        "bar" => text.contains("► Position "),
        "Speed" => text.contains("► Speed "),
        "Equalizer" => text.contains("► Equalizer "),
        "Maximum volume" => text.contains("► Maximum volume .."),
        field => key_of(field).is_some_and(|key| text.contains(&format!("► {key}: {field} "))),
    };
    let focused: Vec<&str> = FIELDS.into_iter().filter(has_focus).collect();
    assert_eq!(focused.len(), 1, "{focused:?}\n{text}");
    focused[0]
}

/// The ids of the pieces started so far.
pub(crate) fn started(h: &Harness) -> Vec<String> {
    h.sound().pieces.clone()
}

/// The line of keys above the buttons.
pub(crate) fn key_line(h: &mut Harness) -> String {
    let lines = h.lines();
    let line = lines.iter().find(|line| line.contains(TAB));
    let line = line.expect("the window names its keys");
    line.trim_matches([' ', '║']).to_owned()
}

/// Moves the focus forward to `field`, from wherever it is.
pub(crate) fn tab_to(h: &mut Harness, field: &str) {
    h.press_until(KeyCode::Tab, |h| focus(h) == field);
}

/// Whether `act` is answered with the cue of a refusal and nothing else.
pub(crate) fn is_refused(h: &mut Harness, act: impl FnOnce(&mut Harness)) -> bool {
    let mark = h.cue_count();
    act(h);
    h.cues_since(mark) == [SoundCue::MenuUnavailable]
}

pub(crate) fn assert_plays(h: &mut Harness, title: &str) {
    assert_eq!(playing(h).as_deref(), Some(title));
    assert_shown(h, &format!("Playing: {title}"));
    assert!(h.sound().is_playing());
}

pub(crate) fn assert_silent(h: &mut Harness) {
    assert_eq!(playing(h), None);
    assert_hidden(h, "Playing:");
    assert!(!h.sound().is_playing());
}

/// Opens the window from the main menu by keys alone, which works in every language.
pub(crate) fn open_by_keys(h: &mut Harness) {
    for _ in 0..4 {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Enter);
    assert_eq!(h.screen(), Screen::Settings);
    h.press(KeyCode::BackTab);
    h.press(KeyCode::Up);
    h.press(KeyCode::Enter);
    assert!(is_open(h));
}
