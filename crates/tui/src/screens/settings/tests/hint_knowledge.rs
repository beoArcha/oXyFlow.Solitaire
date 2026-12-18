//! Hint knowledge and stock memory in Settings, Quick options and the board (P6-10).

use oxysol_core::{DrawCount, HintKnowledge, Session, Variant};
use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::dependent_rows::{focused_field_of, open_with};
use super::{bare, focus_in_tab, line_of, open_settings, switch_to_tab};
use crate::app::{Modal, Screen};
use crate::i18n::{Locale, set_locale, t};
use crate::screens::Effect;
use crate::settings::{Aid, HintMode, Settings};
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, SavedGame};
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const AID_START: usize = 2;

fn quick_focus(h: &Harness) -> Option<usize> {
    match h.app.modal() {
        Some(Modal::Quick(state)) => Some(state.focus),
        _ => None,
    }
}

fn quick_index(aid: Aid) -> usize {
    AID_START
        + Aid::ALL
            .iter()
            .position(|candidate| *candidate == aid)
            .unwrap_or_default()
}

fn game_with(settings: Settings, size: (u16, u16)) -> Harness {
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, size.0, size.1);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    h.lines();
    h
}

#[test]
fn hint_knowledge_and_stock_memory_sit_in_gameplay_and_step_by_key_and_mouse() {
    let gameplay = Tab::Gameplay.fields();
    let hint = gameplay
        .iter()
        .position(|field| *field == Field::Aid(Aid::HintKnowledge))
        .expect("HintKnowledge in Gameplay");
    assert_eq!(gameplay.get(hint + 1), Some(&Field::Aid(Aid::StockMemory)));

    let mut h = open_settings();
    h.resize(130, 44);
    focus_in_tab(&mut h, Tab::Gameplay, Field::Aid(Aid::HintKnowledge));
    assert_eq!(h.app.settings().hint_knowledge(), HintKnowledge::DEFAULT);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().hint_mode, HintMode::Full);
    assert_eq!(h.app.settings().hint_knowledge(), HintKnowledge::Full);
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.hint_mode),
        Some(HintMode::Full)
    );
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().hint_mode, HintMode::Player);

    let (col, row) = h
        .find(&t(Field::Aid(Aid::StockMemory).label_key()))
        .expect("stock memory row");
    h.click(col + 1, row);
    assert_eq!(h.app.settings().stock_memory, 4);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().stock_memory, 3);
    assert_eq!(
        h.app.settings().hint_knowledge(),
        HintKnowledge::Player { stock_memory: 3 }
    );
}

#[test]
fn full_knowledge_blocks_stock_memory_in_settings_and_focus_skips_it() {
    let settings = Settings {
        hint_mode: HintMode::Full,
        stock_memory: 5,
        ..Settings::default()
    };
    let mut h = open_with(settings);
    h.resize(130, 44);
    switch_to_tab(&mut h, Tab::Gameplay);
    let line = line_of(&mut h, &t(Field::Aid(Aid::StockMemory).label_key()));
    assert!(bare(&line).ends_with("(5)"), "{line}");

    focus_in_tab(&mut h, Tab::Gameplay, Field::Aid(Aid::HintKnowledge));
    h.press(KeyCode::Down);
    assert_eq!(
        focused_field_of(&mut h, Tab::Gameplay),
        Some(Field::WinnableOnly)
    );
    h.press(KeyCode::Up);
    assert_eq!(
        focused_field_of(&mut h, Tab::Gameplay),
        Some(Field::Aid(Aid::HintKnowledge))
    );

    let (col, row) = h
        .find(&t(Field::Aid(Aid::StockMemory).label_key()))
        .expect("blocked stock memory row");
    h.click(col + 1, row);
    assert_eq!(
        focused_field_of(&mut h, Tab::Gameplay),
        Some(Field::Aid(Aid::HintKnowledge))
    );
    assert_eq!(h.app.settings().stock_memory, 5);

    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().hint_mode, HintMode::Player);
    let line = line_of(&mut h, &t(Field::Aid(Aid::StockMemory).label_key()));
    assert!(bare(&line).ends_with("5"), "{line}");
}

#[test]
fn quick_options_change_hint_knowledge_and_stock_memory_and_block_the_memory() {
    let settings = Settings {
        hint_mode: HintMode::Full,
        stock_memory: 5,
        ..Settings::default()
    };
    let mut h = game_with(settings, (140, 40));
    h.type_char('o');
    assert!(matches!(h.app.modal(), Some(Modal::Quick(_))));
    let text = h.text();
    let memory_row = text
        .lines()
        .find(|line| line.contains(&*t(Field::Aid(Aid::StockMemory).label_key())))
        .expect("stock memory row in quick options");
    assert!(memory_row.contains("(5)"), "{memory_row}");

    let hint_index = quick_index(Aid::HintKnowledge);
    let memory_index = quick_index(Aid::StockMemory);
    while quick_focus(&h) != Some(hint_index) {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Down);
    assert_eq!(quick_focus(&h), Some(AID_START + Aid::ALL.len()));
    h.press(KeyCode::Up);
    assert_eq!(quick_focus(&h), Some(hint_index));

    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().hint_mode, HintMode::Player);
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.hint_mode),
        Some(HintMode::Player)
    );
    h.press(KeyCode::Down);
    assert_eq!(quick_focus(&h), Some(memory_index));
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().stock_memory, 6);
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.stock_memory),
        Some(6)
    );
    let text = h.text();
    let memory_row = text
        .lines()
        .find(|line| line.contains(&*t(Field::Aid(Aid::StockMemory).label_key())))
        .expect("stock memory row after unblocking");
    assert!(!memory_row.contains("(6)"), "{memory_row}");
    assert!(memory_row.contains('6'), "{memory_row}");

    let (col, row) = h
        .find(&t(Field::Aid(Aid::HintKnowledge).label_key()))
        .expect("hint knowledge row in quick options");
    h.click(col + 1, row);
    assert_eq!(h.app.settings().hint_mode, HintMode::Full);
    assert!(matches!(h.app.modal(), Some(Modal::Quick(_))));
}

#[test]
fn board_sessions_follow_the_hint_knowledge_setting_on_create_change_and_restore() {
    let settings = Settings {
        hint_mode: HintMode::Full,
        stock_memory: 9,
        ..Settings::default()
    };
    let mut h = game_with(settings, (140, 40));
    assert_eq!(
        h.app.board().session().map(Session::hint_knowledge),
        Some(HintKnowledge::Full)
    );

    let next = Settings {
        hint_mode: HintMode::Player,
        stock_memory: 7,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(next));
    h.lines();
    assert_eq!(
        h.app.board().session().map(Session::hint_knowledge),
        Some(HintKnowledge::Player { stock_memory: 7 })
    );

    let record = Session::new(KLONDIKE, 11).record();
    let mut resumed = Harness::with(
        MemoryStorage {
            settings: Some(Settings {
                hint_mode: HintMode::Full,
                stock_memory: 4,
                ..Settings::default()
            }),
            game: Some(SavedGame {
                id: GameId(1),
                record,
                elapsed_ms: 2_000,
                undo_allowed: true,
            }),
            history: vec![HistoryRow::open(1, KLONDIKE, 11)],
            ..MemoryStorage::default()
        },
        TRUE_COLOR,
        140,
        40,
    );
    resumed.app.apply(Effect::Resume);
    resumed.lines();
    assert_eq!(
        resumed.app.board().session().map(Session::hint_knowledge),
        Some(HintKnowledge::Full)
    );
    assert_eq!(h.app.screen(), Screen::Board);
}

#[test]
fn quick_options_and_gameplay_show_both_rows_in_every_locale() {
    let mut h = Harness::with(
        MemoryStorage {
            settings: Some(Settings::for_caps(&PLAIN)),
            ..MemoryStorage::default()
        },
        PLAIN,
        100,
        30,
    );
    let (col, row) = h.find(&t("common.menu.settings")).expect("settings");
    h.click(col, row);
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
    game.lines();
    game.type_char('o');

    for locale in Locale::offered() {
        set_locale(locale);
        let settings = Settings {
            locale,
            ..Settings::for_caps(&PLAIN)
        };
        h.app.apply(Effect::Apply(settings.clone()));
        switch_to_tab(&mut h, Tab::Gameplay);
        let text = h.text();
        for aid in [Aid::HintKnowledge, Aid::StockMemory] {
            let label = t(Field::Aid(aid).label_key());
            assert!(text.contains(label.as_ref()), "{locale:?}: {label}");
        }
        game.app
            .apply(Effect::Apply(Settings { locale, ..settings }));
        let quick = game.text();
        for aid in [Aid::HintKnowledge, Aid::StockMemory] {
            let label = t(aid.label_key());
            assert!(quick.contains(label.as_ref()), "{locale:?}: {label}");
        }
        assert!(quick.lines().count() <= 30, "{locale:?}: {quick}");
        assert!(
            quick.lines().all(|line| line.chars().count() <= 100),
            "{locale:?}: {quick}"
        );
    }
    set_locale(Locale::EnUs);
}
