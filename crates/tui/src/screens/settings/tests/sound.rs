use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use super::super::options::Field;
use super::super::sound_rows;
use super::super::tabs::Tab;
use super::{focus_in_tab, line_of, open_settings};
use crate::audio::{AudioChannel, MusicGenre, MusicPlace, SILENT};
use crate::i18n::t;
use crate::input::Input;
use crate::screens::Effect;
use crate::settings::{CelebrationFamily, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};

const SOUND_ROWS: [Field; 5] = [
    Field::Master,
    Field::Channel(AudioChannel::Music),
    Field::Channel(AudioChannel::Game),
    Field::Channel(AudioChannel::Win),
    Field::Channel(AudioChannel::Menu),
];

fn level(h: &Harness, field: Field) -> u8 {
    sound_rows::level(field, h.app.settings()).unwrap_or_default()
}

fn enabled(h: &Harness, field: Field) -> bool {
    sound_rows::channel_settings(field, h.app.settings()).is_some_and(|entry| entry.enabled)
}

fn replace_typed(h: &mut Harness, text: &str) {
    h.type_char('0');
    h.press(KeyCode::Backspace);
    for c in text.chars() {
        h.type_char(c);
    }
    h.press(KeyCode::Enter);
}

fn track(h: &mut Harness, field: Field) -> (u16, u16, u16) {
    let (_, row) = h
        .find(&format!("{} .", t(field.label_key())))
        .unwrap_or_default();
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
    assert_eq!(Tab::Sound.fields().len(), 15);
    for tab in [Tab::Cards, Tab::Screen, Tab::Gameplay] {
        assert!(
            tab.fields().iter().all(|field| !field.is_audio()),
            "{tab:?} owns an audio row"
        );
    }
    for field in SOUND_ROWS {
        assert!(Tab::Sound.fields().contains(&field));
    }
    for family in CelebrationFamily::ALL {
        assert!(Tab::Sound.fields().contains(&Field::Celebration(family)));
    }
}

#[test]
fn every_sound_row_steps_and_reaches_bounds_by_keyboard() {
    for field in SOUND_ROWS {
        let mut h = open_settings();
        focus_in_tab(&mut h, Tab::Sound, field);
        h.press(KeyCode::Home);
        assert!(enabled(&h, field), "{field:?}");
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
fn every_sound_row_supports_mouse_click_and_drag() {
    for field in SOUND_ROWS {
        let mut h = open_settings();
        h.resize(130, 40);
        focus_in_tab(&mut h, Tab::Sound, field);
        let (start, end, row) = track(&mut h, field);
        h.click(start, row);
        assert!(enabled(&h, field), "{field:?} click");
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
fn a_drag_on_a_channel_track_changes_its_level_and_music_children_keep_their_indent() {
    let field = Field::Channel(AudioChannel::Music);
    let mut h = open_settings();
    h.resize(130, 40);
    focus_in_tab(&mut h, Tab::Sound, field);
    h.press(KeyCode::Enter);
    focus_in_tab(&mut h, Tab::Sound, Field::MusicPlace);
    let place = line_of(&mut h, &t(Field::MusicPlace.label_key()));
    assert!(
        place.trim_start().starts_with("►   "),
        "two-column indent missing: {place}"
    );
    focus_in_tab(&mut h, Tab::Sound, field);
    let (start, end, row) = track(&mut h, field);
    h.click(start, row);
    assert!(enabled(&h, field), "click");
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

#[test]
fn left_and_right_on_an_off_row_switch_on_at_remembered_level() {
    let mut h = open_settings();
    h.app.apply(Effect::Apply(sound_off()));
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    assert_eq!(level(&h, Field::Master), 70);
    h.press(KeyCode::Right);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
    h.press(KeyCode::Left);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
}

#[test]
fn a_click_or_drag_on_the_track_switches_on_including_at_zero() {
    let mut h = open_settings();
    h.resize(130, 40);
    h.app.apply(Effect::Apply(sound_off()));
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    let (start, end, row) = track(&mut h, Field::Master);
    drag(&mut h, MouseEventKind::Down(MouseButton::Left), start, row);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, SILENT);
    drag(&mut h, MouseEventKind::Drag(MouseButton::Left), end, row);
    drag(&mut h, MouseEventKind::Up(MouseButton::Left), end, row);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 100);
}

#[test]
fn typing_a_level_switches_on_also_for_zero() {
    let mut h = open_settings();
    h.app.apply(Effect::Apply(sound_off()));
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    replace_typed(&mut h, "0");
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, SILENT);
    h.press(KeyCode::Char(' '));
    assert!(!h.app.settings().audio.enabled);
    replace_typed(&mut h, "40");
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 40);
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
fn clicking_another_row_cancels_the_typed_field() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Master);
    let (pct_col, pct_row) = h.find("70%").expect("percentage");
    h.click(pct_col, pct_row);
    assert!(h.text().contains("[70_]"));
    let music = Field::Channel(AudioChannel::Music);
    let (column, row) = h.find(&t(music.label_key())).unwrap_or_default();
    h.click(column, row);
    assert!(!h.text().contains("[70_]"));
    assert!(h.app.settings().audio.music.enabled);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().audio.master, 70);
    assert_eq!(level(&h, Field::Channel(AudioChannel::Music)), 95);
}

#[test]
fn the_last_celebration_family_cannot_be_switched_off() {
    let mut h = open_settings();
    for family in [
        CelebrationFamily::DrumRoll,
        CelebrationFamily::Trumpets,
        CelebrationFamily::Fireworks,
    ] {
        focus_in_tab(&mut h, Tab::Sound, Field::Celebration(family));
        h.press(KeyCode::Enter);
    }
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
    focus_in_tab(&mut h, Tab::Sound, Field::Channel(AudioChannel::Music));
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
