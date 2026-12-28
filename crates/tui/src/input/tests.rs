use std::collections::HashSet;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use super::*;
use crate::action::{
    Action, BoardCommand, BoardInput, DockCommand, GameSelectCommand, GameSelectInput, HelpGroup,
    MainMenuInput, Nav, Scope, Screen, SettingsCommand, SettingsInput, StatsCommand, StatsInput,
    WorkCommand,
};
use crate::i18n::{Locale, set_locale};

fn press(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

#[test]
fn every_action_has_exactly_one_binding_with_a_key() {
    let unique: HashSet<_> = Action::ALL.iter().collect();
    assert_eq!(unique.len(), Action::ALL.len());
    let groups: HashSet<_> = HelpGroup::ALL.iter().collect();
    assert_eq!(groups.len(), HelpGroup::ALL.len());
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
fn screen_projections_accept_their_scope_and_reject_other_screens() {
    for action in Action::ALL {
        match action {
            Action::Nav(nav) => {
                assert_eq!(action.nav(), Some(nav));
                assert_eq!(BoardInput::from_action(action), Some(BoardInput::Nav(nav)));
                assert_eq!(
                    GameSelectInput::from_action(action),
                    Some(GameSelectInput::Nav(nav))
                );
                assert_eq!(
                    SettingsInput::from_action(action),
                    Some(SettingsInput::Nav(nav))
                );
                assert_eq!(StatsInput::from_action(action), Some(StatsInput::Nav(nav)));
                assert_eq!(
                    MainMenuInput::from_action(action),
                    Some(MainMenuInput::Nav(nav))
                );
            }
            Action::Dock(DockCommand::Toggle | DockCommand::Focus) => {
                assert_eq!(action.nav(), None);
                assert_eq!(BoardInput::from_action(action), None);
                assert_eq!(GameSelectInput::from_action(action), None);
                assert_eq!(SettingsInput::from_action(action), None);
                assert_eq!(StatsInput::from_action(action), None);
                assert_eq!(MainMenuInput::from_action(action), None);
            }
            Action::Board(cmd) => {
                assert_eq!(
                    BoardInput::from_action(action),
                    Some(BoardInput::Command(cmd))
                );
                assert_eq!(GameSelectInput::from_action(action), None);
                assert_eq!(SettingsInput::from_action(action), None);
                assert_eq!(StatsInput::from_action(action), None);
            }
            Action::GameSelect(cmd) => {
                assert_eq!(
                    GameSelectInput::from_action(action),
                    Some(GameSelectInput::Command(cmd))
                );
                assert_eq!(
                    MainMenuInput::from_action(action),
                    Some(MainMenuInput::GameSelect(cmd))
                );
                assert_eq!(BoardInput::from_action(action), None);
                assert_eq!(SettingsInput::from_action(action), None);
                assert_eq!(StatsInput::from_action(action), None);
            }
            Action::Settings(cmd) => {
                assert_eq!(
                    SettingsInput::from_action(action),
                    Some(SettingsInput::Command(cmd))
                );
                assert_eq!(BoardInput::from_action(action), None);
                assert_eq!(GameSelectInput::from_action(action), None);
                assert_eq!(StatsInput::from_action(action), None);
            }
            Action::Stats(cmd) => {
                assert_eq!(
                    StatsInput::from_action(action),
                    Some(StatsInput::Command(cmd))
                );
                assert_eq!(BoardInput::from_action(action), None);
                assert_eq!(GameSelectInput::from_action(action), None);
                assert_eq!(SettingsInput::from_action(action), None);
            }
            Action::Work(WorkCommand::Stop) | Action::Menu(_) => {
                assert_eq!(action.nav(), None);
                assert_eq!(BoardInput::from_action(action), None);
                assert_eq!(GameSelectInput::from_action(action), None);
                assert_eq!(SettingsInput::from_action(action), None);
                assert_eq!(StatsInput::from_action(action), None);
                assert_eq!(MainMenuInput::from_action(action), None);
            }
        }
    }
}

#[test]
fn screen_commands_stay_scoped_to_their_owning_screen_in_key_table() {
    let screens = [
        Screen::MainMenu,
        Screen::GameSelect,
        Screen::Board,
        Screen::Settings,
        Screen::Stats,
        Screen::Achievements,
    ];
    for binding in KEY_TABLE {
        assert!(!crate::i18n::t(binding.action.label_key()).trim().is_empty());
        let expected_owner = match binding.action {
            Action::Board(_) => Some(Screen::Board),
            Action::GameSelect(_) => Some(Screen::GameSelect),
            Action::Settings(_) => Some(Screen::Settings),
            Action::Stats(_) => Some(Screen::Stats),
            Action::Menu(_) => Some(Screen::MainMenu),
            Action::Nav(_) | Action::Dock(_) | Action::Work(_) => None,
        };
        if let Some(owner) = expected_owner {
            for screen in screens {
                assert_eq!(
                    binding.scope.matches(screen),
                    screen == owner,
                    "{:?} scope mismatch on {screen:?}",
                    binding.action
                );
            }
        }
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
        action_for_key_in(
            &press(KeyCode::Char('f'), KeyModifiers::NONE),
            Screen::Board
        ),
        Some(Action::Board(BoardCommand::Finish)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('f'), KeyModifiers::NONE),
            Screen::GameSelect
        ),
        Some(Action::GameSelect(GameSelectCommand::ToggleFavourite)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('u'), KeyModifiers::NONE),
            Screen::Board
        ),
        Some(Action::Board(BoardCommand::Undo)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('u'), KeyModifiers::NONE),
            Screen::GameSelect
        ),
        Some(Action::GameSelect(GameSelectCommand::ToggleUndo)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('p'), KeyModifiers::NONE),
            Screen::Board
        ),
        Some(Action::Board(BoardCommand::Pause)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('p'), KeyModifiers::NONE),
            Screen::Settings
        ),
        Some(Action::Settings(SettingsCommand::Listen)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('['), KeyModifiers::NONE),
            Screen::Board
        ),
        Some(Action::Board(BoardCommand::ZoomOut)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('['), KeyModifiers::NONE),
            Screen::Settings
        ),
        Some(Action::Settings(SettingsCommand::PrevTab)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char(']'), KeyModifiers::NONE),
            Screen::Board
        ),
        Some(Action::Board(BoardCommand::ZoomIn)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char(']'), KeyModifiers::NONE),
            Screen::Settings
        ),
        Some(Action::Settings(SettingsCommand::NextTab)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('c'), KeyModifiers::NONE),
            Screen::Board
        ),
        Some(Action::Board(BoardCommand::CopySeed)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('c'), KeyModifiers::NONE),
            Screen::Stats
        ),
        Some(Action::Stats(StatsCommand::CopySeed)),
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
        Some(Action::GameSelect(GameSelectCommand::ToggleWinnable)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('w'), KeyModifiers::NONE),
            Screen::Stats
        ),
        Some(Action::Stats(StatsCommand::CheckWinnable)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('w'), KeyModifiers::NONE),
            Screen::Board
        ),
        Some(Action::Board(BoardCommand::Winnable)),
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
        Some(Action::Stats(StatsCommand::CheckAllWinnable)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('/'), KeyModifiers::NONE),
            Screen::GameSelect
        ),
        Some(Action::GameSelect(GameSelectCommand::Search)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Char('/'), KeyModifiers::NONE),
            Screen::MainMenu
        ),
        None,
    );
    assert_eq!(
        action_for_key_in(&press(KeyCode::Left, KeyModifiers::NONE), Screen::Stats),
        Some(Action::Nav(Nav::Left)),
    );
    assert_eq!(
        action_for_key_in(
            &press(KeyCode::Left, KeyModifiers::NONE),
            Screen::Achievements
        ),
        None,
    );
    assert_eq!(
        action_for_key_in(&press(KeyCode::Left, KeyModifiers::NONE), Screen::Settings),
        Some(Action::Nav(Nav::Left)),
    );
}

#[test]
fn keys_map_to_their_actions() {
    let cases = [
        (
            KeyCode::Enter,
            KeyModifiers::NONE,
            Some(Action::Nav(Nav::Select)),
        ),
        (
            KeyCode::Char('j'),
            KeyModifiers::NONE,
            Some(Action::Nav(Nav::Down)),
        ),
        (
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
            Some(Action::Nav(Nav::ForceQuit)),
        ),
        (
            KeyCode::Char('R'),
            KeyModifiers::SHIFT,
            Some(Action::Board(BoardCommand::Restart)),
        ),
        (
            KeyCode::Char('?'),
            KeyModifiers::SHIFT,
            Some(Action::Nav(Nav::Help)),
        ),
        (
            KeyCode::Char('c'),
            KeyModifiers::NONE,
            Some(Action::Board(BoardCommand::CopySeed)),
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
        (']', BoardCommand::ZoomIn, "]"),
        ('[', BoardCommand::ZoomOut, "["),
        ('0', BoardCommand::ZoomAuto, "0"),
    ];
    for (key, cmd, name) in cases {
        let action = Action::Board(cmd);
        let event = press(KeyCode::Char(key), KeyModifiers::NONE);
        assert_eq!(action_for_key(&event), Some(action));
        assert_eq!(primary_key(cmd).as_deref(), Some(name));
        assert_eq!(
            binding_for(cmd).map(|binding| binding.group),
            Some(HelpGroup::Display)
        );
    }
}

#[test]
fn plus_and_minus_stay_the_run_size_keys() {
    let plus = press(KeyCode::Char('+'), KeyModifiers::SHIFT);
    let minus = press(KeyCode::Char('-'), KeyModifiers::NONE);
    assert_eq!(
        action_for_key(&plus),
        Some(Action::Board(BoardCommand::RunMore))
    );
    assert_eq!(
        action_for_key(&minus),
        Some(Action::Board(BoardCommand::RunLess))
    );
}

#[test]
fn the_font_keys_are_not_in_the_key_table() {
    for code in ['+', '=', '-', '0'] {
        let event = press(KeyCode::Char(code), KeyModifiers::CONTROL);
        assert_eq!(action_for_key(&event), None, "{code}");
    }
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
    assert_eq!(action_for_key(&tab), Some(Action::Nav(Nav::FocusNext)));
    assert_eq!(action_for_key(&back), Some(Action::Nav(Nav::FocusPrevious)));
    let plain_back = press(KeyCode::BackTab, KeyModifiers::NONE);
    assert_eq!(
        action_for_key(&plain_back),
        Some(Action::Nav(Nav::FocusPrevious))
    );
    assert!(!is_text_key(&tab));
    assert!(!is_text_key(&back));
}

#[test]
fn tab_keys_are_named_for_help() {
    assert_eq!(primary_key(Nav::FocusNext).as_deref(), Some("Tab"));
    assert_eq!(
        primary_key(Nav::FocusPrevious).as_deref(),
        Some("Shift+Tab")
    );
    assert_eq!(
        binding_for(Nav::FocusPrevious).map(|binding| binding.group),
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
        Screen::Achievements,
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
    assert_eq!(primary_key(Nav::Select).as_deref(), Some("Enter"));
    assert_eq!(primary_key(Nav::ForceQuit).as_deref(), Some("Ctrl+C"));
    assert_eq!(KeySpec::ch(' ').display(), "Space");
}

#[test]
fn restart_is_shown_as_shift_r() {
    assert_eq!(
        primary_key(BoardCommand::Restart).as_deref(),
        Some("Shift+R")
    );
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
fn the_stop_work_key_is_t_on_board_and_stats_only() {
    let key = press(KeyCode::Char('t'), KeyModifiers::NONE);
    for screen in [Screen::Board, Screen::Stats] {
        assert_eq!(
            action_for_key_in(&key, screen),
            Some(Action::Work(WorkCommand::Stop))
        );
    }
    assert_eq!(
        action_for_key_in(&key, Screen::Settings),
        Some(Action::Settings(SettingsCommand::Timbre))
    );
    for screen in [Screen::MainMenu, Screen::GameSelect, Screen::Achievements] {
        assert_eq!(action_for_key_in(&key, screen), None, "{screen:?}");
    }
    let binding = binding_for(WorkCommand::Stop).expect("the stop work binding exists");
    assert_eq!(binding.group, HelpGroup::General);
    assert_eq!(binding.keys.len(), 1);
    assert_eq!(binding.keys[0].display(), "t");
    assert_eq!(primary_key(WorkCommand::Stop).as_deref(), Some("t"));
    assert_eq!(
        primary_key_event(WorkCommand::Stop).map(|event| event.code),
        Some(KeyCode::Char('t'))
    );
    assert_eq!(
        Action::Work(WorkCommand::Stop).label_key(),
        "help.action.stop_solver"
    );
}

#[test]
fn t_is_the_timbre_key_on_the_settings_scope_and_stop_elsewhere() {
    let key = press(KeyCode::Char('t'), KeyModifiers::NONE);
    assert_eq!(
        action_for_key_in(&key, Screen::Settings),
        Some(Action::Settings(SettingsCommand::Timbre))
    );
    for screen in [Screen::Board, Screen::Stats] {
        assert_eq!(
            action_for_key_in(&key, screen),
            Some(Action::Work(WorkCommand::Stop)),
            "{screen:?}"
        );
    }
    for screen in [Screen::MainMenu, Screen::GameSelect, Screen::Achievements] {
        assert_eq!(action_for_key_in(&key, screen), None, "{screen:?}");
    }
    let binding = binding_for(SettingsCommand::Timbre).expect("the timbre binding exists");
    assert_eq!(binding.group, HelpGroup::Settings);
    assert_eq!(binding.scope, Scope::Screens(&[Screen::Settings]));
    assert_eq!(binding.keys.len(), 1);
    assert_eq!(binding.keys[0].display(), "t");
    assert_eq!(primary_key(SettingsCommand::Timbre).as_deref(), Some("t"));
    assert_eq!(
        Action::Settings(SettingsCommand::Timbre).label_key(),
        "help.action.timbre"
    );
    assert!(is_text_key(&key), "typing t into a field stays text");
}

#[test]
fn page_home_end_and_search_keys_are_in_the_key_table() {
    for code in [
        KeyCode::PageUp,
        KeyCode::PageDown,
        KeyCode::Home,
        KeyCode::End,
    ] {
        for screen in [
            Screen::GameSelect,
            Screen::Settings,
            Screen::Stats,
            Screen::Achievements,
        ] {
            assert!(
                action_for_key_in(&press(code, KeyModifiers::NONE), screen).is_some(),
                "{code:?} missing on {screen:?}"
            );
        }
        for screen in [Screen::MainMenu, Screen::Board] {
            assert_eq!(
                action_for_key_in(&press(code, KeyModifiers::NONE), screen).and_then(Action::nav),
                None,
                "{code:?} leaked onto {screen:?}"
            );
            assert!(
                action_for_overlay_key(&press(code, KeyModifiers::NONE), screen)
                    .and_then(Action::nav)
                    .is_some(),
                "{code:?} missing for overlays over {screen:?}"
            );
        }
    }
    assert!(
        KEY_TABLE
            .iter()
            .any(|b| b.keys.iter().any(|k| k.code == KeyCode::Char('/')))
    );
}

#[test]
fn the_row_keys_belong_to_the_board_and_keep_their_meaning_in_lists_and_windows() {
    let keys = [
        (KeyCode::Up, KeyCode::PageUp, BoardCommand::RowUp),
        (KeyCode::Down, KeyCode::PageDown, BoardCommand::RowDown),
    ];
    for (arrow, page, command) in keys {
        let shifted = press(arrow, KeyModifiers::SHIFT);
        for key in [shifted, press(page, KeyModifiers::NONE)] {
            assert_eq!(action_for_key(&key), Some(Action::Board(command)));
        }
        for screen in [
            Screen::MainMenu,
            Screen::GameSelect,
            Screen::Settings,
            Screen::Stats,
            Screen::Achievements,
        ] {
            assert_eq!(action_for_key_in(&shifted, screen), None, "{screen:?}");
        }
    }
    let lists = [
        (KeyCode::PageUp, Nav::PageUp),
        (KeyCode::PageDown, Nav::PageDown),
        (KeyCode::Home, Nav::Home),
        (KeyCode::End, Nav::End),
    ];
    for (code, nav) in lists {
        let key = press(code, KeyModifiers::NONE);
        for screen in [Screen::GameSelect, Screen::Settings, Screen::Stats] {
            assert_eq!(action_for_key_in(&key, screen), Some(Action::Nav(nav)));
        }
        assert_eq!(
            action_for_overlay_key(&key, Screen::Board),
            Some(Action::Nav(nav))
        );
    }
}

#[test]
fn a_shifted_arrow_is_named_with_shift() {
    set_locale(Locale::EnUs);
    assert_eq!(KeySpec::shift(KeyCode::Up).display(), "Shift+↑");
}
