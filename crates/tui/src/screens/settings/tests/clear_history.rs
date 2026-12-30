//! Clear history and statistics in Settings (O-120): System row, confirmation modal by
//! keyboard and mouse, cancellation, soft delete across stats/played-seeds/proofs/saved-game,
//! and 100 x 30 fit in every offered locale.

use oxysol_core::{DrawCount, Session, Variant};
use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::{focus_in_tab, goto_settings, line_of};
use crate::Modal;
use crate::action::Screen;
use crate::effect::Effect;
use crate::i18n::{Locale, set_locale, t};
use crate::settings::Settings;
use crate::solver::Proof;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, Outcome, SavedGame, Storage};
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, is_wgl4_or_locale_script};
use crate::widgets::overlay::TextDialog;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

fn populated_storage() -> MemoryStorage {
    let mut first = HistoryRow::finished(1, KLONDIKE, 101, Outcome::Won, 60_000);
    first.proof = Some(Proof::Winnable);
    let mut second = HistoryRow::open(
        2,
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        202,
    );
    second.undo_allowed = false;
    let saved = SavedGame {
        id: GameId(2),
        record: Session::new(Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 202).record(),
        elapsed_ms: 12_000,
        undo_allowed: false,
    };
    MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(saved),
        history: vec![first, second],
        ..MemoryStorage::new()
    }
}

fn open_settings_from_menu(h: &mut Harness) {
    goto_settings(h);
}

#[test]
fn clear_history_row_opens_confirm_modal_by_keyboard_and_can_be_cancelled() {
    set_locale(Locale::EnUs);
    let mut h = Harness::with(populated_storage(), TRUE_COLOR, 120, 40);
    open_settings_from_menu(&mut h);
    focus_in_tab(&mut h, Tab::System, Field::ClearHistory);

    let line = line_of(&mut h, &t("settings.row.clear_history"));
    assert!(!line.contains('◄'));
    assert!(line.ends_with(&*t("settings.value.clear")), "{line}");

    h.press(KeyCode::Left);
    assert!(h.app.modal().is_none());
    h.press(KeyCode::Right);
    assert!(h.app.modal().is_none());

    h.press(KeyCode::Enter);
    assert_eq!(
        h.app.modal(),
        Some(&Modal::confirm(
            "settings.confirm.clear_history",
            Effect::ClearHistory,
        ))
    );
    let normalized: String = h.text().split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(normalized.contains("history"));
    assert!(normalized.contains("statistics"));
    assert!(normalized.contains("cannot be") && normalized.contains("undone"));

    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    assert!(h.storage.borrow().history().is_ok_and(|r| r.len() == 2));

    h.press(KeyCode::Char(' '));
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Confirm { .. }))
    ));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert!(h.storage.borrow().history().is_ok_and(|r| r.len() == 2));
}

#[test]
fn confirming_clear_empties_stats_played_seeds_and_proofs_while_keeping_saved_game() {
    set_locale(Locale::EnUs);
    let mut h = Harness::with(populated_storage(), TRUE_COLOR, 120, 40);
    open_settings_from_menu(&mut h);
    focus_in_tab(&mut h, Tab::System, Field::ClearHistory);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Left);
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());

    assert!(
        h.storage
            .borrow()
            .history()
            .is_ok_and(|rows| rows.is_empty())
    );
    assert_eq!(h.storage.borrow().history.len(), 2);
    assert!(h.storage.borrow().history.iter().all(|row| row.deleted));
    assert!(h.storage.borrow().saved.latest().is_some());

    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);

    h.app.apply(Effect::Goto(Screen::Stats));
    let stats_text = h.text();
    assert!(
        stats_text.contains(&*t("stats.empty")),
        "stats should be empty:\n{stats_text}"
    );
    assert!(!stats_text.contains("101"));

    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.text().contains("FreeCell"));

    h.app.apply(Effect::Resume);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(h.app.board().session().is_some_and(|s| s.variant()
        == Variant::FreeCell(oxysol_core::FreeCellRules::Classic)
        && s.seed() == 202));
    assert!(!h.app.board().undo_allowed());

    h.press(KeyCode::Esc);
    let (col, row) = h.find(&t("menu.new_game_from_seed")).unwrap_or_default();
    h.click(col, row);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert!(h.text().contains(&*t("menu.seed.played_none")));

    h.app.apply(Effect::Goto(Screen::MainMenu));
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(777),
        undo_allowed: true,
    });
    h.app.apply(Effect::Goto(Screen::Stats));
    assert!(h.text().contains("777"));
}

/// The cell of `target` on the dialog row that shows both dialog buttons.
fn button_in_dialog(h: &mut Harness, first: &str, second: &str, target: &str) -> (u16, u16) {
    let lines = h.lines();
    let row = lines
        .iter()
        .position(|line| line.contains(first) && line.contains(second))
        .unwrap_or_default();
    let line = lines.get(row).map(String::as_str).unwrap_or_default();
    let byte = line.find(target).unwrap_or_default();
    let col = u16::try_from(line[..byte].chars().count()).unwrap_or_default();
    let row = u16::try_from(row).unwrap_or_default();
    (col, row)
}

#[test]
fn clear_history_row_and_confirmation_work_by_mouse() {
    set_locale(Locale::EnUs);
    let mut h = Harness::with(populated_storage(), TRUE_COLOR, 120, 40);
    open_settings_from_menu(&mut h);
    focus_in_tab(&mut h, Tab::System, Field::ClearHistory);

    let (name_col, row) = h.find(&t("settings.row.clear_history")).unwrap_or_default();
    h.click(name_col, row);
    assert!(h.app.modal().is_none());
    let (col, row) = h.find(&t("settings.value.clear")).unwrap_or_default();
    h.click(col, row);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Confirm { .. }))
    ));

    let yes = t("common.dialog.yes").into_owned();
    let no = t("common.dialog.no").into_owned();
    let (no_col, no_row) = button_in_dialog(&mut h, &yes, &no, &no);
    h.click(no_col, no_row);
    assert!(h.app.modal().is_none());
    assert!(h.storage.borrow().history().is_ok_and(|r| r.len() == 2));

    h.click(col, row);
    let (yes_col, yes_row) = button_in_dialog(&mut h, &yes, &no, &yes);
    h.click(yes_col, yes_row);
    assert!(h.app.modal().is_none());
    assert!(
        h.storage
            .borrow()
            .history()
            .is_ok_and(|rows| rows.is_empty())
    );
}

#[test]
fn a_failing_clear_history_opens_an_alert_without_dropping_history() {
    set_locale(Locale::EnUs);
    let mut h = Harness::with(populated_storage(), TRUE_COLOR, 120, 40);
    open_settings_from_menu(&mut h);
    focus_in_tab(&mut h, Tab::System, Field::ClearHistory);
    h.storage.borrow_mut().failing = true;
    h.press(KeyCode::Enter);
    h.press(KeyCode::Left);
    h.press(KeyCode::Enter);
    assert_eq!(
        h.app.modal(),
        Some(&Modal::alert("common.error.clear_history"))
    );
    h.storage.borrow_mut().failing = false;
    assert!(h.storage.borrow().history().is_ok_and(|r| r.len() == 2));
}

#[test]
fn clear_history_row_confirm_and_failure_alert_fit_100_by_30_in_every_offered_locale() {
    for caps in [TRUE_COLOR, PLAIN] {
        let mut h = Harness::with(
            MemoryStorage {
                settings: Some(Settings::for_caps(&caps)),
                ..MemoryStorage::new()
            },
            caps,
            100,
            30,
        );
        h.app.apply(Effect::Goto(Screen::Settings));
        for locale in Locale::offered() {
            set_locale(locale);
            h.app.apply(Effect::Apply(Settings {
                locale,
                ..Settings::for_caps(&caps)
            }));
            focus_in_tab(&mut h, Tab::System, Field::ClearHistory);
            h.press(KeyCode::Enter);
            assert!(matches!(
                h.app.modal(),
                Some(Modal::Text(TextDialog::Confirm { .. }))
            ));

            let lines = h.lines();
            assert!(lines.len() <= 30, "{locale:?}");
            assert!(
                lines.iter().all(|line| line.chars().count() <= 100),
                "{locale:?} overflow"
            );
            let text = lines.join("\n");
            assert!(text.contains(&*t("common.dialog.confirm_title")));
            assert!(text.contains(&*t("common.dialog.yes")));
            assert!(text.contains(&*t("common.dialog.no")));
            for ch in lines.iter().flat_map(|line| line.chars()) {
                if caps.unicode {
                    assert!(is_wgl4_or_locale_script(ch), "{locale:?}: {ch:?}");
                } else if locale == Locale::EnUs {
                    assert!(ch.is_ascii(), "{locale:?}: non-ASCII {ch:?}");
                }
            }

            h.storage.borrow_mut().failing = true;
            h.press(KeyCode::Left);
            h.press(KeyCode::Enter);
            assert_eq!(
                h.app.modal(),
                Some(&Modal::alert("common.error.clear_history"))
            );

            let lines = h.lines();
            assert!(lines.len() <= 30, "{locale:?}");
            assert!(
                lines.iter().all(|line| line.chars().count() <= 100),
                "{locale:?} overflow"
            );
            let text = lines.join("\n");
            assert!(
                text.contains(&*t("common.dialog.alert_title")),
                "{locale:?}"
            );
            assert!(text.contains(&*t("common.dialog.ok")), "{locale:?}");
            for word in t("common.error.clear_history").split_whitespace() {
                assert!(text.contains(word), "{locale:?}: {word}");
            }
            for ch in lines.iter().flat_map(|line| line.chars()) {
                if caps.unicode {
                    assert!(is_wgl4_or_locale_script(ch), "{locale:?}: {ch:?}");
                } else if locale == Locale::EnUs {
                    assert!(ch.is_ascii(), "{locale:?}: non-ASCII {ch:?}");
                }
            }
            h.storage.borrow_mut().failing = false;
            h.press(KeyCode::Esc);
        }
    }
    set_locale(Locale::EnUs);
}
