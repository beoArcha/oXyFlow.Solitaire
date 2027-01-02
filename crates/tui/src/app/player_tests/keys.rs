//! The keys named in the player window: Up and Down from every field, `t` from every field, the
//! line of keys and the labels that name their keys.

use super::*;
use crate::accessibility_tests::one_form::{assert_one_form, row_with};
use crate::action::{Nav, SettingsCommand};
use crate::i18n::{Locale, t};
use crate::input::primary_key;
use crate::test_support::{PLAIN, close_label};
use crate::text::columns_of;
use crate::widgets::controls::keys::keyed;

const FOCUS_PLACES: usize = 10;
const THIRD: &str = "calm_003";
const FOURTH: &str = "electro_001";
const FOURTH_TITLE: &str = "Stock Pulse";

fn tab_to(player: &mut Player, place: usize) {
    for _ in 0..place {
        player.press(KeyCode::Tab);
    }
}

fn marked(player: &mut Player, title: &str) -> bool {
    player.line_of(title).is_some_and(|line| line.contains('►'))
}

fn focus_place(player: &Player) -> usize {
    match player.h.app.modal() {
        Some(Modal::Player(window)) => window.focus_place_for_test(),
        _ => panic!("the player window is open"),
    }
}

fn at(place: usize, playing: bool) -> Player {
    let mut player = Player::open();
    if playing {
        player.press(KeyCode::Enter);
        player.h.advance(0);
        player.h.advance(5);
    }
    tab_to(&mut player, place);
    player
}

fn without_sound_at(place: usize) -> Player {
    let mut player = Player::open_with(Settings::default(), AudioStatus::NoDevice, sound_pieces());
    tab_to(&mut player, place);
    player
}

fn text(player: &mut Player) -> String {
    player.h.lines().join("\n")
}

fn key_line(player: &mut Player) -> String {
    let next_field = t("settings.player.next_field");
    player
        .h
        .lines()
        .into_iter()
        .find(|line| line.contains(next_field.as_ref()))
        .unwrap_or_default()
}

fn named_keys(line: &str) -> Vec<(String, KeyCode)> {
    let tab = primary_key(Nav::FocusNext).unwrap_or_default();
    let left = primary_key(Nav::Left).unwrap_or_default();
    let right = primary_key(Nav::Right).unwrap_or_default();
    let enter = primary_key(Nav::Select).unwrap_or_default();
    [
        (tab, KeyCode::Tab),
        (left, KeyCode::Left),
        (right, KeyCode::Right),
        (enter, KeyCode::Enter),
    ]
    .into_iter()
    .filter(|(name, _)| line.contains(name.as_str()))
    .collect()
}

fn press_code(player: &mut Player, code: KeyCode) {
    player.press(code);
}

#[test]
fn up_and_down_move_only_the_choice_while_nothing_plays_from_every_field() {
    for place in 0..FOCUS_PLACES {
        let mut player = Player::open();
        tab_to(&mut player, place);
        let focus = focus_place(&player);
        player.press(KeyCode::Down);
        assert_eq!(player.playing(), None, "place {place}");
        assert!(marked(&mut player, SECOND_TITLE), "place {place}");
        assert_eq!(focus_place(&player), focus, "focus moved {place}");
        player.press(KeyCode::Up);
        assert_eq!(player.playing(), None);
        assert!(marked(&mut player, "Quiet Foundation"));
        player.press(KeyCode::Up);
        assert_eq!(player.playing(), None);
        assert!(marked(&mut player, "Quiet Foundation"));
        player.press(KeyCode::PageDown);
        assert_eq!(player.playing(), None);
        assert!(marked(&mut player, LAST_TITLE));
        player.press(KeyCode::Down);
        assert_eq!(player.playing(), None);
        assert!(marked(&mut player, LAST_TITLE));
        assert_eq!(focus_place(&player), focus, "focus moved at end {place}");
    }
}

#[test]
fn up_and_down_play_the_neighbour_from_every_field_while_a_piece_plays() {
    for place in 0..FOCUS_PLACES {
        let mut player = Player::open();
        player.press(KeyCode::Enter);
        tab_to(&mut player, place);
        let focus = focus_place(&player);
        player.press(KeyCode::Down);
        assert_eq!(player.playing().as_deref(), Some(SECOND), "place {place}");
        assert!(marked(&mut player, SECOND_TITLE));
        assert_eq!(focus_place(&player), focus, "focus moved {place}");
        player.press(KeyCode::Up);
        assert_eq!(player.playing().as_deref(), Some(FIRST));
        assert!(marked(&mut player, "Quiet Foundation"));
        player.press(KeyCode::Up);
        assert_eq!(player.playing().as_deref(), Some(FIRST));
        assert!(marked(&mut player, "Quiet Foundation"));

        let mut last = Player::open();
        last.press(KeyCode::End);
        last.press(KeyCode::Char('p'));
        assert_eq!(last.playing().as_deref(), Some(LAST));
        tab_to(&mut last, place);
        last.press(KeyCode::Down);
        assert_eq!(last.playing().as_deref(), Some(LAST));
        assert!(marked(&mut last, LAST_TITLE));
    }
}

#[test]
fn a_rapid_run_of_down_starts_each_neighbour_and_ends_on_the_right_piece() {
    let mut player = Player::open();
    player.press(KeyCode::Enter);
    for expected in [SECOND, THIRD, FOURTH] {
        player.press(KeyCode::Down);
        assert_eq!(player.playing().as_deref(), Some(expected));
    }
    assert!(marked(&mut player, FOURTH_TITLE));
    let status = player.line_of(FOURTH_TITLE).expect("drawn");
    assert!(status.contains("Stock Pulse"));
    assert_eq!(player.sound.borrow().position, Duration::ZERO);
}

#[test]
fn t_takes_the_next_timbre_from_every_field_and_the_piece_goes_on() {
    for place in 0..FOCUS_PLACES {
        let mut player = Player::open();
        player.press(KeyCode::Enter);
        player.h.advance(0);
        player.h.advance(10);
        tab_to(&mut player, place);
        let focus = focus_place(&player);
        let before = player.h.app.settings().sound_style.clone();
        player.press(KeyCode::Char('t'));
        assert_ne!(player.h.app.settings().sound_style, before, "place {place}");
        assert_eq!(player.playing().as_deref(), Some(FIRST), "place {place}");
        assert_eq!(focus_place(&player), focus, "focus moved {place}");
        player.h.advance(1);
        assert_eq!(
            player.sound.borrow().position,
            Duration::from_secs(11),
            "place {place}"
        );
        assert!(player.has_line("Playing: Quiet Foundation (Calm)   0:11 / 1:36"));
        assert_eq!(
            player
                .h
                .storage
                .borrow()
                .settings
                .as_ref()
                .map(|saved| saved.sound_style.clone()),
            Some(player.h.app.settings().sound_style.clone())
        );
    }
}

#[test]
fn t_changes_nothing_without_a_sound_output_and_leaves_the_focus() {
    for place in 0..FOCUS_PLACES {
        let settings = Settings::default();
        let mut player = Player::open_with(settings.clone(), AudioStatus::NoDevice, sound_pieces());
        tab_to(&mut player, place);
        let focus = focus_place(&player);
        player.press(KeyCode::Char('t'));
        assert_eq!(*player.h.app.settings(), settings);
        assert_eq!(player.playing(), None);
        assert!(player.is_open());
        assert_eq!(focus_place(&player), focus);
        assert!(player.has_line(&t("settings.audio.no_device")));
    }
}

#[test]
fn the_labels_name_their_keys_from_the_key_table() {
    let key = primary_key(SettingsCommand::Timbre).unwrap_or_default();
    assert_eq!(key, "t");
    let mut player = Player::open();
    let timbre = t("settings.row.sound_style");
    assert!(player.has_line(&format!("{key}: {timbre}")));
    for (nav, word) in [
        (Nav::Up, "settings.player.previous"),
        (Nav::Down, "settings.player.next"),
    ] {
        let label = format!("[ {} ]", keyed(nav, &t(word)));
        assert!(player.has_line(&label), "{label}");
    }
    let listen = primary_key(SettingsCommand::Listen).unwrap_or_default();
    assert_eq!(listen, "p");
    assert!(player.has_line(&format!("[ {listen}: {} ]", t("settings.player.play"))));
    assert!(player.has_line(&format!("[ {} ]", close_label())));
}

#[test]
fn every_key_named_in_the_key_line_acts_at_its_focus() {
    for place in 0..FOCUS_PLACES {
        for playing in [false, true] {
            let mut player = at(place, playing);
            let line = key_line(&mut player);
            let named = named_keys(&line);
            assert!(
                named
                    .iter()
                    .any(|(name, _)| { name == &primary_key(Nav::FocusNext).unwrap_or_default() }),
                "every focus names Tab: {line:?}"
            );
            for (name, code) in named {
                let mut fresh = at(place, playing);
                let before = text(&mut fresh);
                press_code(&mut fresh, code);
                assert_ne!(
                    before,
                    text(&mut fresh),
                    "{name} named at focus {place}, playing {playing}: {line:?}"
                );
            }
        }
        let mut player = without_sound_at(place);
        let line = key_line(&mut player);
        for (name, code) in named_keys(&line) {
            let mut fresh = without_sound_at(place);
            let before = text(&mut fresh);
            press_code(&mut fresh, code);
            assert_ne!(
                before,
                text(&mut fresh),
                "{name} named without output at focus {place}: {line:?}"
            );
        }
    }
}

#[test]
fn the_listen_and_close_keys_act_from_every_field() {
    for place in 0..FOCUS_PLACES {
        let mut player = Player::open();
        tab_to(&mut player, place);
        player.press(KeyCode::Char('p'));
        assert_eq!(player.playing().as_deref(), Some(FIRST), "place {place}");
        player.press(KeyCode::Char('p'));
        assert_eq!(player.playing(), None, "place {place}");
        player.press(KeyCode::Esc);
        assert!(!player.is_open(), "place {place}");
    }
}

#[test]
fn the_key_line_and_labels_fit_at_100_by_30_in_every_language_and_glyph_set() {
    for locale in Locale::ALL {
        for caps in [TRUE_COLOR, PLAIN] {
            let settings = Settings {
                locale,
                ..Settings::for_caps(&caps)
            };
            for place in 0..FOCUS_PLACES {
                let mut player =
                    Player::on_row(settings.clone(), caps, AudioStatus::Ready, sound_pieces());
                player.press(KeyCode::Enter);
                tab_to(&mut player, place);
                let line = key_line(&mut player);
                assert!(
                    !line.trim().is_empty(),
                    "{} {place}: key line missing",
                    locale.id()
                );
                let shadow = line.trim();
                let width = crate::text::width(shadow);
                assert!(width <= 98, "{} {place}: {width} {line:?}", locale.id());
                let timbre = keyed(SettingsCommand::Timbre, &t("settings.row.sound_style"));
                assert!(
                    player.has_line(&timbre),
                    "{}: missing {timbre}",
                    locale.id()
                );
                for nav in [Nav::Up, Nav::Down] {
                    let key = keyed(nav, "");
                    assert!(
                        player.has_line(&format!(" {key}")),
                        "{}: missing key {key}",
                        locale.id()
                    );
                }
                if !caps.unicode {
                    for glyph in ['↑', '↓', '←', '→', '◄', '►'] {
                        assert!(
                            !player.h.text().contains(glyph),
                            "{}: arrow glyph {glyph}",
                            locale.id()
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_window_has_one_form_at_every_focus_in_every_language() {
    for locale in Locale::offered() {
        let settings = Settings {
            locale,
            ..Settings::default()
        };
        for status in [AudioStatus::Ready, AudioStatus::NoDevice] {
            let mut player = Player::open_with(settings.clone(), status, sound_pieces());
            let buttons = [
                keyed(Nav::Up, &t("settings.player.previous")),
                keyed(SettingsCommand::Listen, &t("settings.player.play")),
                keyed(Nav::Down, &t("settings.player.next")),
                close_label(),
            ];
            let next_field = keyed(Nav::FocusNext, &t("settings.player.next_field"));
            for place in 0..FOCUS_PLACES {
                let context = format!("{locale:?} {status:?} place {place}");
                let row = row_with(&mut player.h, &next_field);
                assert_one_form(&mut player.h, &buttons, row, &context);
                player.press(KeyCode::Tab);
            }
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_click_on_the_key_line_does_what_the_key_does() {
    let next_field = keyed(Nav::FocusNext, &t("settings.player.next_field"));
    let mut player = Player::open();
    player.click_text(&next_field);
    assert_eq!(focus_place(&player), 1);
    player.back_tab();
    player.click_text(&keyed(Nav::Select, &t("settings.player.play")));
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    assert_eq!(focus_place(&player), 0);
    player.h.advance(0);
    player.h.advance(12);
    assert!(player.has_line("0:12 / 1:36"));
    player.click_text(&keyed(Nav::Select, &t("settings.player.restart")));
    assert_eq!(player.playing().as_deref(), Some(FIRST));
    assert!(player.has_line("0:00 / 1:36"));
}

#[test]
fn under_the_quit_question_the_style_row_does_not_name_its_key() {
    let mut player = Player::open();
    let name = t("settings.row.sound_style");
    let row = keyed(SettingsCommand::Timbre, &name);
    let (column, line) = player.h.find(&row).expect("the row names its key");
    let shift = columns_of(&row) - columns_of(&name);
    player.h.type_char('q');
    assert_eq!(player.h.find(&row), None, "{}", player.h.text());
    assert_eq!(player.h.find(&name), Some((column + shift, line)));
    player.h.press(KeyCode::Esc);
    assert_eq!(player.h.find(&row), Some((column, line)));
}
