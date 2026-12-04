//! The Waste key (`e`) row in Gameplay and Quick options: placement, keyboard and mouse
//! stepping, blocking under Quick move, focus repair, and 100 x 30 fit across all 9 locales (O-117).

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::dependent_rows::{focused_field_of, open_with};
use super::{bare, focus_in_tab, line_of, open_settings, switch_to_tab};
use crate::app::{Modal, Screen};
use crate::i18n::{Locale, set_locale, t};
use crate::screens::Effect;
use crate::settings::{Aid, Settings, WasteKey};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

#[test]
fn waste_key_sits_directly_under_quick_move_and_steps_in_gameplay_by_key_and_mouse() {
    let gameplay = Tab::Gameplay.fields();
    let qm = gameplay
        .iter()
        .position(|f| *f == Field::QuickMove)
        .expect("QuickMove in Gameplay");
    assert_eq!(gameplay.get(qm + 1), Some(&Field::WasteKey));

    let mut h = open_settings();
    h.resize(130, 40);
    focus_in_tab(&mut h, Tab::Gameplay, Field::WasteKey);
    assert_eq!(h.app.settings().waste_key, WasteKey::Automatic);

    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().waste_key, WasteKey::SemiAutomatic);
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.waste_key),
        Some(WasteKey::SemiAutomatic)
    );

    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().waste_key, WasteKey::Off);

    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().waste_key, WasteKey::SemiAutomatic);

    let (col, row) = h
        .find(&t(Field::WasteKey.label_key()))
        .expect("waste key row");
    h.click(col + 1, row);
    assert_eq!(h.app.settings().waste_key, WasteKey::Automatic);
}

#[test]
fn waste_key_is_blocked_when_quick_move_is_off_in_settings_and_quick_options() {
    let settings = Settings {
        quick_move: false,
        waste_key: WasteKey::SemiAutomatic,
        ..Settings::default()
    };
    let mut h = open_with(settings.clone());
    h.resize(130, 40);
    switch_to_tab(&mut h, Tab::Gameplay);
    let line = line_of(&mut h, &t(Field::WasteKey.label_key()));
    assert!(
        bare(&line).ends_with(&format!("({})", t(WasteKey::SemiAutomatic.label_key()))),
        "{line}"
    );

    focus_in_tab(&mut h, Tab::Gameplay, Field::QuickMove);
    h.press(KeyCode::Down);
    assert_eq!(
        focused_field_of(&mut h, Tab::Gameplay),
        Some(Field::KlondikePasses)
    );

    let (col, row) = h
        .find(&t(Field::WasteKey.label_key()))
        .expect("waste key row");
    h.click(col + 1, row);
    assert_eq!(
        focused_field_of(&mut h, Tab::Gameplay),
        Some(Field::QuickMove)
    );
    assert_eq!(h.app.settings().waste_key, WasteKey::SemiAutomatic);

    let mut game = Harness::with(
        MemoryStorage {
            settings: Some(settings),
            ..MemoryStorage::default()
        },
        TRUE_COLOR,
        100,
        30,
    );
    game.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    game.type_char('o');
    assert!(matches!(game.app.modal(), Some(Modal::Quick(_))));
    let quick_text = game.text();
    let expected_paren = format!("({})", t(WasteKey::SemiAutomatic.label_key()));
    assert!(quick_text.contains(&expected_paren), "{quick_text}");

    let (qcol, qrow) = game
        .find(&t(Aid::WasteKey.label_key()))
        .expect("waste key in quick options");
    game.click(qcol + 1, qrow);
    assert_eq!(game.app.settings().waste_key, WasteKey::SemiAutomatic);
    let quick_focus = match game.app.modal() {
        Some(Modal::Quick(s)) => Some(s.focus),
        _ => None,
    };
    assert_eq!(quick_focus, Some(2 + 5));
}

#[test]
fn quick_options_waste_key_steps_by_keyboard_and_repairs_settings_focus_when_quick_move_turns_off()
{
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Gameplay, Field::WasteKey);
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);

    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    h.type_char('o');
    for _ in 0..(2 + 6) {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().waste_key, WasteKey::SemiAutomatic);
    h.press(KeyCode::Up);
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().quick_move);
    assert_eq!(h.app.settings().waste_key, WasteKey::SemiAutomatic);

    h.press(KeyCode::Esc);
    h.press(KeyCode::Esc);
    let (scol, srow) = h.find(&t("common.menu.settings")).expect("settings");
    h.click(scol, srow);
    assert_eq!(h.app.screen(), Screen::Settings);
    switch_to_tab(&mut h, Tab::Gameplay);
    assert_eq!(
        focused_field_of(&mut h, Tab::Gameplay),
        Some(Field::QuickMove)
    );
}

#[test]
fn every_locale_fits_quick_options_and_gameplay_at_100x30_for_all_waste_key_modes() {
    for locale in Locale::offered() {
        for mode in WasteKey::ALL {
            for quick_move in [true, false] {
                let settings = Settings {
                    locale,
                    quick_move,
                    waste_key: mode,
                    ..Settings::for_caps(&PLAIN)
                };
                let mut h = Harness::with(
                    MemoryStorage {
                        settings: Some(settings),
                        ..MemoryStorage::default()
                    },
                    PLAIN,
                    100,
                    30,
                );
                h.app.apply(Effect::Start {
                    variant: KLONDIKE,
                    seed: Some(5),
                    undo_allowed: true,
                });
                h.type_char('o');
                let lines = h.lines();
                assert_eq!(lines.len(), 30);
                assert!(
                    lines.iter().all(|l| l.chars().count() <= 100),
                    "{locale:?} {mode:?} quick={quick_move}"
                );
                let text = lines.join("\n");
                assert!(text.contains(&*t(Aid::WasteKey.label_key())), "{locale:?}");
                assert!(text.contains(&*t(mode.label_key())), "{locale:?} {mode:?}");
            }
        }
    }
    set_locale(Locale::EnUs);
}
