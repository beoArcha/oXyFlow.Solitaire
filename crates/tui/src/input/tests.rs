use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use super::*;
use crate::action::{Action, HelpGroup};
use crate::i18n::{Locale, set_locale};
use crate::app::Screen;

fn press(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

#[test]
fn every_action_has_exactly_one_binding_with_a_key() {
    assert_eq!(KEY_TABLE.len(), Action::ALL.len());
    for action in Action::ALL {
        let rows = KEY_TABLE.iter().filter(|b| b.action == action).count();
        assert_eq!(rows, 1, "{action:?}");
        assert!(binding_for(action).is_some_and(|b| !b.keys.is_empty()));
    }
    for row in KEY_TABLE {
        assert!(Action::ALL.contains(&row.action), "{:?}", row.action);
    }
}

#[test]
fn no_key_is_bound_twice_in_the_same_scope() {
    for (index, left) in KEY_TABLE.iter().enumerate() {
        for right in &KEY_TABLE[index + 1..] {
            if !left.scope.overlaps(right.scope) {
                continue;
            }
            for left_key in left.keys {
                for right_key in right.keys {
                    assert_ne!(
                        left_key.display(),
                        right_key.display(),
                        "duplicate {} for {:?} and {:?}",
                        left_key.display(),
                        left.action,
                        right.action,
                    );
                }
            }
        }
    }
}

#[test]
fn scoped_keys_map_differently_per_screen() {
    assert_eq!(
        action_for_key_in(&press(KeyCode::Char('f'), KeyModifiers::NONE), Screen::Board),
        Some(Action::Finish),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('f'), KeyModifiers::NONE),
            Screen::GameSelect
        ),
        Some(Action::ToggleFavourite),
    );
    assert_eq!(
        action_for_key_in(&press(KeyCode::Char('u'), KeyModifiers::NONE), Screen::Board),
        Some(Action::Undo),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('u'), KeyModifiers::NONE),
            Screen::GameSelect
        ),
        Some(Action::ToggleUndo),
    );
    assert_eq!(
        action_for_key_in(&press(KeyCode::Char('p'), KeyModifiers::NONE), Screen::Board),
        Some(Action::Pause),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('p'), KeyModifiers::NONE),
            Screen::Settings
        ),
        Some(Action::Listen),
    );
    assert_eq!(
        action_for_key_in(&press(KeyCode::Char('['), KeyModifiers::NONE), Screen::Board),
        Some(Action::ZoomOut),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('['), KeyModifiers::NONE),
            Screen::Settings
        ),
        Some(Action::PrevTab),
    );
    assert_eq!(
        action_for_key_in(&press(KeyCode::Char(']'), KeyModifiers::NONE), Screen::Board),
        Some(Action::ZoomIn),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char(']'), KeyModifiers::NONE),
            Screen::Settings
        ),
        Some(Action::NextTab),
    );
    assert_eq!(
        action_for_key_in(&press(KeyCode::Char('c'), KeyModifiers::NONE), Screen::Board),
        Some(Action::CopySeed),
    );
    assert_eq!(
        action_for_key_in(&press(KeyCode::Char('c'), KeyModifiers::NONE), Screen::Stats),
        Some(Action::CopySeed),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('c'), KeyModifiers::NONE),
            Screen::MainMenu
        ),
        None,
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('w'), KeyModifiers::NONE),
            Screen::GameSelect
        ),
        Some(Action::ToggleWinnable),
    );
    assert_eq!(
        action_for_key_in(&press(KeyCode::Char('w'), KeyModifiers::NONE), Screen::Stats),
        Some(Action::CheckWinnable),
    );
    assert_eq!(
        action_for_key_in(&press(KeyCode::Char('w'), KeyModifiers::NONE), Screen::Board),
        Some(Action::Winnable),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('w'), KeyModifiers::NONE),
            Screen::MainMenu
        ),
        None,
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('W'), KeyModifiers::SHIFT),
            Screen::Stats
        ),
        Some(Action::CheckAllWinnable),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('/'), KeyModifiers::NONE),
            Screen::GameSelect
        ),
        Some(Action::Search),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('/'), KeyModifiers::NONE),
            Screen::MainMenu
        ),
        None,
    );
}

#[test]
fn keys_map_to_their_actions() {
    let cases = [
        (KeyCode::Enter, KeyModifiers::NONE, Some(Action::Select)),
        (KeyCode::Char('j'), KeyModifiers::NONE, Some(Action::Down)),
        (
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
            Some(Action::ForceQuit),
        ),
        (
            KeyCode::Char('R'),
            KeyModifiers::SHIFT,
            Some(Action::Restart),
        ),
        (KeyCode::Char('?'), KeyModifiers::SHIFT, Some(Action::Help)),
        (
            KeyCode::Char('c'),
            KeyModifiers::NONE,
            Some(Action::CopySeed),
        ),
        (KeyCode::Char('C'), KeyModifiers::SHIFT, None),
        (KeyCode::Char('q'), KeyModifiers::CONTROL, None),
    ];
    for (code, modifiers, expected) in cases {
        assert_eq!(
            action_for_key(&press(code, modifiers)),
            expected,
            "{code:?}"
        );
    }
}

#[test]
fn the_zoom_keys_are_brackets_and_zero_in_the_display_group() {
    let cases = [
        (']', Action::ZoomIn, "]"),
        ('[', Action::ZoomOut, "["),
        ('0', Action::ZoomAuto, "0"),
    ];
    for (key, action, name) in cases {
        let event = press(KeyCode::Char(key), KeyModifiers::NONE);
        assert_eq!(action_for_key(&event), Some(action));
        assert_eq!(primary_key(action).as_deref(), Some(name));
        assert_eq!(
            binding_for(action).map(|binding| binding.group),
            Some(HelpGroup::Display)
        );
    }
}

#[test]
fn plus_and_minus_stay_the_run_size_keys() {
    let plus = press(KeyCode::Char('+'), KeyModifiers::SHIFT);
    let minus = press(KeyCode::Char('-'), KeyModifiers::NONE);
    assert_eq!(action_for_key(&plus), Some(Action::RunMore));
    assert_eq!(action_for_key(&minus), Some(Action::RunLess));
    for code in [KeyCode::Up, KeyCode::Down] {
        let shifted = press(code, KeyModifiers::SHIFT);
        assert_eq!(action_for_key(&shifted), None, "{code:?}");
    }
}

#[test]
fn the_font_keys_are_not_in_the_key_table() {
    for code in ['+', '=', '-', '0'] {
        let event = press(KeyCode::Char(code), KeyModifiers::CONTROL);
        assert_eq!(action_for_key(&event), None, "{code}");
    }
}

#[test]
fn the_rules_key_is_i_and_is_listed_with_the_general_help() {
    let key = press(KeyCode::Char('i'), KeyModifiers::NONE);
    assert_eq!(action_for_key(&key), Some(Action::Rules));
    assert_eq!(primary_key(Action::Rules).as_deref(), Some("i"));
    assert_eq!(
        binding_for(Action::Rules).map(|binding| binding.group),
        Some(HelpGroup::General)
    );
}

#[test]
fn the_guide_key_is_g_and_is_listed_with_the_board_moves() {
    let key = press(KeyCode::Char('g'), KeyModifiers::NONE);
    assert_eq!(action_for_key(&key), Some(Action::Guide));
    assert_eq!(primary_key(Action::Guide).as_deref(), Some("g"));
    assert_eq!(
        binding_for(Action::Guide).map(|binding| binding.group),
        Some(HelpGroup::Board)
    );
}

#[test]
fn the_moves_key_is_v_and_is_listed_with_the_board_moves() {
    let key = press(KeyCode::Char('v'), KeyModifiers::NONE);
    assert_eq!(action_for_key(&key), Some(Action::Moves));
    assert_eq!(primary_key(Action::Moves).as_deref(), Some("v"));
    assert_eq!(
        binding_for(Action::Moves).map(|binding| binding.group),
        Some(HelpGroup::Board)
    );
}

#[test]
fn the_waste_quick_move_key_is_e_and_is_listed_with_the_board_moves() {
    let key = press(KeyCode::Char('e'), KeyModifiers::NONE);
    assert_eq!(action_for_key(&key), Some(Action::WasteQuickMove));
    assert_eq!(primary_key(Action::WasteQuickMove).as_deref(), Some("e"));
    assert_eq!(
        binding_for(Action::WasteQuickMove).map(|binding| binding.group),
        Some(HelpGroup::Board)
    );
}

#[test]
fn the_copy_seed_key_is_c_and_is_listed_with_the_game_keys() {
    assert_eq!(primary_key(Action::CopySeed).as_deref(), Some("c"));
    assert_eq!(
        binding_for(Action::CopySeed).map(|binding| binding.group),
        Some(HelpGroup::Game)
    );
}

#[test]
fn typed_characters_are_text_and_control_keys_are_not() {
    assert!(is_text_key(&press(KeyCode::Char('?'), KeyModifiers::NONE)));
    assert!(is_text_key(&press(KeyCode::Char('I'), KeyModifiers::SHIFT)));
    assert!(!is_text_key(&press(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL
    )));
    assert!(!is_text_key(&press(KeyCode::Enter, KeyModifiers::NONE)));
    assert!(!is_text_key(&press(KeyCode::F(1), KeyModifiers::NONE)));
    assert!(!is_text_key(&press(KeyCode::Backspace, KeyModifiers::NONE)));
}

#[test]
fn key_release_maps_to_nothing() {
    let mut key = press(KeyCode::Enter, KeyModifiers::NONE);
    key.kind = KeyEventKind::Release;
    assert_eq!(action_for_key(&key), None);
}

#[test]
fn tab_and_shift_tab_move_the_focus_with_or_without_the_shift_flag() {
    let tab = press(KeyCode::Tab, KeyModifiers::NONE);
    let back = press(KeyCode::BackTab, KeyModifiers::SHIFT);
    assert_eq!(action_for_key(&tab), Some(Action::FocusNext));
    assert_eq!(action_for_key(&back), Some(Action::FocusPrevious));
    let plain_back = press(KeyCode::BackTab, KeyModifiers::NONE);
    assert_eq!(action_for_key(&plain_back), Some(Action::FocusPrevious));
    assert!(!is_text_key(&tab));
    assert!(!is_text_key(&back));
}

#[test]
fn tab_keys_are_named_for_help() {
    assert_eq!(primary_key(Action::FocusNext).as_deref(), Some("Tab"));
    assert_eq!(
        primary_key(Action::FocusPrevious).as_deref(),
        Some("Shift+Tab")
    );
    assert_eq!(
        binding_for(Action::FocusPrevious).map(|binding| binding.group),
        Some(HelpGroup::Navigation)
    );
}

#[test]
fn the_primary_key_event_maps_back_to_its_action() {
    let screens = [
        Screen::Board,
        Screen::MainMenu,
        Screen::GameSelect,
        Screen::Settings,
        Screen::Stats,
    ];
    for action in Action::ALL {
        let Some(binding) = binding_for(action) else {
            panic!("missing binding for {action:?}");
        };
        let Some(&screen) = screens
            .iter()
            .find(|&&screen| binding.scope.matches(screen))
        else {
            panic!("no screen matches scope for {action:?}");
        };
        if let Some(key) = primary_key_event(action) {
            assert_eq!(
                action_for_key_in(&without_caps_lock(key), screen),
                Some(action),
                "{action:?} on {screen:?}"
            );
        }
    }
}

#[test]
fn display_names_are_plain_text() {
    assert_eq!(primary_key(Action::Select).as_deref(), Some("Enter"));
    assert_eq!(primary_key(Action::ForceQuit).as_deref(), Some("Ctrl+C"));
    assert_eq!(KeySpec::ch(' ').display(), "Space");
}

#[test]
fn restart_is_shown_as_shift_r() {
    assert_eq!(primary_key(Action::Restart).as_deref(), Some("Shift+R"));
    assert_eq!(KeySpec::ctrl('z').display(), "Ctrl+Z");
}

#[test]
fn key_names_follow_the_locale() {
    set_locale(Locale::PlPl);
    assert_eq!(KeySpec::plain(KeyCode::Up).display(), "Góra");
    assert_eq!(KeySpec::plain(KeyCode::Down).display(), "Dół");
    assert_eq!(KeySpec::ch(' ').display(), "Spacja");
    assert_eq!(KeySpec::plain(KeyCode::BackTab).display(), "Shift+Tab");
    set_locale(Locale::EnUs);
}

#[test]
fn page_home_end_and_search_keys_are_in_the_key_table() {
    for code in [KeyCode::PageUp, KeyCode::PageDown, KeyCode::Home, KeyCode::End] {
        assert!(
            action_for_key(&press(code, KeyModifiers::NONE)).is_some(),
            "{code:?} missing from KEY_TABLE"
        );
    }
    assert!(
        KEY_TABLE
            .iter()
            .any(|b| b.keys.iter().any(|k| k.code == KeyCode::Char('/')))
    );
}
