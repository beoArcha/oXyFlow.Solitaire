use super::*;

const ICON_FORMS: [&str; 4] = ["[♪]", "[■]", "[p]", "[#]"];

fn icon_cell(h: &mut Harness, field: Field) -> (u16, u16) {
    let label = format!("{} .", t(field.label_key()));
    let lines = h.lines();
    let (row, line) = lines
        .iter()
        .enumerate()
        .find(|(_, line)| line.contains(&label))
        .unwrap_or_else(|| panic!("{label} is not drawn"));
    let at = ICON_FORMS
        .iter()
        .find_map(|icon| line.find(icon))
        .unwrap_or_else(|| panic!("no listen icon on {label:?}: {line:?}"));
    let column = crate::text::width(&line[..at]);
    (
        u16::try_from(column).unwrap_or_default() + 1,
        u16::try_from(row).unwrap_or_default(),
    )
}

fn click_icon(h: &mut Harness, field: Field) {
    let (column, row) = icon_cell(h, field);
    h.click(column, row);
}

fn line_of(h: &mut Harness, field: Field) -> String {
    let label = format!("{} .", t(field.label_key()));
    h.lines()
        .into_iter()
        .find(|line| line.contains(&label))
        .unwrap_or_default()
}

fn is_focused(line: &str) -> bool {
    let trimmed = line.trim_start();
    let trimmed = trimmed
        .strip_prefix("• ")
        .or_else(|| trimmed.strip_prefix("* "))
        .unwrap_or(trimmed);
    trimmed.starts_with("► ") || trimmed.starts_with("> ")
}

#[test]
fn a_click_on_the_icon_focuses_the_row_and_plays_and_a_second_click_stops() {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    click_icon(&mut h, Field::Sound(SoundField::MUSIC));
    assert!(spy.borrow().playing.is_some());
    assert!(is_focused(&line_of(
        &mut h,
        Field::Sound(SoundField::MUSIC)
    )));
    assert!(line_of(&mut h, Field::Sound(SoundField::MUSIC)).contains("[■]"));
    click_icon(&mut h, Field::Sound(SoundField::MUSIC));
    assert_eq!(spy.borrow().playing, None);
    assert!(line_of(&mut h, Field::Sound(SoundField::MUSIC)).contains("[♪]"));
}

#[test]
fn p_starts_and_stops_and_the_icon_follows() {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    let music = Field::Sound(SoundField::MUSIC);
    assert!(line_of(&mut h, music).contains("[♪]"));
    focus(&mut h, music);
    press_listen(&mut h);
    assert!(spy.borrow().playing.is_some());
    assert!(line_of(&mut h, music).contains("[■]"));
    press_listen(&mut h);
    assert_eq!(spy.borrow().playing, None);
    assert!(line_of(&mut h, music).contains("[♪]"));
}

#[test]
fn the_end_of_the_sample_returns_the_icon_without_any_input() {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    let music = Field::Sound(SoundField::MUSIC);
    focus(&mut h, music);
    press_listen(&mut h);
    assert!(line_of(&mut h, music).contains("[■]"));
    spy.borrow_mut().playing = None;
    h.send(Input::Tick);
    assert_eq!(h.app.sample, None);
    assert!(line_of(&mut h, music).contains("[♪]"));
}

#[test]
fn a_click_on_another_rows_icon_stops_the_old_sample_and_starts_the_new_one() {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    let music = Field::Sound(SoundField::MUSIC);
    let style = Field::Sound(SoundField::Style);
    focus(&mut h, music);
    press_listen(&mut h);
    let before = spy.borrow().started.len();
    click_icon(&mut h, style);
    assert_eq!(spy.borrow().playing, Some(SoundSample::Overall));
    assert_eq!(spy.borrow().started.len(), before + 1);
    assert_eq!(spy.borrow().stopped, 1);
    assert!(is_focused(&line_of(&mut h, style)));
    assert!(line_of(&mut h, style).contains("[■]"));
    assert!(line_of(&mut h, music).contains("[♪]"));
}

#[test]
fn a_click_on_the_icon_changes_no_value_including_on_a_slider_row() {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    for field in [
        Field::Sound(SoundField::Style),
        Field::Sound(SoundField::MUSIC),
        Field::Sound(SoundField::Genre(MusicGenre::Jazz)),
        Field::Sound(SoundField::Celebration),
    ] {
        let before = h.app.settings().clone();
        h.storage.borrow_mut().settings = None;
        click_icon(&mut h, field);
        assert!(spy.borrow().playing.is_some(), "{field:?}");
        assert_eq!(h.app.settings(), &before, "{field:?}");
        assert_eq!(h.storage.borrow().settings, None, "{field:?}");
        click_icon(&mut h, field);
        assert_eq!(h.app.settings(), &before, "{field:?}");
    }
}

#[test]
fn only_the_nine_button_rows_have_an_icon_and_an_off_row_keeps_its_icon() {
    let mut settings = music_on();
    settings.audio.genres.jazz = false;
    let (mut h, _) = open_sound_tab(settings, AudioStatus::Ready);
    assert_eq!(h.text().matches("[♪]").count(), 9);
    assert!(line_of(&mut h, Field::Sound(SoundField::Genre(MusicGenre::Jazz))).contains("[♪]"));
    for field in [
        Field::Sound(SoundField::MASTER),
        Field::Sound(SoundField::MusicPlace),
        Field::Sound(SoundField::Slider(SoundSlider::Channel(
            AudioChannel::Effects,
        ))),
        Field::Sound(SoundField::Slider(SoundSlider::Channel(
            AudioChannel::WinMusic,
        ))),
        Field::Sound(SoundField::Slider(SoundSlider::MenuEffects)),
    ] {
        let line = line_of(&mut h, field);
        for icon in ICON_FORMS {
            assert!(!line.contains(icon), "{field:?} {icon} in {line}");
        }
    }
}

#[test]
fn a_click_on_the_empty_end_of_a_row_without_a_button_changes_nothing() {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    let (column, _) = icon_cell(&mut h, Field::Sound(SoundField::MUSIC));
    let label = format!("{} .", t(Field::Sound(SoundField::MASTER).label_key()));
    let (_, row) = h
        .find(&label)
        .unwrap_or_else(|| panic!("{label} is not drawn"));
    let before = h.app.settings().clone();
    let focus_before = h.app.screens.settings.focus_place();
    h.click(column, row);
    assert_eq!(h.app.settings(), &before);
    assert_eq!(h.app.screens.settings.focus_place(), focus_before);
    assert_eq!(spy.borrow().started, []);
}

#[test]
fn a_level_back_above_zero_brings_the_icon_back_without_playing() {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    let music = Field::Sound(SoundField::MUSIC);
    focus(&mut h, music);
    h.type_char('0');
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.game_music.level, 0);
    assert!(!line_of(&mut h, music).contains("[♪]"));
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().audio.game_music.level, 5);
    assert!(line_of(&mut h, music).contains("[♪]"));
    assert_eq!(spy.borrow().started, []);
    assert_eq!(spy.borrow().playing, None);
}

#[test]
fn a_zero_master_level_hides_every_icon() {
    let mut settings = music_on();
    settings.audio.master = 0;
    let (mut h, _) = open_sound_tab(settings, AudioStatus::Ready);
    let text = h.text();
    for icon in ICON_FORMS {
        assert!(!text.contains(icon), "{icon} in:\n{text}");
    }
    assert!(text.contains(&*t("settings.audio.level_zero")));
}

#[test]
fn ascii_forms_replace_the_unicode_ones() {
    let mut settings = music_on();
    settings.glyph_mode = crate::settings::GlyphMode::Ascii;
    let (mut h, spy) = open_sound_tab(settings, AudioStatus::Ready);
    let music = Field::Sound(SoundField::MUSIC);
    let text = h.text();
    assert!(text.contains("[p]"), "{text}");
    assert!(!text.contains("[♪]"), "{text}");
    focus(&mut h, music);
    press_listen(&mut h);
    assert!(spy.borrow().playing.is_some());
    let line = line_of(&mut h, music);
    assert!(line.contains("[#]"), "{line}");
    assert!(line.is_ascii(), "{line}");
}

#[test]
fn there_is_no_icon_with_sound_off_without_a_device_or_without_a_build() {
    let mut off = music_on();
    off.audio.enabled = false;
    for (settings, status) in [
        (off, AudioStatus::Ready),
        (music_on(), AudioStatus::NoDevice),
        (music_on(), AudioStatus::NotBuilt),
    ] {
        let (mut h, _) = open_sound_tab(settings, status);
        let text = h.text();
        for icon in ICON_FORMS {
            assert!(!text.contains(icon), "{icon} in:\n{text}");
        }
    }
}

#[test]
fn the_icon_column_moves_no_row_at_100_by_30_in_every_locale() {
    for locale in Locale::ALL {
        let mut on = music_on();
        on.locale = locale;
        let (mut h, _) = open_sound_tab(on.clone(), AudioStatus::Ready);
        let label = format!("{} .", t(Field::Sound(SoundField::MASTER).label_key()));
        let shown = h.find(&label).expect("master row");
        let mut silent = on;
        silent.audio.enabled = false;
        let (mut h, _) = open_sound_tab(silent, AudioStatus::Ready);
        let hidden = h.find(&label).expect("master row");
        assert_eq!(shown, hidden, "{locale:?}");
    }
    set_locale(Locale::EnUs);
}
