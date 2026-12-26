//! The Waste key (`e`) row in Gameplay and Quick options: placement, keyboard and mouse
//! stepping, blocking under Quick move, focus repair, and 100 x 30 fit across all 9 locales (O-117).

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::dependent_rows::{focused_field_of, open_with};
use super::{bare, focus_in_tab, line_of, open_settings, switch_to_tab};
use crate::Modal;
use crate::action::Screen;
use crate::i18n::{Locale, set_locale, t};
use crate::screens::Effect;
use crate::settings::{Aid, Settings, WasteKey};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

fn check_waste_key_fit(
    h: &mut Harness,
    game: &mut Harness,
    locale: Locale,
    mode: WasteKey,
    quick_move: bool,
) {
    set_locale(locale);
    let updated = Settings {
        locale,
        quick_move,
        waste_key: mode,
        ..Settings::for_caps(&PLAIN)
    };
    h.app.apply(Effect::Apply(updated.clone()));
    focus_in_tab(
        h,
        Tab::Gameplay,
        if quick_move {
            Field::Aid(Aid::WasteKey)
        } else {
            Field::Aid(Aid::QuickMove)
        },
    );
    assert_eq!(crate::i18n::locale(), locale, "i18n after focus_in_tab");
    let lines = h.lines_without_pane();
    let label = t(Field::Aid(Aid::WasteKey).label_key()).into_owned();
    let value = t(mode.label_key()).into_owned();
    let expected_value = if quick_move {
        value
    } else {
        format!("({value})")
    };
    let row = lines
        .iter()
        .find(|l| l.contains(&label))
        .expect("settings waste_key row");
    assert!(
        row.contains(&expected_value),
        "{locale:?} {mode:?} quick={quick_move} settings row: {row}"
    );
    if quick_move {
        let joined: String = lines.iter().map(|l| l.trim()).collect::<Vec<_>>().join(" ");
        let desc = Field::Aid(Aid::WasteKey).describe(crate::app::FontFacts::default());
        for word in desc.split_whitespace() {
            assert!(
                joined.contains(word),
                "{locale:?} {mode:?} missing settings desc word {word:?}"
            );
        }
    }

    game.press(KeyCode::Esc);
    game.app.apply(Effect::Apply(updated));
    game.type_char('o');
    if quick_move {
        let aid_start = 2;
        let target = aid_start
            + Aid::ALL
                .iter()
                .position(|candidate| *candidate == Aid::WasteKey)
                .unwrap_or_default();
        for _ in 0..8 {
            let focused =
                matches!(game.app.modal(), Some(Modal::Quick(quick)) if quick.focus == target);
            if focused {
                break;
            }
            game.press(KeyCode::Down);
        }
    }
    let q_lines = game.lines();
    let q_row = q_lines
        .iter()
        .find(|l| l.contains(&label))
        .unwrap_or_else(|| {
            panic!(
                "{locale:?} {mode:?} quick={quick_move} missing {label:?}:\n{}",
                q_lines.join("\n")
            )
        });
    assert!(
        q_row.contains(&expected_value),
        "{locale:?} {mode:?} quick={quick_move} quick row: {q_row}"
    );
    if quick_move {
        let q_text: String = q_lines
            .iter()
            .map(|l| l.trim())
            .collect::<Vec<_>>()
            .join(" ");
        let desc = t("settings.desc.waste_key");
        for word in desc.split_whitespace() {
            assert!(
                q_text.contains(word),
                "{locale:?} {mode:?} missing quick desc word {word:?}"
            );
        }
    }
}

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

#[test]
fn waste_key_sits_directly_under_quick_move_and_steps_in_gameplay_by_key_and_mouse() {
    let gameplay = Tab::Gameplay.fields();
    let qm = gameplay
        .iter()
        .position(|f| *f == Field::Aid(Aid::QuickMove))
        .expect("QuickMove in Gameplay");
    assert_eq!(gameplay.get(qm + 1), Some(&Field::Aid(Aid::WasteKey)));

    let mut h = open_settings();
    h.resize(130, 40);
    focus_in_tab(&mut h, Tab::Gameplay, Field::Aid(Aid::WasteKey));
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
        .find(&t(Field::Aid(Aid::WasteKey).label_key()))
        .expect("waste key row");
    h.click(col + 1, row);
    assert_eq!(h.app.settings().waste_key, WasteKey::SemiAutomatic);
    let line = h.lines_without_pane()[usize::from(row)].clone();
    let right_col = u16::try_from(
        line[..line.rfind('►').expect("right arrow")]
            .chars()
            .count(),
    )
    .expect("right col");
    h.click(right_col, row);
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
    let line = line_of(&mut h, &t(Field::Aid(Aid::WasteKey).label_key()));
    assert!(
        bare(&line).ends_with(&format!("({})", t(WasteKey::SemiAutomatic.label_key()))),
        "{line}"
    );

    focus_in_tab(&mut h, Tab::Gameplay, Field::Aid(Aid::QuickMove));
    h.press(KeyCode::Down);
    assert_eq!(
        focused_field_of(&mut h, Tab::Gameplay),
        Some(Field::Aid(Aid::HintKnowledge))
    );

    let (col, row) = h
        .find(&t(Field::Aid(Aid::WasteKey).label_key()))
        .expect("waste key row");
    h.click(col + 1, row);
    assert_eq!(
        focused_field_of(&mut h, Tab::Gameplay),
        Some(Field::Aid(Aid::QuickMove))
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
    focus_in_tab(&mut h, Tab::Gameplay, Field::Aid(Aid::WasteKey));
    let mut quick_off = h.app.settings().clone();
    quick_off.quick_move = false;
    h.app.apply(Effect::Apply(quick_off));
    assert_eq!(
        focused_field_of(&mut h, Tab::Gameplay),
        Some(Field::Aid(Aid::QuickMove))
    );
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);

    let mut quick_on = h.app.settings().clone();
    quick_on.quick_move = true;
    h.app.apply(Effect::Apply(quick_on));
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
    assert!(
        h.text()
            .contains(&format!("[{}]", t(Tab::Popular.label_key()))),
        "reopening Settings lands on Popular"
    );
    switch_to_tab(&mut h, Tab::Gameplay);
    assert_eq!(
        focused_field_of(&mut h, Tab::Gameplay),
        Some(Field::Aid(Aid::AutoFinish))
    );
}

#[test]
fn every_locale_fits_quick_options_and_gameplay_at_100x30_for_all_waste_key_modes() {
    let mut h = Harness::with(
        MemoryStorage {
            settings: Some(Settings::for_caps(&PLAIN)),
            ..MemoryStorage::default()
        },
        PLAIN,
        100,
        30,
    );
    let (scol, srow) = h.find(&t("common.menu.settings")).expect("settings");
    h.click(scol, srow);

    let mut game = Harness::with(
        MemoryStorage {
            settings: Some(Settings::for_caps(&PLAIN)),
            ..MemoryStorage::default()
        },
        PLAIN,
        100,
        30,
    );
    game.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    game.type_char('o');

    for locale in Locale::offered() {
        for mode in WasteKey::ALL {
            for quick_move in [true, false] {
                check_waste_key_fit(&mut h, &mut game, locale, mode, quick_move);
            }
        }
    }
    set_locale(Locale::EnUs);
}
