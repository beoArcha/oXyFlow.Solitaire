use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField};
use super::super::tabs::Tab;
use super::dependent_rows::focused_field_of;
use super::{bare, focus_in_tab, line_of, open_settings, settings_menu_index, switch_to_tab};
use crate::audio::{MusicGenre, MusicPlace};
use crate::i18n::{Locale, set_locale, t};
use crate::layout::InterfaceSize;
use crate::settings::{CelebrationFamilies, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

fn open_music_enabled() -> Harness {
    let mut settings = Settings::default();
    settings.audio.music.enabled = true;
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    for _ in 0..settings_menu_index() {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Enter);
    h
}

#[test]
fn the_last_genre_cannot_be_switched_off_and_the_reason_line_says_why() {
    let mut h = open_music_enabled();
    for genre in [MusicGenre::Jazz, MusicGenre::Pop, MusicGenre::Electro] {
        focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::Genre(genre)));
        h.press(KeyCode::Enter);
    }
    assert!(!h.app.settings().audio.genres.jazz);
    assert!(!h.app.settings().audio.genres.pop);
    assert!(!h.app.settings().audio.genres.electro);
    assert!(h.app.settings().audio.genres.calm);

    focus_in_tab(
        &mut h,
        Tab::Sound,
        Field::Sound(SoundField::Genre(MusicGenre::Calm)),
    );
    h.storage.borrow_mut().settings = None;

    for key in [KeyCode::Enter, KeyCode::Left, KeyCode::Right] {
        h.press(key);
        assert!(h.app.settings().audio.genres.calm, "{key:?}");
        assert_eq!(h.storage.borrow().settings, None, "{key:?}");
        assert!(
            h.text().contains(t("settings.value.last_genre").as_ref()),
            "{key:?}"
        );
    }

    let (col, row) = h.find(&t(MusicGenre::Calm.label_key())).expect("calm row");
    h.click(col, row);
    assert!(h.app.settings().audio.genres.calm);
    assert_eq!(h.storage.borrow().settings, None);
    assert!(h.text().contains(t("settings.value.last_genre").as_ref()));

    let line = line_of(&mut h, &t(MusicGenre::Calm.label_key()));
    let left_col = u16::try_from(line.rfind('◄').expect("left arrow").min(line.len()))
        .ok()
        .and_then(|_| line.find('◄').map(|b| line[..b].chars().count()))
        .and_then(|c| u16::try_from(c).ok())
        .expect("left arrow col");
    h.click(left_col, row);
    assert!(h.app.settings().audio.genres.calm);
    assert!(h.text().contains(t("settings.value.last_genre").as_ref()));

    h.press(KeyCode::Down);
    assert!(!h.text().contains(t("settings.value.last_genre").as_ref()));
}

#[test]
fn the_win_celebration_row_cycles_by_keyboard_and_mouse() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::Celebration));
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Random"));

    h.press(KeyCode::Right);
    assert_eq!(
        h.app.settings().celebrations,
        CelebrationFamilies {
            drum_roll: true,
            trumpets: false,
        }
    );
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Drum roll"));

    h.press(KeyCode::Enter);
    assert_eq!(
        h.app.settings().celebrations,
        CelebrationFamilies {
            drum_roll: false,
            trumpets: true,
        }
    );
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Trumpets"));

    h.press(KeyCode::Left);
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Drum roll"));

    let (col, row) = h
        .find(&t("settings.row.win_celebration"))
        .expect("win celebration row");
    h.click(col, row);
    assert_eq!(
        h.app.settings().celebrations,
        CelebrationFamilies {
            drum_roll: false,
            trumpets: true,
        }
    );
    let line = line_of(&mut h, &t("settings.row.win_celebration"));
    let left_col = u16::try_from(line[..line.rfind('◄').expect("left arrow")].chars().count())
        .expect("left col");
    h.click(left_col, row);
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Drum roll"));
    h.click(col, row);
    h.click(col, row);
    assert_eq!(h.app.settings().celebrations, CelebrationFamilies::ALL);
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Random"));
}

#[test]
fn fades_on_win_toggles_by_keyboard_and_mouse_and_follows_music_dependency() {
    let mut h = open_settings();
    switch_to_tab(&mut h, Tab::Sound);
    let blocked_line = line_of(&mut h, &t("settings.row.fades_on_win"));
    assert!(blocked_line.contains("(On)"), "{blocked_line}");

    let (col, row) = h
        .find(&t("settings.row.fades_on_win"))
        .expect("fades on win row");
    h.click(col, row);
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::MUSIC))
    );
    assert!(h.app.settings().audio.fades_on_win);

    h.press(KeyCode::Enter);
    assert!(h.app.settings().audio.music.enabled);
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::FadesOnWin));
    assert!(bare(&line_of(&mut h, &t("settings.row.fades_on_win"))).ends_with("On"));

    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.fades_on_win);
    assert!(bare(&line_of(&mut h, &t("settings.row.fades_on_win"))).ends_with("Off"));

    h.press(KeyCode::Left);
    assert!(h.app.settings().audio.fades_on_win);

    h.click(col, row);
    assert!(!h.app.settings().audio.fades_on_win);
}

#[test]
fn sound_tab_fits_100_by_30_without_scrolling_in_all_nine_locales_and_sizes() {
    for locale in Locale::ALL {
        set_locale(locale);
        for size in InterfaceSize::ALL {
            for caps in [TRUE_COLOR, PLAIN] {
                let mut settings = Settings {
                    locale,
                    interface_size: size,
                    ..Settings::for_caps(&caps)
                };
                settings.audio.music.enabled = true;
                settings.audio.music_place = MusicPlace::Everywhere;
                let mut h = Harness::with(
                    MemoryStorage {
                        settings: Some(settings),
                        ..MemoryStorage::new()
                    },
                    caps,
                    100,
                    30,
                );
                for _ in 0..settings_menu_index() {
                    h.press(KeyCode::Down);
                }
                h.press(KeyCode::Enter);
                switch_to_tab(&mut h, Tab::Sound);
                for field in Tab::Sound.fields() {
                    let lines = h.lines();
                    assert!(lines.len() <= 30, "{locale:?} {size:?}");
                    assert!(
                        lines.iter().all(|l| l.chars().count() <= 100),
                        "{locale:?} {size:?} overflow"
                    );
                    let text = lines.join("\n");
                    assert!(!text.contains("(row "), "{locale:?} {size:?} scrolls");
                    assert!(
                        text.contains(&*t(field.label_key())),
                        "{locale:?} {size:?} missing {field:?}"
                    );
                    h.press(KeyCode::Down);
                }
            }
        }
    }
    set_locale(Locale::EnUs);
}
