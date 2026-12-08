use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::super::options::{Field, SoundField};
use super::super::tabs::Tab;
use super::{bare, focus_in_tab, line_of, open_settings, settings_menu_index};
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

fn send_mouse(h: &mut Harness, kind: MouseEventKind, column: u16, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

fn track_start(h: &mut Harness, field: Field) -> (u16, u16) {
    let (_, row) = h
        .find(&format!("{} .", t(field.label_key())))
        .unwrap_or_default();
    let lines = h.lines();
    let line = lines
        .get(usize::from(row))
        .map(String::as_str)
        .unwrap_or_default();
    let start = line.find('[').unwrap_or_default();
    let column = u16::try_from(line[..start].chars().count() + 1).unwrap_or_default();
    (column, row)
}

#[test]
fn off_row_keeps_remembered_level_and_shows_light_track_in_unicode_and_ascii() {
    let mut settings = Settings::default();
    settings.audio.enabled = false;
    settings.audio.master = 70;
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    for _ in 0..settings_menu_index() {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Enter);
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
    let line = line_of(&mut h, &format!("{} .", t(Field::Sound(SoundField::MASTER).label_key())));
    assert!(line.contains("Off  [░░░░░░░░░░░░░░░░░░░░░]  70%"), "{line}");
    assert!(!line.contains("[70]"), "{line}");

    let mut ascii_settings = Settings::for_caps(&PLAIN);
    ascii_settings.audio.enabled = false;
    ascii_settings.audio.master = 70;
    let ascii_storage = MemoryStorage {
        settings: Some(ascii_settings),
        ..MemoryStorage::new()
    };
    let mut ascii = Harness::with(ascii_storage, PLAIN, 120, 40);
    for _ in 0..settings_menu_index() {
        ascii.press(KeyCode::Down);
    }
    ascii.press(KeyCode::Enter);
    focus_in_tab(&mut ascii, Tab::Sound, Field::Sound(SoundField::MASTER));
    let ascii_line = line_of(&mut ascii, &format!("{} .", t(Field::Sound(SoundField::MASTER).label_key())));
    assert!(
        ascii_line.contains("Off  [:::::::::::::::::::::]  70%"),
        "{ascii_line}"
    );
    assert!(ascii_line.is_ascii(), "{ascii_line}");
}

#[test]
fn label_word_and_percentage_clicks_have_distinct_actions_for_on_and_off() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));

    let (label_col, row) = h
        .find(&format!("{} .", t(Field::Sound(SoundField::MASTER).label_key())))
        .expect("label");
    h.click(label_col, row);
    assert!(!h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);

    let line = line_of(&mut h, &format!("{} .", t(Field::Sound(SoundField::MASTER).label_key())));
    let off = line.find("Off").expect("Off word");
    let word_col = u16::try_from(line[..off].chars().count()).unwrap_or_default();
    h.click(word_col, row);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);

    let (pct_col, pct_row) = h.find("70%").expect("percentage");
    h.click(pct_col, pct_row);
    assert!(h.text().contains("[70_]"));
    h.press(KeyCode::Esc);
    assert!(!h.text().contains("[70_]"));

    h.press(KeyCode::Char(' '));
    assert!(!h.app.settings().audio.enabled);
    h.click(pct_col, pct_row);
    assert!(h.text().contains("[70_]"));
    h.press(KeyCode::Enter);
    assert!(h.app.settings().audio.enabled);
    assert_eq!(h.app.settings().audio.master, 70);
}

#[test]
fn digits_open_typed_field_on_sound_rows_in_place_of_percentage() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Popular, Field::Sound(SoundField::MUSIC));
    h.type_char('4');
    let line = line_of(&mut h, &t(Field::Sound(SoundField::MUSIC).label_key()));
    assert!(line.contains("[░░░░░░░░░░░░░░░░░░░░░] [4_]"), "{line}");
    h.type_char('5');
    h.press(KeyCode::Enter);
    assert!(h.app.settings().audio.music.enabled);
    assert_eq!(h.app.settings().audio.music.level, 45);
}

#[test]
fn unchanged_inputs_and_same_step_drags_write_nothing() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
    h.press(KeyCode::Home);
    assert_eq!(h.app.settings().audio.master, 0);

    h.storage.borrow_mut().settings = None;
    h.press(KeyCode::Home);
    h.press(KeyCode::Left);
    assert_eq!(h.storage.borrow().settings, None);

    let (start, row) = track_start(&mut h, Field::Sound(SoundField::MASTER));
    send_mouse(&mut h, MouseEventKind::Down(MouseButton::Left), start, row);
    assert_eq!(h.storage.borrow().settings, None);
    send_mouse(&mut h, MouseEventKind::Drag(MouseButton::Left), start, row);
    assert_eq!(h.storage.borrow().settings, None);

    send_mouse(
        &mut h,
        MouseEventKind::Drag(MouseButton::Left),
        start + 1,
        row,
    );
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.audio.master),
        Some(5)
    );

    h.storage.borrow_mut().settings = None;
    send_mouse(
        &mut h,
        MouseEventKind::Drag(MouseButton::Left),
        start + 1,
        row,
    );
    send_mouse(
        &mut h,
        MouseEventKind::Up(MouseButton::Left),
        start + 1,
        row,
    );
    assert_eq!(h.storage.borrow().settings, None);
}

#[test]
fn popular_and_sound_rows_fit_100_by_30_in_every_locale() {
    for locale in Locale::ALL {
        set_locale(locale);
        let mut h = open_settings();
        h.resize(100, 30);
        focus_in_tab(&mut h, Tab::Popular, Field::Sound(SoundField::MASTER));
        let popular_master = bare(&line_of(
            &mut h,
            &format!("{} .", t(Field::Sound(SoundField::MASTER).label_key())),
        ))
        .to_owned();
        assert!(
            popular_master.ends_with("70%"),
            "{locale:?}: {popular_master}"
        );
        focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::MASTER));
        let sound_master = bare(&line_of(
            &mut h,
            &format!("{} .", t(Field::Sound(SoundField::MASTER).label_key())),
        ))
        .to_owned();
        assert!(sound_master.ends_with("70%"), "{locale:?}: {sound_master}");
    }
    set_locale(Locale::EnUs);
}

#[test]
fn sound_row_widget_handles_off_steps_and_unchanged_keys() {
    use crate::action::Action;
    use crate::audio::ChannelSettings;
    use crate::widgets::sound_row::{KeyOutcome, handle_key};

    let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
    let off = ChannelSettings {
        enabled: false,
        level: 35,
    };
    let (on_35, zero) = (
        ChannelSettings {
            enabled: true,
            level: 35,
        },
        ChannelSettings {
            enabled: true,
            level: 0,
        },
    );
    for (code, action, current, expected) in [
        (
            KeyCode::Left,
            Some(Action::Left),
            off,
            KeyOutcome::Changed(on_35),
        ),
        (
            KeyCode::Right,
            Some(Action::Right),
            off,
            KeyOutcome::Changed(on_35),
        ),
        (KeyCode::Home, None, off, KeyOutcome::Changed(zero)),
        (KeyCode::Home, None, zero, KeyOutcome::Consumed),
        (
            KeyCode::Left,
            Some(Action::Left),
            zero,
            KeyOutcome::Consumed,
        ),
    ] {
        assert_eq!(handle_key(&key(code), action, current, false), expected);
    }
}
