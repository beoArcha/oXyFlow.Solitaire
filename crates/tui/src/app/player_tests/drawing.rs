//! How the window looks: the two signs, the facts of a piece, both glyph sets and every language.

use super::*;
use crate::audio::MusicGenre;
use crate::dialog::DialogRequest;
use crate::i18n::{Locale, t};
use crate::settings::GlyphMode;
use crate::test_support::{PLAIN, close_label};
use crate::wide_locale_tests::{
    assert_buffer_clean, draw_buffer, find_text_cell, with_wide_locale,
};

fn main_menu_piece() -> PieceInfo {
    PieceInfo {
        id: "menu_001".to_owned(),
        title: "First Deal".to_owned(),
        tags: ["music", "main-menu"].map(str::to_owned).to_vec(),
        length: Duration::from_secs(83),
    }
}

fn library() -> Vec<PieceInfo> {
    let mut pieces = sound_pieces();
    pieces.insert(0, main_menu_piece());
    pieces
}

fn open_in(caps: TerminalCaps, locale: Locale) -> Player {
    let settings = Settings {
        locale,
        ..Settings::for_caps(&caps)
    };
    let mut player = Player::on_row(settings, caps, AudioStatus::Ready, library());
    player.press(KeyCode::Enter);
    player
}

#[test]
fn a_piece_shows_its_genre_place_and_length() {
    let mut player = open_in(TRUE_COLOR, Locale::EnUs);
    for (title, facts) in [
        ("First Deal", ["–", "Main menu", "1:23"]),
        ("Two Sugars", ["Jazz", "In the game", "1:47"]),
        ("Full Table", ["Drum roll", "After a win", "0:12"]),
    ] {
        let line = player.line_of(title).expect("drawn");
        for fact in facts {
            assert!(line.contains(fact), "{fact}: {line}");
        }
    }
}

#[test]
fn a_menu_piece_with_a_genre_shows_both_and_is_allowed_only_while_the_genre_is_on() {
    for (holiday, menu_on, allowed) in [
        (true, true, "Yes"),
        (false, true, "No"),
        (true, false, "No"),
    ] {
        let mut settings = Settings::default();
        settings.audio.game_music.enabled = true;
        settings.audio.menu_music.enabled = menu_on;
        settings.audio.genres.set(MusicGenre::Holiday, holiday);
        let mut carol = main_menu_piece();
        carol.tags.push(MusicGenre::Holiday.id().to_owned());
        let mut player = Player::open_with(settings, AudioStatus::Ready, vec![carol]);
        let line = player.line_of("First Deal").expect("drawn");
        for fact in ["Winter holidays", "Main menu", allowed] {
            assert!(line.contains(fact), "{fact}: {line}");
        }
    }
}

#[test]
fn the_chosen_and_the_playing_piece_have_their_own_signs_in_separate_columns() {
    for (caps, chosen, plays) in [(TRUE_COLOR, "►", "♫"), (PLAIN, ">", "~")] {
        let mut player = open_in(caps, Locale::EnUs);
        player.press(KeyCode::Enter);
        assert!(player.has_line(&format!("{chosen}{plays} First Deal")));
        player.press(KeyCode::Down);
        assert!(player.has_line("   First Deal"));
        assert!(player.has_line(&format!("{chosen}{plays} Quiet Foundation")));
        player.press(KeyCode::Char('p'));
        assert!(player.has_line(&format!("{chosen}  Quiet Foundation")));
        assert!(player.has_line("   First Deal"));
    }
}

#[test]
fn the_settings_title_does_not_show_above_the_player_window() {
    for (width, height) in [(100, 30), (130, 40)] {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, width, height);
        let audio = SimulatedAudio::new(AudioStatus::Ready, library());
        h.app.services.audio = Box::new(audio);
        h.app.apply(Effect::Goto(Screen::Settings));
        let title = t("common.settings.title").into_owned();
        assert!(h.lines()[0].contains(&title), "{width}x{height}");
        h.app.apply(Effect::Open(DialogRequest::Player));
        assert!(
            !h.lines()[0].contains(&title),
            "{width}x{height}: {:?}",
            h.lines()[0]
        );
        h.press(KeyCode::Esc);
        assert!(h.lines()[0].contains(&title), "{width}x{height}");
    }
}

#[test]
fn the_settings_title_stays_visible_beside_a_focused_docked_help_window() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 160, 50);
    h.app.apply(Effect::Goto(Screen::Settings));
    h.type_char('?');
    h.type_char('d');
    h.press(KeyCode::F(6));
    let title = t("common.settings.title").into_owned();
    assert!(h.lines()[0].contains(&title), "{:?}", h.lines()[0]);
}

#[test]
fn the_ascii_window_draws_nothing_but_ascii() {
    let mut player = open_in(PLAIN, Locale::EnUs);
    assert_eq!(player.h.app.settings().glyph_mode, GlyphMode::Ascii);
    player.press(KeyCode::Enter);
    let text = player.h.text();
    assert!(text.is_ascii(), "{text}");
}

#[test]
fn the_box_and_the_buttons_keep_their_places_while_a_piece_starts_and_stops() {
    let mut player = open_in(TRUE_COLOR, Locale::EnUs);
    let place = |player: &mut Player| (player.h.find("Down: Next"), player.h.find("Title"));
    let silent = place(&mut player);
    player.press(KeyCode::Enter);
    assert_eq!(place(&mut player), silent);
}

#[test]
fn every_language_fits_the_smallest_screen_in_both_glyph_sets() {
    let mut long_library = library();
    long_library.push(PieceInfo {
        id: "holiday_long".to_owned(),
        title: "Przybieżeli do Betlejem".to_owned(),
        tags: ["music", "main-menu", "holiday"]
            .map(str::to_owned)
            .to_vec(),
        length: Duration::from_secs(114),
    });
    for locale in Locale::ALL {
        for caps in [TRUE_COLOR, PLAIN] {
            let mut settings = Settings {
                locale,
                ..Settings::for_caps(&caps)
            };
            settings.audio.game_music.enabled = false;
            settings.audio.menu_music.enabled = false;
            let mut player =
                Player::on_row(settings, caps, AudioStatus::Ready, long_library.clone());
            player.press(KeyCode::Enter);
            player.press(KeyCode::Enter);
            for piece in library() {
                let length = piece.length.as_secs();
                let time = format!("{}:{:02}", length / 60, length % 60);
                let line = player.line_of(&piece.title).expect("drawn");
                assert!(line.contains(&time), "{}: {line}", locale.id());
            }
            for key in [
                "settings.player.length",
                "settings.player.allowed",
                "settings.player.previous",
                "settings.player.restart",
            ] {
                assert!(player.has_line(&t(key)), "{} {key}", locale.id());
            }
            assert!(player.has_line("0:00 / 1:23"), "{}", locale.id());
            assert!(player.has_line(&close_label()), "{}", locale.id());
            let off_menu = crate::i18n::tf(
                "settings.player.off_group",
                &[("name", &t("settings.row.menu_music"))],
            );
            assert!(player.has_line(&off_menu), "{}: {off_menu}", locale.id());
            player.press(KeyCode::Down);
            let off_game = crate::i18n::tf(
                "settings.player.off_group",
                &[("name", &t("settings.row.game_music"))],
            );
            assert!(player.has_line(&off_game), "{}: {off_game}", locale.id());
            let mut sound_off = Settings {
                locale,
                ..Settings::for_caps(&caps)
            };
            sound_off.audio.enabled = false;
            let mut silent =
                Player::on_row(sound_off, caps, AudioStatus::Ready, long_library.clone());
            silent.press(KeyCode::Enter);
            assert!(
                silent.has_line(&t("settings.player.off_sound")),
                "{}: off_sound",
                locale.id()
            );
        }
    }
}

#[test]
fn two_cell_characters_keep_the_table_and_the_buttons_straight() {
    with_wide_locale(|| {
        let mut player = open_in(TRUE_COLOR, Locale::EnUs);
        player.press(KeyCode::Enter);
        let buffer = draw_buffer(&mut player.h);
        assert_buffer_clean(&buffer, "player window", false);
        let ends: Vec<_> = library()
            .iter()
            .map(|piece| {
                let (column, row) = find_text_cell(&buffer, &piece.title).expect("drawn");
                (column..buffer.area.width).find(|&x| buffer[(x, row)].symbol() == ":")
            })
            .collect();
        assert!(ends[0].is_some());
        assert!(ends.iter().all(|end| *end == ends[0]), "{ends:?}");
        let next = find_text_cell(&buffer, &t("settings.player.next")).expect("drawn");
        player.h.click(next.0, next.1);
        assert_eq!(player.playing().as_deref(), Some(FIRST));
    });
}
