//! The player window when a piece ends or falls silent, and a game without a sound output.

use std::time::Duration;

use oxysol_tui::AudioStatus;
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::i18n::{Locale, t, tf};
use oxysol_tui::settings::GlyphMode;
use tempfile::TempDir;

use crate::support::board::{assert_hidden, assert_shown, folder, returning};
use crate::support::harness::{Harness, Setup};
use crate::support::player::{
    FIELDS, Input, NO_DEVICE, STOPPED, TAB, assert_plays, assert_silent, chosen, clock, focus, ids,
    is_open, is_refused, key_line, last_title, length_of, open_by_keys, player, silent_player,
    started, tab_to, title,
};
use crate::support::settings::{ink, muted, row_cell};
use crate::support::sound::library;

const LONGER_THAN_ANY: Duration = Duration::from_secs(600);

#[test]
fn j_ply_05_the_pieces_follow_each_other_to_the_last_one() {
    let folder = folder();
    let mut h = player(&folder);
    h.press(KeyCode::Enter);
    let pieces = library();
    for (index, piece) in pieces.iter().enumerate() {
        assert_plays(&mut h, &piece.title);
        assert_eq!(chosen(&mut h), piece.title);
        h.advance_secs(1);
        h.advance(piece.length - Duration::from_secs(1));
        assert_eq!(started(&h).len(), index + 1);
        h.advance_secs(1);
    }
    assert_silent(&mut h);
    assert_shown(&mut h, STOPPED);
    h.advance(LONGER_THAN_ANY);
    let ids: Vec<String> = pieces.into_iter().map(|piece| piece.id).collect();
    assert_eq!(started(&h), ids);
}

#[test]
fn j_ply_05_nothing_follows_a_stop_or_a_silence() {
    let ends: [Input; 3] = [
        |h| h.type_char('p'),
        |h| h.click_on("p: Stop"),
        |h| h.click_on("Maximum volume .."),
    ];
    for end in ends {
        let folder = folder();
        let mut h = player(&folder);
        h.press(KeyCode::Enter);
        h.advance_secs(1);
        end(&mut h);
        h.advance(LONGER_THAN_ANY);
        h.advance_secs(1);
        assert_silent(&mut h);
        assert_eq!(started(&h), ids([0]));
        assert!(is_open(&h));
    }
}

#[test]
fn j_ply_05_a_lost_output_says_why_and_nothing_starts_when_it_comes_back() {
    let folder = folder();
    let mut h = player(&folder);
    h.press(KeyCode::Enter);
    h.advance_secs(1);
    assert_hidden(&mut h, NO_DEVICE);
    h.sound().status = AudioStatus::NoDevice;
    h.advance_secs(1);
    assert_silent(&mut h);
    assert_shown(&mut h, NO_DEVICE);
    h.sound().status = AudioStatus::Ready;
    h.advance_secs(1);
    assert_hidden(&mut h, NO_DEVICE);
    assert_shown(&mut h, STOPPED);
    h.advance(LONGER_THAN_ANY);
    assert_silent(&mut h);
    assert_eq!(started(&h), ids([0]));
}

#[test]
fn j_ply_05_nothing_follows_after_the_window_closes() {
    let folder = folder();
    let mut h = player(&folder);
    h.press(KeyCode::Enter);
    h.advance_secs(1);
    h.press(KeyCode::Esc);
    h.advance(LONGER_THAN_ANY);
    h.advance_secs(1);
    assert!(!h.sound().is_playing());
    h.press(KeyCode::Enter);
    h.advance_secs(1);
    assert_silent(&mut h);
    assert_eq!(started(&h), ids([0]));
}

#[test]
fn j_ply_05_the_choice_stays_where_the_player_moved_it() {
    let folder = folder();
    let mut h = player(&folder);
    let last = last_title();
    h.press(KeyCode::Enter);
    h.press(KeyCode::End);
    h.advance_secs(1);
    h.advance(length_of(&title(0)));
    assert_eq!(started(&h), ids([0, 1]));
    assert_eq!(chosen(&mut h), last);
    h.press(KeyCode::Enter);
    h.advance_secs(1);
    h.advance(length_of(&last));
    assert_silent(&mut h);
}

#[test]
fn j_ply_06_without_an_output_the_window_refuses_and_says_why() {
    let tries: [(&str, Input); 12] = [
        ("list", |h| h.press(KeyCode::Enter)),
        ("list", |h| h.type_char('p')),
        ("list", |h| h.type_char('t')),
        ("list", |h| h.click_on(&title(0))),
        ("Play", |h| h.press(KeyCode::Enter)),
        ("Play", |h| h.click_on("p: Play")),
        ("Sound style", |h| h.press(KeyCode::Right)),
        ("Sound style", |h| h.press(KeyCode::Enter)),
        ("Sound style", |h| h.click_on("t: Sound style")),
        ("Maximum volume", |h| h.press(KeyCode::Right)),
        ("Maximum volume", |h| h.press(KeyCode::Enter)),
        ("Maximum volume", |h| {
            let (bracket, row) = row_cell(h, "Maximum volume", '[');
            h.click(bracket + 5, row);
        }),
    ];
    let folder = folder();
    let mut h = silent_player(&folder);
    let settings = h.saved_settings();
    for (index, (field, attempt)) in tries.into_iter().enumerate() {
        tab_to(&mut h, field);
        assert!(is_refused(&mut h, attempt), "{index}");
        assert_eq!(focus(&mut h), field, "{index}");
        assert_shown(&mut h, NO_DEVICE);
        assert_eq!(h.saved_settings(), settings, "{index}");
        assert!(started(&h).is_empty(), "{index}");
    }
}

#[test]
fn j_ply_06_the_rows_are_muted_without_an_output() {
    for (has_output, open) in [
        (true, player as fn(&TempDir) -> Harness),
        (false, silent_player),
    ] {
        let folder = folder();
        let mut h = open(&folder);
        for label in ["t: Sound style", "Maximum volume"] {
            assert_eq!(ink(&mut h, label) == muted(), !has_output, "{label}");
        }
    }
}

#[test]
fn j_ply_06_the_key_line_names_only_what_still_acts() {
    let folder = folder();
    let mut h = silent_player(&folder);
    let key_lines = [
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "   Enter: Next",
        "   Enter: Close",
    ];
    for (field, keys) in FIELDS.into_iter().zip(key_lines) {
        tab_to(&mut h, field);
        assert_eq!(key_line(&mut h), format!("{TAB}{keys}"), "{field}");
    }
    tab_to(&mut h, "Next");
    h.press(KeyCode::Enter);
    assert_eq!(chosen(&mut h), title(1));
    tab_to(&mut h, "Close");
    h.press(KeyCode::Enter);
    assert!(h.modal().is_none());
}

/// The lines between the borders of the window, without the blanks that a wide character needs.
fn plain_window(h: &mut Harness) -> Vec<String> {
    let lines = h.lines();
    let framed = lines.iter().filter_map(|line| {
        let (_, after_left) = line.split_once(['║', '|'])?;
        let (inside, _) = after_left.rsplit_once(['║', '|'])?;
        Some(inside)
    });
    framed.map(plain).collect()
}

fn plain(text: &str) -> String {
    text.split_whitespace().collect()
}

fn keyed(label: &str, key: &str) -> String {
    tf("common.keys.hint", &[("keys", key), ("label", &t(label))])
}

/// The texts that the window shows while a piece plays, with the focus on the row Sound: the
/// longest line of keys.
fn texts_of(title: &str) -> Vec<String> {
    let key = |name: &str| t(&format!("help.key.{name}")).into_owned();
    let hint = |keys: &str, action: &str| {
        let action = t(action);
        tf("common.keys.hint", &[("keys", keys), ("label", &action)])
    };
    let key_line = [
        hint(
            &format!("{}/{}", key("left"), key("right")),
            "settings.footer.change",
        ),
        hint(&key("tab"), "settings.player.next_field"),
        hint(&key("enter"), "settings.footer.toggle"),
    ];
    let time = format!("0:00 / {}", clock(title));
    vec![
        key_line.concat(),
        title.to_owned(),
        time,
        keyed("settings.row.sound_style", "t"),
        t("settings.row.master").into_owned(),
        keyed("settings.player.previous", &key("up")),
        keyed("settings.footer.stop", "p"),
        keyed("settings.player.next", &key("down")),
        keyed("menu.footer.close", &key("esc")),
        t("settings.player.title_column").into_owned(),
        t("settings.player.genre").into_owned(),
        t("settings.player.place").into_owned(),
        t("settings.player.allowed").into_owned(),
        t("settings.player.length").into_owned(),
    ]
}

fn assert_whole(h: &mut Harness, texts: &[String]) {
    let window = plain_window(h);
    for text in texts {
        let found = window.iter().any(|line| line.contains(&plain(text)));
        assert!(found, "{text}:\n{}", h.text());
    }
}

#[test]
fn j_ply_06_nothing_is_cut_in_any_language() {
    let titles: Vec<String> = library().into_iter().map(|piece| piece.title).collect();
    let longest = titles.iter().max_by_key(|title| title.chars().count());
    let longest = longest.expect("the library has pieces");
    let place = titles.iter().position(|title| title == longest);
    for locale in Locale::offered() {
        for symbols in [GlyphMode::Unicode, GlyphMode::Ascii] {
            let folder = folder();
            let mut h = Setup {
                pieces: library(),
                ..returning(|settings| (settings.locale, settings.glyph_mode) = (locale, symbols))
            }
            .open(folder.path());
            open_by_keys(&mut h);
            for _ in 0..place.expect("the longest title is one of them") {
                h.press(KeyCode::Down);
            }
            h.press(KeyCode::Enter);
            h.press(KeyCode::Tab);
            h.press(KeyCode::Tab);
            assert_whole(&mut h, &texts_of(longest));
            h.sound().status = AudioStatus::NoDevice;
            h.advance_secs(1);
            let silent = [
                t("settings.audio.no_device").into_owned(),
                keyed("settings.player.play", "p"),
            ];
            assert_whole(&mut h, &silent);
        }
    }
}
