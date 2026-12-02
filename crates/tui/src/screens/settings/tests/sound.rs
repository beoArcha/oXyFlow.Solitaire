use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use super::super::options::Field;
use super::super::sound_rows;
use super::super::tabs::Tab;
use super::{bare, focus_in_tab, line_of, open_settings};
use crate::audio::{AudioChannel, MusicGenre, MusicPlace, SILENT};
use crate::i18n::t;
use crate::input::Input;
use crate::screens::Effect;
use crate::settings::{CelebrationFamily, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};

const SLIDERS: [Field; 5] = [
    Field::Master,
    Field::ChannelLevel(AudioChannel::Music),
    Field::ChannelLevel(AudioChannel::Game),
    Field::ChannelLevel(AudioChannel::Win),
    Field::ChannelLevel(AudioChannel::Menu),
];

fn level(h: &Harness, field: Field) -> u8 {
    sound_rows::level(field, h.app.settings()).unwrap_or_default()
}

fn replace_typed(h: &mut Harness, text: &str) {
    h.press(KeyCode::Enter);
    for _ in 0..8 {
        h.press(KeyCode::Backspace);
    }
    for c in text.chars() {
        h.type_char(c);
    }
    h.press(KeyCode::Enter);
}

fn track(h: &mut Harness, field: Field) -> (u16, u16, u16) {
    let (_, row) = h.find(&t(field.label_key())).unwrap_or_default();
    let lines = h.lines();
    let line = lines
        .get(usize::from(row))
        .map(String::as_str)
        .unwrap_or_default();
    let start = line.find('[').unwrap_or_default();
    let end = line[start + 1..]
        .find(']')
        .map_or(start + 1, |at| start + 1 + at);
    let first = line[..start].chars().count() + 1;
    let last = first + line[start + 1..end].chars().count();
    let first = u16::try_from(first).unwrap_or_default();
    let last = u16::try_from(last).unwrap_or_default();
    (first, last.saturating_sub(1), row)
}

fn drag(h: &mut Harness, kind: MouseEventKind, column: u16, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

#[test]
fn sound_owns_every_audio_row_and_the_other_canonical_tabs_own_none() {
    assert_eq!(Tab::Sound.fields().len(), 19);
    for tab in [Tab::Cards, Tab::Screen, Tab::Gameplay] {
        assert!(
            tab.fields().iter().all(|field| !field.is_audio()),
            "{tab:?} owns an audio row"
        );
    }
    for field in SLIDERS {
        assert!(Tab::Sound.fields().contains(&field));
    }
    for family in CelebrationFamily::ALL {
        assert!(Tab::Sound.fields().contains(&Field::Celebration(family)));
    }
}

#[test]
fn every_slider_steps_and_reaches_bounds_by_keyboard() {
    for field in SLIDERS {
        let mut h = open_settings();
        focus_in_tab(&mut h, Tab::Sound, field);
        h.press(KeyCode::Home);
        assert_eq!(level(&h, field), 0, "{field:?}");
        h.press(KeyCode::Right);
        assert_eq!(level(&h, field), 5, "{field:?}");
        h.press(KeyCode::End);
        assert_eq!(level(&h, field), 100, "{field:?}");
        h.press(KeyCode::Left);
        assert_eq!(level(&h, field), 95, "{field:?}");
        assert_eq!(
            h.storage
                .borrow()
                .settings
                .as_ref()
                .map(|s| sound_rows::level(field, s)),
            Some(Some(95))
        );
    }
}

#[test]
fn every_slider_supports_mouse_click_and_drag() {
    for field in SLIDERS {
        let mut h = open_settings();
        h.resize(130, 40);
        focus_in_tab(&mut h, Tab::Sound, field);
        let (start, end, row) = track(&mut h, field);
        h.click(start, row);
        assert_eq!(level(&h, field), 0, "{field:?} click");
        let _ = h.lines();
        drag(&mut h, MouseEventKind::Drag(MouseButton::Left), end, row);
        drag(&mut h, MouseEventKind::Up(MouseButton::Left), end, row);
        assert_eq!(level(&h, field), 100, "{field:?} drag");
        assert_eq!(
            h.storage
                .borrow()
                .settings
                .as_ref()
                .map(|s| sound_rows::level(field, s)),
            Some(Some(100))
        );
    }
}

#[test]
fn a_drag_on_an_indented_slider_track_changes_that_level() {
    let field = Field::ChannelLevel(AudioChannel::Music);
    let mut h = open_settings();
    h.resize(130, 40);
    focus_in_tab(&mut h, Tab::Sound, field);
    let lines = h.lines();
    let focused = lines
        .iter()
        .find(|line| line.trim_start().starts_with("► ") && line.contains("Music level"))
        .expect("focused indented slider row");
    assert!(
        focused.trim_start().starts_with("►   "),
        "two-column indent missing: {focused}"
    );
    let (start, end, row) = track(&mut h, field);
    h.click(start, row);
    assert_eq!(level(&h, field), 0, "click");
    drag(&mut h, MouseEventKind::Drag(MouseButton::Left), end, row);
    drag(&mut h, MouseEventKind::Up(MouseButton::Left), end, row);
    assert_eq!(level(&h, field), 100, "drag");
}

fn sound_off() -> Settings {
    let mut settings = Settings::default();
    settings.audio.enabled = false;
    settings
}

fn saved_settings(h: &Harness) -> Option<Settings> {
    h.storage.borrow().settings.clone()
}

#[test]
fn a_slider_step_above_zero_switches_the_sound_on() {
    let mut h = open_settings();
    h.app.apply(Effect::Apply(sound_off()));
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    assert_eq!(level(&h, Field::Master), SILENT);
    h.press(KeyCode::Right);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 5);
    assert!(saved_settings(&h).is_some_and(|settings| settings.audio.enabled));
}

#[test]
fn a_slider_drag_above_zero_switches_the_sound_on() {
    let mut h = open_settings();
    h.resize(130, 40);
    h.app.apply(Effect::Apply(sound_off()));
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    let (start, end, row) = track(&mut h, Field::Master);
    drag(&mut h, MouseEventKind::Down(MouseButton::Left), start, row);
    assert!(!h.app.settings().audio.enabled);
    drag(&mut h, MouseEventKind::Drag(MouseButton::Left), end, row);
    drag(&mut h, MouseEventKind::Up(MouseButton::Left), end, row);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 100);
    assert!(saved_settings(&h).is_some_and(|settings| settings.audio.enabled));
}

#[test]
fn a_typed_level_above_zero_switches_the_sound_on_and_zero_keeps_the_switch_off() {
    let mut h = open_settings();
    h.app.apply(Effect::Apply(sound_off()));
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    replace_typed(&mut h, "0");
    assert!(!h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, SILENT);
    replace_typed(&mut h, "40");
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 40);
}

#[test]
fn the_master_row_reads_zero_while_the_sound_is_off() {
    let mut h = open_settings();
    h.app.apply(Effect::Apply(sound_off()));
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    let line = line_of(&mut h, &t(Field::Master.label_key()));
    assert!(bare(&line).ends_with(" 0% [0]"), "{line}");
}

#[test]
fn typed_values_apply_exactly_and_invalid_input_is_visible_and_cancellable() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    for (text, expected) in [("0", 0), ("100", 100), ("37", 37)] {
        replace_typed(&mut h, text);
        assert_eq!(h.app.settings().audio.master, expected);
    }
    replace_typed(&mut h, "101");
    assert_eq!(h.app.settings().audio.master, 37);
    assert!(
        h.text()
            .contains(t("settings.value.invalid_level").as_ref())
    );
    h.press(KeyCode::Esc);
    assert!(
        !h.text()
            .contains(t("settings.value.invalid_level").as_ref())
    );
    assert_eq!(h.app.settings().audio.master, 37);

    replace_typed(&mut h, "abc");
    assert_eq!(h.app.settings().audio.master, 37);
    assert!(
        h.text()
            .contains(t("settings.value.invalid_level").as_ref())
    );
    h.press(KeyCode::Esc);
    assert_eq!(h.app.settings().audio.master, 37);
}

#[test]
fn clicking_a_slider_row_opens_its_typed_field() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    let (column, row) = h.find(&t(Field::Master.label_key())).unwrap_or_default();
    h.click(column, row);
    assert!(h.text().contains("[70_]"));
    h.press(KeyCode::Esc);
    assert!(!h.text().contains("[70_]"));
}

#[test]
fn clicking_another_row_cancels_the_typed_field() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    h.press(KeyCode::Enter);
    assert!(h.text().contains("[70_]"));
    let music = Field::ChannelEnabled(AudioChannel::Music);
    let (column, row) = h.find(&t(music.label_key())).unwrap_or_default();
    h.click(column, row);
    assert!(!h.text().contains("[70_]"));
    h.press(KeyCode::Down);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().audio.master, 70);
    assert_eq!(level(&h, Field::ChannelLevel(AudioChannel::Music)), 95);
}

#[test]
fn the_last_celebration_family_cannot_be_switched_off() {
    let mut h = open_settings();
    focus_in_tab(
        &mut h,
        Tab::Sound,
        Field::Celebration(CelebrationFamily::DrumRoll),
    );
    h.press(KeyCode::Enter);
    focus_in_tab(
        &mut h,
        Tab::Sound,
        Field::Celebration(CelebrationFamily::Trumpets),
    );
    h.press(KeyCode::Enter);
    focus_in_tab(
        &mut h,
        Tab::Sound,
        Field::Celebration(CelebrationFamily::Fireworks),
    );
    h.press(KeyCode::Enter);
    assert!(h.app.settings().celebrations.fireworks);
    let (column, row) = h.find(&t("settings.row.fireworks")).unwrap_or_default();
    h.click(column, row);
    assert!(h.app.settings().celebrations.fireworks);
}

#[test]
fn sound_settings_persist_into_a_new_app_instance() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    replace_typed(&mut h, "37");
    focus_in_tab(
        &mut h,
        Tab::Sound,
        Field::ChannelEnabled(AudioChannel::Music),
    );
    h.press(KeyCode::Enter);
    focus_in_tab(&mut h, Tab::Sound, Field::Genre(MusicGenre::Jazz));
    h.press(KeyCode::Enter);
    focus_in_tab(&mut h, Tab::Sound, Field::MusicPlace);
    h.press(KeyCode::Enter);

    let saved = MemoryStorage {
        settings: h.storage.borrow().settings.clone(),
        ..MemoryStorage::new()
    };
    let restarted = Harness::with(saved, TRUE_COLOR, 120, 40);
    let settings = restarted.app.settings();
    assert_eq!(settings.audio.master, 37);
    assert!(settings.audio.music.enabled);
    assert!(!settings.audio.genres.jazz);
    assert_eq!(settings.audio.music_place, MusicPlace::Everywhere);
}
