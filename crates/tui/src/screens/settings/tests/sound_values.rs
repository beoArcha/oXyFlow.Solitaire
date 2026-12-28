use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField, SoundSlider, Step};
use super::super::tabs::Tab;
use super::super::values::value_text;
use super::dependent_rows::open_with;
use super::{bare, changed, focus_in_tab, row, value};
use crate::audio::{AudioChannel, StyleInfo};
use crate::i18n::{Locale, set_locale, t};
use crate::settings::Settings;
use crate::test_support::music_off;

#[test]
fn master_moves_in_fives_and_stays_between_0_and_100() {
    let at = |volume: u8| {
        let mut settings = music_off();
        settings.audio.master = volume;
        settings
    };
    assert_eq!(
        changed(Field::Sound(SoundField::MASTER), &at(70), Step::Next)
            .audio
            .master,
        75
    );
    assert_eq!(
        changed(Field::Sound(SoundField::MASTER), &at(70), Step::Previous)
            .audio
            .master,
        65
    );
    assert_eq!(
        changed(Field::Sound(SoundField::MASTER), &at(98), Step::Next)
            .audio
            .master,
        100
    );
    assert_eq!(
        changed(Field::Sound(SoundField::MASTER), &at(100), Step::Next)
            .audio
            .master,
        100
    );
    assert_eq!(
        changed(Field::Sound(SoundField::MASTER), &at(3), Step::Previous)
            .audio
            .master,
        0
    );
    assert_eq!(
        changed(Field::Sound(SoundField::MASTER), &at(0), Step::Previous)
            .audio
            .master,
        0
    );
}

#[test]
fn channel_switches_and_steps_on_left_right_when_off() {
    let base = music_off();
    let music_on = changed(Field::Sound(SoundField::MUSIC), &base, Step::Next);
    assert!(music_on.audio.game_music.enabled);
    assert_eq!(music_on.audio.game_music.level, 100);
    assert!(music_on.audio.effects.enabled);

    let game_stepped = changed(
        Field::Sound(SoundField::Slider(SoundSlider::Channel(
            AudioChannel::Effects,
        ))),
        &base,
        Step::Previous,
    );
    assert!(game_stepped.audio.effects.enabled);
    assert_eq!(game_stepped.audio.effects.level, 95);
    assert!(!game_stepped.audio.game_music.enabled);
}

#[test]
fn values_name_the_theme_locale_and_volume() {
    let base = music_off();
    assert_eq!(value(Field::Language, &base), "English (US)");
    assert_eq!(value(Field::Theme, &base), "Dark");
    let master = value(Field::Sound(SoundField::MASTER), &base);
    assert!(
        master.starts_with("On") && master.ends_with(" 70%"),
        "{master}"
    );
    let game = value(
        Field::Sound(SoundField::Slider(SoundSlider::Channel(
            AudioChannel::Effects,
        ))),
        &base,
    );
    assert!(game.starts_with("On") && game.ends_with("100%"), "{game}");
}

#[test]
fn unavailable_sound_rows_do_not_repeat_unavailable_in_every_value() {
    let base = music_off();
    assert!(!row(Field::Sound(SoundField::MUSIC), &base, false).contains("unavailable"));
    assert!(!row(Field::Sound(SoundField::MUSIC), &base, true).contains("unavailable"));
    assert!(!row(Field::Theme, &base, false).contains("unavailable"));
}

#[test]
fn volume_is_adjusted_with_the_arrows_and_clamped() {
    let mut h = open_with(music_off());
    focus_in_tab(&mut h, Tab::Popular, Field::Sound(SoundField::MASTER));
    for _ in 0..14 {
        h.press(KeyCode::Left);
    }
    assert_eq!(h.app.settings().audio.master, 0);
    for _ in 0..25 {
        h.press(KeyCode::Right);
    }
    assert_eq!(h.app.settings().audio.master, 100);
    let master = h
        .lines_without_pane()
        .into_iter()
        .find(|line| line.contains("Sound") && line.contains('%'))
        .unwrap_or_default();
    assert!(bare(&master).ends_with("100%"), "{master}");
}

#[test]
fn the_row_text_uses_the_line_format() {
    let base = music_off();
    let master = row(Field::Sound(SoundField::MASTER), &base, true);
    assert!(master.starts_with("Sound "), "{master}");
    assert!(master.ends_with(" 70%"), "{master}");
    assert!(!master.contains("[70]"), "{master}");
    assert_eq!(t("settings.row.line"), "{label} {value}");
}

fn timbre(id: &str) -> Settings {
    Settings {
        sound_style: id.to_owned(),
        ..music_off()
    }
}

#[test]
fn the_known_timbres_have_their_own_names_in_two_locales() {
    let known = [
        (Locale::EnUs, "Soft", "Retro"),
        (Locale::PlPl, "Łagodny", "Retro"),
    ];
    for (locale, soft, retro) in known {
        set_locale(locale);
        assert_eq!(
            value(Field::Sound(SoundField::Style), &timbre("default")),
            soft,
            "{locale:?}"
        );
        assert_eq!(
            value(Field::Sound(SoundField::Style), &timbre("retro")),
            retro,
            "{locale:?}"
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn an_unknown_timbre_keeps_the_name_of_its_style_in_two_locales() {
    let styles = vec![StyleInfo {
        id: "mystery".to_owned(),
        name: "Mystery".to_owned(),
    }];
    for locale in [Locale::EnUs, Locale::PlPl] {
        set_locale(locale);
        assert_eq!(
            value_text(Field::Sound(SoundField::Style), &timbre("mystery"), &styles),
            "Mystery",
            "{locale:?}"
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_quick_options_sound_row_has_the_settings_name_in_every_locale() {
    for locale in Locale::ALL {
        set_locale(locale);
        assert_eq!(
            t("board.options.sound"),
            t("settings.row.master"),
            "{locale:?}"
        );
    }
    set_locale(Locale::EnUs);
}
