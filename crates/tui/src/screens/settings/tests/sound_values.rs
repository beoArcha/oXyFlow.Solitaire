use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, Step};
use super::super::tabs::Tab;
use super::{bare, changed, focus_in_tab, line_of, open_settings, row, value};
use crate::i18n::t;
use crate::settings::Settings;

#[test]
fn master_moves_in_fives_and_stays_between_0_and_100() {
    let at = |volume: u8| {
        let mut settings = Settings::default();
        settings.audio.master = volume;
        settings
    };
    assert_eq!(changed(Field::Master, &at(70), Step::Next).audio.master, 75);
    assert_eq!(
        changed(Field::Master, &at(70), Step::Previous).audio.master,
        65
    );
    assert_eq!(
        changed(Field::Master, &at(98), Step::Next).audio.master,
        100
    );
    assert_eq!(
        changed(Field::Master, &at(100), Step::Next).audio.master,
        100
    );
    assert_eq!(
        changed(Field::Master, &at(3), Step::Previous).audio.master,
        0
    );
    assert_eq!(
        changed(Field::Master, &at(0), Step::Previous).audio.master,
        0
    );
}

#[test]
fn channel_switches_toggle_independently() {
    let base = Settings::default();
    let game_off = changed(
        Field::ChannelEnabled(crate::audio::AudioChannel::Game),
        &base,
        Step::Next,
    );
    assert!(!game_off.audio.game.enabled);
    assert!(game_off.audio.win.enabled);
    assert!(game_off.audio.menu.enabled);
    let music_on = changed(
        Field::ChannelEnabled(crate::audio::AudioChannel::Music),
        &base,
        Step::Next,
    );
    assert!(music_on.audio.music.enabled);
    assert!(music_on.audio.game.enabled);
}

#[test]
fn values_name_the_theme_locale_and_volume() {
    let base = Settings::default();
    assert_eq!(value(Field::Language, &base), "English (US)");
    assert_eq!(value(Field::Theme, &base), "Dark");
    assert_eq!(value(Field::Master, &base), "70%");
    assert_eq!(
        value(
            Field::ChannelEnabled(crate::audio::AudioChannel::Game),
            &base
        ),
        "On"
    );
}

#[test]
fn unavailable_sound_rows_say_so_in_their_text() {
    let base = Settings::default();
    assert!(
        row(
            Field::ChannelEnabled(crate::audio::AudioChannel::Music),
            &base,
            false
        )
        .ends_with("(unavailable)")
    );
    assert!(
        !row(
            Field::ChannelEnabled(crate::audio::AudioChannel::Music),
            &base,
            true
        )
        .contains("unavailable")
    );
    assert!(!row(Field::Theme, &base, false).contains("unavailable"));
}

#[test]
fn volume_is_adjusted_with_the_arrows_and_clamped() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Popular, Field::Master);
    for _ in 0..14 {
        h.press(KeyCode::Left);
    }
    assert_eq!(h.app.settings().audio.master, 0);
    for _ in 0..25 {
        h.press(KeyCode::Right);
    }
    assert_eq!(h.app.settings().audio.master, 100);
    assert!(bare(&line_of(&mut h, "Master volume")).ends_with("[100]"));
}

#[test]
fn the_row_text_uses_the_line_format() {
    let base = Settings::default();
    assert!(row(Field::Master, &base, true).starts_with("Master volume "));
    assert!(row(Field::Master, &base, true).ends_with(" 70% [70]"));
    assert_eq!(t("settings.row.line"), "{label} {value}");
}
