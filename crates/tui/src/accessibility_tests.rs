//! Accessibility regression tests: every action has a key and a help line, every interactive
//! element is reachable from the keyboard, every rejection and board event has an announcement in
//! both locales, and every theme meets its contrast target. The board checks are in `board.rs`.
//! The tests live inside the crate because they drive `App` through the test harness.

mod board;
mod focus;
mod footer;
mod footer_hover;
mod footer_labels;
mod mouse_ways;

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::KeyCode;

use crate::Modal;
use crate::action::{Action, HelpGroup, Screen};
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale, t};
use crate::input::{binding_for, primary_key};
use crate::screens::main_menu::MenuItem;
use crate::screens::settings::tab_fields::canonical_fields;
use crate::screens::settings::tabs::Tab;
use crate::settings::{GlyphMode, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::contrast::contrast_ratio;
use crate::theme::{TEXT_PAIRS, ThemeId};
use crate::widgets::focus::marked_text;
use crate::widgets::overlay::TextDialog;

const MAX_ROWS: usize = 32;

const REJECTIONS: [&str; 15] = [
    "board.error.unsupported",
    "board.error.no_such_pile",
    "board.error.empty_source",
    "board.error.face_down",
    "board.error.invalid_sequence",
    "board.error.target_rejects",
    "board.error.stock_empty",
    "board.error.empty_column_blocks_deal",
    "board.error.passes_exhausted",
    "board.error.count_out_of_range",
    "board.error.not_enough_space",
    "board.error.not_a_pair",
    "board.error.blocked",
    "board.error.no_redeals_left",
    "board.error.merci_unavailable",
];

const EVENTS: [&str; 7] = [
    "board.status.moved",
    "board.status.dealt",
    "board.status.removed",
    "board.status.undone",
    "board.status.redone",
    "board.status.restarted",
    "board.status.no_partner",
];

/// Rows of the main menu's language selector, whose arrows are not a focus marker of a list.
const MENU_CORNER_ROWS: usize = 3;

fn focused(h: &mut Harness) -> Option<String> {
    let glyphs = Glyphs::new(GlyphMode::Unicode);
    let lines = h.lines_without_pane();
    if h.app.screen() == Screen::Settings {
        return lines.into_iter().find_map(|line| {
            line.trim_start()
                .strip_prefix(glyphs.focus_left)
                .map(|after| after.trim().to_owned())
        });
    }
    let skip = if h.app.screen() == Screen::MainMenu {
        MENU_CORNER_ROWS
    } else {
        0
    };
    let above_the_keys = skip..lines.len().saturating_sub(1);
    marked_text(
        lines.get(above_the_keys).unwrap_or_default(),
        glyphs.focus_left,
    )
}

/// The labels of a list in the order `key` visits them; the list wraps, so the walk ends where it
/// began.
fn walk(h: &mut Harness, key: KeyCode) -> Vec<String> {
    let mut labels: Vec<String> = Vec::new();
    while labels.len() < MAX_ROWS {
        let Some(label) = focused(h) else { break };
        if labels.contains(&label) {
            break;
        }
        labels.push(label);
        h.press(key);
    }
    labels
}

fn rows(h: &mut Harness) -> Vec<String> {
    walk(h, KeyCode::Down)
}

fn menu_without_banner() -> Harness {
    Harness::with(
        MemoryStorage {
            settings: Some(Settings {
                low_vision_offered: true,
                ..Settings::default()
            }),
            ..MemoryStorage::new()
        },
        TRUE_COLOR,
        120,
        40,
    )
}

/// What opening `item` must do, for every entry of the menu: a new entry fails to compile here.
fn check_menu_outcome(item: MenuItem, h: &mut Harness) {
    match item {
        MenuItem::Resume => assert_eq!(h.app.screen(), Screen::Board),
        MenuItem::NewGame => assert_eq!(h.app.screen(), Screen::GameSelect),
        MenuItem::NewGameFromSeed => assert!(
            h.text().contains(&t("menu.seed.choose_game").into_owned()),
            "the seed item opens the game list"
        ),
        MenuItem::Stats => assert_eq!(h.app.screen(), Screen::Stats),
        MenuItem::Achievements => assert_eq!(h.app.screen(), Screen::Achievements),
        MenuItem::Settings => assert_eq!(h.app.screen(), Screen::Settings),
        MenuItem::HowToPlay => assert!(matches!(
            h.app.modal(),
            Some(Modal::Help(state)) if state.tab == crate::widgets::overlay::HelpTab::Rules
        )),
        MenuItem::Help => assert!(matches!(
            h.app.modal(),
            Some(Modal::Help(state)) if state.tab == crate::widgets::overlay::HelpTab::Keys
        )),
        MenuItem::Quit => assert!(matches!(
            h.app.modal(),
            Some(Modal::Text(TextDialog::Confirm {
                prompt: "board.confirm.quit",
                ..
            }))
        )),
    }
}

#[test]
fn every_action_has_a_key_and_a_help_line() {
    for action in Action::ALL {
        let binding = binding_for(action);
        assert!(
            binding.is_some_and(|b| !b.keys.is_empty()),
            "{action:?} has no key"
        );
        assert!(primary_key(action).is_some(), "{action:?} has no key name");
        assert!(
            binding.is_some_and(|b| HelpGroup::ALL.contains(&b.group)),
            "{action:?} is in no help group"
        );
        assert_ne!(t(action.label_key()), action.label_key(), "{action:?}");
    }
    for group in HelpGroup::ALL {
        assert_ne!(t(group.title_key()), group.title_key(), "{group:?}");
    }
}

#[test]
fn every_main_menu_item_is_reached_and_runs_by_keyboard() {
    let offered: Vec<MenuItem> = MenuItem::ALL
        .into_iter()
        .filter(|item| item.offered(false))
        .collect();
    let expected: Vec<String> = offered
        .iter()
        .map(|item| t(item.label_key()).into_owned())
        .collect();
    assert_eq!(
        rows(&mut menu_without_banner()),
        expected,
        "the walk shows exactly the entries the menu offers"
    );
    for item in offered {
        let mut h = menu_without_banner();
        h.focus_menu_entry(item.id());
        h.press(KeyCode::Enter);
        check_menu_outcome(item, &mut h);
    }
}

#[test]
fn every_variant_is_reached_and_dealt_by_keyboard() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    let variant_rows: Vec<String> = rows(&mut h)
        .into_iter()
        .filter(|row| !row.starts_with("[-]") && !row.starts_with("[+]"))
        .collect();
    assert_eq!(variant_rows.len(), Variant::ALL.len());
    for variant in Variant::ALL {
        let mut h = Harness::new();
        h.press(KeyCode::Enter);
        h.focus_game_variant(variant);
        h.press(KeyCode::Enter);
        assert_eq!(
            h.app.board().session().map(|s| s.variant()),
            Some(variant),
            "{variant:?}"
        );
    }
}

#[test]
fn a_seed_typed_by_keyboard_deals_the_chosen_variant() {
    let mut h = menu_without_banner();
    h.open_menu_entry("new_game_from_seed");
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    for digit in "771".chars() {
        h.type_char(digit);
    }
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.board().session().map(|s| s.seed()), Some(771));
}

#[test]
fn every_settings_row_is_reached_by_keyboard_while_its_switches_are_on() {
    let mut settings = Settings::default();
    settings.audio.music.enabled = true;
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.open_menu_entry("settings");
    assert_eq!(h.app.screen(), Screen::Settings);
    let mut canonical_rows = 0;
    for tab in Tab::ALL {
        let tab_rows = rows(&mut h);
        assert_eq!(tab_rows.len(), tab.fields().len(), "{tab:?}: {tab_rows:?}");
        if tab != Tab::Popular {
            canonical_rows += tab_rows.len();
        }
        h.press(KeyCode::Tab);
    }
    assert_eq!(canonical_rows, canonical_fields().count());
}

#[test]
fn main_menu_tab_jumps_to_language_and_settings_tabs_switch_by_tab() {
    let mut h = menu_without_banner();
    let expected = rows(&mut menu_without_banner());
    assert_eq!(expected.len(), 8);
    h.press(KeyCode::Tab);
    assert!(focused(&mut h).is_none());
    h.press(KeyCode::Tab);
    assert_eq!(focused(&mut h).as_deref(), Some(expected[0].as_str()));
    h.open_menu_entry("settings");
    assert!(
        h.text()
            .contains(&format!("[{}]", t(Tab::Popular.label_key())))
    );
    h.press(KeyCode::Tab);
    assert!(
        h.text()
            .contains(&format!("[{}]", t(Tab::Cards.label_key())))
    );
    h.press(KeyCode::Tab);
    assert!(
        h.text()
            .contains(&format!("[{}]", t(Tab::Screen.label_key())))
    );
    h.press(KeyCode::Tab);
    assert!(
        h.text()
            .contains(&format!("[{}]", t(Tab::Sound.label_key())))
    );
    h.press(KeyCode::Tab);
    assert!(
        h.text()
            .contains(&format!("[{}]", t(Tab::Gameplay.label_key())))
    );
    h.press(KeyCode::Tab);
    assert!(
        h.text()
            .contains(&format!("[{}]", t(Tab::Popular.label_key())))
    );
}

#[test]
fn every_dialog_closes_and_confirm_takes_yes_by_keyboard() {
    let mut h = Harness::new();
    h.app.apply(crate::screens::Effect::Start {
        variant: Variant::Klondike(DrawCount::One),
        seed: Some(3),
        undo_allowed: true,
    });
    h.type_char('?');
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    h.type_char('i');
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Help(state)) if state.tab == crate::widgets::overlay::HelpTab::Rules
    ));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    h.type_char('p');
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Pause { .. }))
    ));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    h.type_char('s');
    h.type_char('R');
    h.press(KeyCode::Right);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Confirm { .. }))
    ));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    h.type_char('R');
    h.press(KeyCode::Right);
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    assert!(h.text().contains("Game restarted."));
}

#[test]
fn every_theme_meets_its_contrast_target_for_the_text_pairs() {
    for id in ThemeId::ALL {
        let palette = id.palette();
        for (fg, bg) in TEXT_PAIRS {
            let ratio = contrast_ratio(palette.swatch(fg).rgb, palette.swatch(bg).rgb);
            assert!(
                ratio >= id.contrast_target(),
                "{id:?}: {fg:?} on {bg:?} is {ratio:.2}, target {}",
                id.contrast_target()
            );
        }
    }
    assert!((ThemeId::HighContrast.contrast_target() - 7.0).abs() < f32::EPSILON);
}

#[test]
fn every_rejection_and_board_event_is_announced_in_every_offered_locale() {
    for locale in Locale::offered() {
        set_locale(locale);
        let prefix = t(REJECTIONS[0])
            .split_once(':')
            .map(|(head, _)| format!("{head}: "))
            .unwrap_or_default();
        for key in REJECTIONS {
            assert!(t(key).starts_with(&prefix), "{locale:?} {key}: {}", t(key));
        }
        for key in EVENTS.iter().chain(&REJECTIONS) {
            assert_ne!(t(key), *key, "{locale:?} {key}");
            assert!(
                t(key).chars().count() <= 40,
                "{locale:?} {key} is too long for the Now row: {}",
                t(key)
            );
        }
    }
    set_locale(Locale::EnUs);
}
