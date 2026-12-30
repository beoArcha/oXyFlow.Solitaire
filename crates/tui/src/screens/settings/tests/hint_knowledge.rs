//! Hint knowledge and stock memory in Settings, Quick options and the board (P6-10).

use oxysol_core::{DrawCount, HintKnowledge, Session, Variant};
use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::dependent_rows::{focused_field_of, open_with};
use super::{bare, focus_in_tab, line_of, open_settings, switch_to_tab};
use crate::Modal;
use crate::action::Screen;
use crate::effect::Effect;
use crate::i18n::{Locale, set_locale, t};
use crate::settings::{Aid, HintMode, Settings};
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, SavedGame};
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, in_ascii_mode};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const AID_START: usize = 3;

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
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().hint_mode, HintMode::Rules);
    assert_eq!(h.app.settings().hint_knowledge(), HintKnowledge::Rules);
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.hint_mode),
        Some(HintMode::Rules)
    );
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().hint_mode, HintMode::Player);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().hint_mode, HintMode::Rules);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().hint_mode, HintMode::Full);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().hint_mode, HintMode::Player);

    let (col, row) = h
        .find(&t(Field::Aid(Aid::StockMemory).label_key()))
        .expect("stock memory row");
    h.click(col + 1, row);
    assert_eq!(h.app.settings().stock_memory, 3);
    let line = h.lines_without_pane()[usize::from(row)].clone();
    let value_col = u16::try_from(line[..line.rfind('3').expect("value")].chars().count())
        .expect("col fits u16");
    h.click(value_col, row);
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
        Some(Field::Aid(Aid::BestMove))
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
fn rules_knowledge_blocks_stock_memory_in_settings_and_focus_skips_it() {
    let settings = Settings {
        hint_mode: HintMode::Rules,
        stock_memory: 5,
        ..Settings::default()
    };
    let mut h = open_with(settings);
    h.resize(130, 44);
    switch_to_tab(&mut h, Tab::Gameplay);
    let line = line_of(&mut h, &t(Field::Aid(Aid::StockMemory).label_key()));
    assert!(bare(&line).ends_with("(5)"), "{line}");
    let hint_line = line_of(&mut h, &t(Field::Aid(Aid::HintKnowledge).label_key()));
    assert!(
        hint_line.contains(&*t("settings.hint_knowledge.rules")),
        "{hint_line}"
    );

    focus_in_tab(&mut h, Tab::Gameplay, Field::Aid(Aid::HintKnowledge));
    h.press(KeyCode::Down);
    assert_eq!(
        focused_field_of(&mut h, Tab::Gameplay),
        Some(Field::Aid(Aid::BestMove))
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
    assert_eq!(h.app.settings().hint_mode, HintMode::Full);
    let line = line_of(&mut h, &t(Field::Aid(Aid::StockMemory).label_key()));
    assert!(bare(&line).ends_with("(5)"), "{line}");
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
    assert_eq!(quick_focus(&h), Some(quick_index(Aid::BestMove)));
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
fn quick_options_step_through_three_hint_modes_and_rules_blocks_the_memory() {
    let settings = Settings {
        stock_memory: 5,
        ..Settings::default()
    };
    let mut h = game_with(settings, (100, 30));
    h.type_char('o');
    assert!(matches!(h.app.modal(), Some(Modal::Quick(_))));
    let hint_index = quick_index(Aid::HintKnowledge);
    let memory_index = quick_index(Aid::StockMemory);
    let _first_button = AID_START + Aid::ALL.len();
    while quick_focus(&h) != Some(hint_index) {
        h.press(KeyCode::Down);
    }
    assert_eq!(h.app.settings().hint_mode, HintMode::Player);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().hint_mode, HintMode::Full);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().hint_mode, HintMode::Rules);
    assert_eq!(h.app.settings().hint_knowledge(), HintKnowledge::Rules);
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.hint_mode),
        Some(HintMode::Rules)
    );
    let text = h.text();
    assert!(
        text.contains(&*t("settings.hint_knowledge.rules")),
        "{text}"
    );
    let memory_row = text
        .lines()
        .find(|line| line.contains(&*t(Field::Aid(Aid::StockMemory).label_key())))
        .expect("stock memory row in quick options");
    assert!(memory_row.contains("(5)"), "{memory_row}");
    assert!(
        text.lines().count() <= 30 && text.lines().all(|line| line.chars().count() <= 100),
        "{text}"
    );

    h.press(KeyCode::Down);
    assert_eq!(quick_focus(&h), Some(quick_index(Aid::BestMove)));
    h.press(KeyCode::Up);
    assert_eq!(quick_focus(&h), Some(hint_index));
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().hint_mode, HintMode::Player);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().hint_mode, HintMode::Rules);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().hint_mode, HintMode::Full);
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().hint_mode, HintMode::Player);
    h.press(KeyCode::Down);
    assert_eq!(quick_focus(&h), Some(memory_index));
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().stock_memory, 4);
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

    let rules = Settings {
        hint_mode: HintMode::Rules,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(rules));
    h.lines();
    assert_eq!(
        h.app.board().session().map(Session::hint_knowledge),
        Some(HintKnowledge::Rules)
    );

    let record = Session::new(KLONDIKE, 11).record();
    let mut resumed = Harness::with(
        MemoryStorage {
            settings: Some(Settings {
                hint_mode: HintMode::Full,
                stock_memory: 4,
                ..Settings::default()
            }),
            saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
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

fn normalized(text: &str) -> String {
    text.replace(['|', '│'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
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

    for locale in Locale::offered() {
        set_locale(locale);
        for mode in HintMode::ALL {
            let settings = Settings {
                locale,
                hint_mode: mode,
                stock_memory: 5,
                ..Settings::for_caps(&PLAIN)
            };
            h.app.apply(Effect::Apply(settings.clone()));
            focus_in_tab(&mut h, Tab::Gameplay, Field::Aid(Aid::HintKnowledge));
            let text = h.text();
            for aid in [Aid::HintKnowledge, Aid::StockMemory] {
                let label = t(Field::Aid(aid).label_key());
                assert!(
                    text.contains(label.as_ref()),
                    "{locale:?} {mode:?}: {label}"
                );
            }
            let value = t(mode.label_key());
            assert!(
                text.contains(value.as_ref()),
                "{locale:?} {mode:?}: {value}"
            );
            let description = normalized(&in_ascii_mode(&t("settings.desc.hint_knowledge")));
            assert!(
                crate::test_support::contains_wrapped(&normalized(&text), &description),
                "{locale:?} {mode:?} settings description at 100x30: {text}"
            );
            assert!(
                text.lines().count() <= 30
                    && text.lines().all(|line| crate::text::width(line) <= 100),
                "{locale:?} {mode:?} settings at 100x30: {text}"
            );
            if mode == HintMode::Player {
                focus_in_tab(&mut h, Tab::Gameplay, Field::Aid(Aid::StockMemory));
                let description = normalized(&in_ascii_mode(&t("settings.desc.stock_memory")));
                assert!(
                    crate::test_support::contains_wrapped(&normalized(&h.text()), &description),
                    "{locale:?} stock memory description at 100x30: {}",
                    h.text()
                );
            }

            let mut game = game_with(settings, (100, 30));
            game.type_char('o');
            assert!(matches!(game.app.modal(), Some(Modal::Quick(_))));
            let hint_index = quick_index(Aid::HintKnowledge);
            while quick_focus(&game) != Some(hint_index) {
                game.press(KeyCode::Down);
            }
            let quick = game.text();
            for aid in [Aid::HintKnowledge, Aid::StockMemory] {
                let label = t(aid.label_key());
                assert!(
                    quick.contains(label.as_ref()),
                    "{locale:?} {mode:?}: {label}"
                );
            }
            assert!(
                quick.contains(value.as_ref()),
                "{locale:?} {mode:?}: {value}"
            );
            let description = normalized(&in_ascii_mode(&t("settings.desc.hint_knowledge")));
            assert!(
                crate::test_support::contains_wrapped(&normalized(&quick), &description),
                "{locale:?} {mode:?} quick options description at 100x30: {quick}"
            );
            assert!(quick.lines().count() <= 30, "{locale:?} {mode:?}: {quick}");
            assert!(
                quick.lines().all(|line| crate::text::width(line) <= 100),
                "{locale:?} {mode:?}: {quick}"
            );
            if mode == HintMode::Player {
                game.press(KeyCode::Down);
                assert_eq!(quick_focus(&game), Some(quick_index(Aid::StockMemory)));
                let description = normalized(&in_ascii_mode(&t("settings.desc.stock_memory")));
                assert!(
                    crate::test_support::contains_wrapped(&normalized(&game.text()), &description),
                    "{locale:?} stock memory quick description at 100x30: {}",
                    game.text()
                );
            }
        }
    }
    set_locale(Locale::EnUs);
}
