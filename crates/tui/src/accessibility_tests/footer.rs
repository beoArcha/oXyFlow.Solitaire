//! Footer buttons: every button drawn in a key line, on every screen that has one and in both
//! locales, does exactly what its key does when it is clicked, and the button under the pointer is
//! drawn reversed. Each button is found by its drawn text, so the test clicks what the player sees.

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseEvent, MouseEventKind};
use ratatui::style::Modifier;

use crate::action::{Action, BoardCommand, Nav, Screen, StatsCommand};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::{Input, primary_key, primary_key_event};
use crate::screens::Effect;
use crate::screens::game_select::FOOTER as SELECT_FOOTER;
use crate::screens::main_menu::FOOTER as MENU_FOOTER;
use crate::screens::settings::FOOTER as SETTINGS_FOOTER;
use crate::settings::Settings;
use crate::storage::Outcome;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::test_support::{Harness, TRUE_COLOR};
use crate::widgets::controls::keys::keyed;
use crate::widgets::footer::KeyHint;

const SIZE: (u16, u16) = (100, 30);

pub(super) fn harness(locale: Locale, history: Vec<HistoryRow>) -> Harness {
    sized(locale, history, SIZE)
}

/// A harness of the given size.
pub(super) fn sized(locale: Locale, history: Vec<HistoryRow>, size: (u16, u16)) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            ..Settings::for_caps(&TRUE_COLOR)
        }),
        history,
        ..MemoryStorage::new()
    };
    Harness::with(storage, TRUE_COLOR, size.0, size.1)
}

fn played() -> HistoryRow {
    HistoryRow::finished(
        1,
        Variant::Klondike(DrawCount::One),
        7,
        Outcome::Won,
        60_000,
    )
}

/// What the player can observe: the screen, the modal, quitting and the drawn text.
pub(super) fn observed(h: &mut Harness) -> String {
    let text = h.text();
    format!(
        "{:?}|{:?}|{}|{text}",
        h.app.screen(),
        h.app.modal(),
        h.app.should_quit()
    )
}

/// The drawn label of a key line entry: its primary key and the label of its screen.
fn key_label((action, label): KeyHint) -> String {
    let key = primary_key(action).unwrap_or_default();
    format!("{key} {}", t(label))
}

/// Clicks each `(action, drawn text)` on a fresh harness made by `setup` and compares the result
/// with the same fresh harness after the primary key of the action.
fn assert_clicks_match_keys(
    locale: Locale,
    setup: &dyn Fn(Locale) -> Harness,
    buttons: &[(Action, String)],
    context: &str,
) {
    for (action, text) in buttons {
        let mut by_key = setup(locale);
        let mut by_click = setup(locale);
        let Some((column, row)) = by_click.find(text) else {
            panic!("{context} ({locale:?}): {text:?} is not drawn");
        };
        let Some(key) = primary_key_event(*action) else {
            panic!("{context}: {action:?} has no key");
        };
        by_key.send(Input::Key(key));
        by_click.click(column + 1, row);
        assert_eq!(
            observed(&mut by_click),
            observed(&mut by_key),
            "{context} ({locale:?}): clicking {text:?} differs from its key"
        );
    }
}

pub(super) fn each_locale(mut check: impl FnMut(Locale)) {
    for locale in Locale::offered() {
        set_locale(locale);
        check(locale);
    }
    set_locale(Locale::EnUs);
}

fn buttons_of(hints: &[KeyHint]) -> Vec<(Action, String)> {
    hints
        .iter()
        .map(|hint| (hint.0, key_label(*hint)))
        .collect()
}

#[test]
fn every_button_of_the_main_menu_does_what_its_key_does() {
    each_locale(|locale| {
        let with_offer = |locale| harness(locale, Vec::new());
        let without_tab: Vec<KeyHint> = MENU_FOOTER
            .into_iter()
            .filter(|(action, _)| *action != Action::Nav(Nav::FocusNext))
            .collect();
        assert_clicks_match_keys(
            locale,
            &with_offer,
            &buttons_of(&without_tab),
            "main menu with offer",
        );
        let without_offer = |locale| {
            let storage = MemoryStorage {
                settings: Some(Settings {
                    locale,
                    low_vision_offered: true,
                    ..Settings::for_caps(&TRUE_COLOR)
                }),
                ..MemoryStorage::new()
            };
            Harness::with(storage, TRUE_COLOR, SIZE.0, SIZE.1)
        };
        assert_clicks_match_keys(
            locale,
            &without_offer,
            &buttons_of(&MENU_FOOTER),
            "main menu",
        );
    });
}

#[test]
fn every_button_of_the_game_selection_does_what_its_key_does() {
    each_locale(|locale| {
        let setup = |locale| {
            let mut h = harness(locale, Vec::new());
            h.app.apply(Effect::Goto(Screen::GameSelect));
            h
        };
        let buttons = buttons_of(&SELECT_FOOTER);
        assert_clicks_match_keys(locale, &setup, &buttons, "game selection");
    });
}

#[test]
fn every_button_of_the_game_list_of_a_new_game_from_seed_does_what_its_key_does() {
    each_locale(|locale| {
        let setup = |locale| {
            let mut h = harness(locale, Vec::new());
            h.press(KeyCode::Down);
            h.press(KeyCode::Enter);
            h
        };
        let mut hints = SELECT_FOOTER;
        hints[0] = (Action::Nav(Nav::Select), "menu.footer.seed_options");
        let buttons = buttons_of(&hints);
        assert_clicks_match_keys(locale, &setup, &buttons, "game list of a seed");
    });
}

#[test]
fn every_button_of_the_seed_screen_does_what_its_key_does() {
    each_locale(|locale| {
        let options = |locale| {
            let mut h = harness(locale, Vec::new());
            h.press(KeyCode::Down);
            h.press(KeyCode::Enter);
            h.press(KeyCode::Enter);
            h
        };
        let open = [
            (Action::Nav(Nav::Select), "menu.footer.open"),
            (Action::Nav(Nav::Back), "help.action.back"),
        ];
        assert_clicks_match_keys(locale, &options, &buttons_of(&open), "seed options");
        let levels = |locale| {
            let mut h = options(locale);
            for _ in 0..3 {
                h.press(KeyCode::Down);
            }
            h.press(KeyCode::Enter);
            h
        };
        let play = [
            (Action::Nav(Nav::Select), "menu.footer.play"),
            (Action::Nav(Nav::Back), "help.action.back"),
        ];
        assert_clicks_match_keys(locale, &levels, &buttons_of(&play), "difficulty levels");
    });
}

#[test]
fn every_button_of_the_settings_does_what_its_key_does() {
    each_locale(|locale| {
        let setup = |locale| {
            let mut h = harness(locale, Vec::new());
            h.app.apply(Effect::Goto(Screen::Settings));
            h
        };
        let buttons = buttons_of(&SETTINGS_FOOTER);
        assert_clicks_match_keys(locale, &setup, &buttons, "settings");
    });
}

/// The statistics of one game with the focus moved on by `tabs` presses of Tab.
fn stats_after(tabs: usize) -> impl Fn(Locale) -> Harness {
    move |locale| {
        let mut h = harness(locale, vec![played()]);
        h.app.apply(Effect::Goto(Screen::Stats));
        for _ in 0..tabs {
            h.press(KeyCode::Tab);
        }
        h
    }
}

/// From the list, a click on a button does what its key does and differs in the focus alone: the
/// click moves it to the button, the key leaves it on the list.
#[test]
fn every_button_of_the_statistics_does_what_its_key_does() {
    each_locale(|locale| {
        let labelled = |action: Action, label: &str| (action, keyed(action, &t(label)));
        let key_line = [
            labelled(Action::Nav(Nav::FocusNext), "stats.footer_focus"),
            labelled(Action::Nav(Nav::Select), "stats.button.replay"),
            labelled(Action::Nav(Nav::Help), "help.action.help"),
        ];
        assert_clicks_match_keys(locale, &stats_after(0), &key_line, "statistics");
        let buttons = [
            (Action::Stats(StatsCommand::CopySeed), "stats.button.copy"),
            (
                Action::Stats(StatsCommand::CheckWinnable),
                "stats.button.check",
            ),
            (
                Action::Stats(StatsCommand::CheckAllWinnable),
                "stats.button.check_all",
            ),
            (Action::Nav(Nav::Back), "stats.button.back"),
        ];
        for (index, (action, label)) in buttons.into_iter().enumerate() {
            let (_, text) = labelled(action, label);
            let context = format!("{locale:?}: {text:?}");
            let mut by_key = stats_after(0)(locale);
            let mut by_click = stats_after(0)(locale);
            let (column, row) = by_click.find(&text).expect("the button is drawn");
            let key = primary_key_event(action).expect("the button has a key");
            by_key.send(Input::Key(key));
            by_click.click(column + 1, row);
            assert_eq!(by_click.app.screen(), by_key.app.screen(), "{context}");
            if by_key.app.screen() == Screen::Stats {
                let focused = format!("► {text} ◄");
                assert!(by_click.text().contains(&focused), "{context}");
                assert!(!by_key.text().contains(&focused), "{context}");
                for _ in 0..index + 2 {
                    by_key.press(KeyCode::Tab);
                }
            }
            assert_eq!(observed(&mut by_click), observed(&mut by_key), "{context}");
        }
    });
}

#[test]
fn every_button_of_the_achievements_does_what_its_key_does() {
    each_locale(|locale| {
        let setup = |locale| {
            let mut h = harness(locale, Vec::new());
            h.app.apply(Effect::Goto(Screen::Achievements));
            h
        };
        let buttons = [
            (
                Action::Nav(Nav::FocusNext),
                format!(
                    "{} {}",
                    primary_key(Nav::FocusNext).unwrap_or_default(),
                    t("achievements.footer.button")
                ),
            ),
            (
                Action::Nav(Nav::Back),
                format!(
                    "{} {}",
                    primary_key(Nav::Back).unwrap_or_default(),
                    t("achievements.footer.back")
                ),
            ),
            (
                Action::Nav(Nav::Help),
                format!(
                    "{} {}",
                    primary_key(Nav::Help).unwrap_or_default(),
                    t("help.action.help")
                ),
            ),
        ];
        assert_clicks_match_keys(locale, &setup, &buttons, "achievements");
    });
}

#[test]
fn every_button_of_the_board_does_what_its_key_does() {
    each_locale(|locale| {
        let setup = |locale| {
            let mut h = sized(locale, Vec::new(), (129, 40));
            h.app.apply(Effect::Start {
                variant: Variant::Klondike(DrawCount::One),
                seed: Some(7),
                undo_allowed: true,
            });
            h
        };
        let board = [
            (Action::Nav(Nav::Help), "board.action.help"),
            (Action::Nav(Nav::Rules), "board.action.rules"),
            (Action::Board(BoardCommand::Guide), "board.action.guide"),
            (Action::Board(BoardCommand::Options), "board.action.options"),
            (Action::Board(BoardCommand::Pause), "board.action.pause"),
            (Action::Board(BoardCommand::Moves), "board.action.moves"),
            (Action::Nav(Nav::Back), "board.action.menu"),
        ];
        let mut probe = setup(locale);
        let buttons: Vec<(Action, String)> = board
            .iter()
            .map(|(action, key)| {
                let name = primary_key(*action).unwrap_or_default();
                (*action, tf(key, &[("key", &name)]))
            })
            .filter(|(_, text)| probe.find(text).is_some())
            .collect();
        assert!(
            buttons
                .iter()
                .any(|(action, _)| *action == Action::Board(BoardCommand::Options)),
            "the options button is always drawn ({locale:?})"
        );
        assert!(
            buttons
                .iter()
                .any(|(action, _)| *action == Action::Nav(Nav::Back)),
            "the menu button is always drawn ({locale:?})"
        );
        assert_clicks_match_keys(locale, &setup, &buttons, "board");
    });
}

#[test]
fn a_button_under_the_pointer_is_drawn_reversed_and_only_that_one() {
    let mut h = harness(Locale::EnUs, Vec::new());
    let text = key_label((Action::Nav(Nav::Back), "help.action.quit"));
    let Some((column, row)) = h.find(&text) else {
        panic!("{text:?} is not drawn");
    };
    let moved = |column: u16| {
        Input::Mouse(MouseEvent {
            kind: MouseEventKind::Moved,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        })
    };
    let reversed = |h: &mut Harness, column: u16| {
        h.lines();
        h.terminal.backend().buffer()[(column, row)]
            .modifier
            .contains(Modifier::REVERSED)
    };
    assert!(!reversed(&mut h, column + 1));
    h.send(moved(column + 1));
    assert!(reversed(&mut h, column + 1));
    let Some((help_column, _)) = h.find(&key_label((Action::Nav(Nav::Help), "help.action.help")))
    else {
        panic!("help is not drawn");
    };
    assert!(!reversed(&mut h, help_column + 1));
}

#[test]
fn the_close_button_of_the_guide_window_closes_it_like_its_key() {
    each_locale(|locale| {
        let mut h = sized(locale, Vec::new(), (120, 40));
        h.app.apply(Effect::Start {
            variant: Variant::Klondike(DrawCount::One),
            seed: Some(7),
            undo_allowed: true,
        });
        h.app.apply(Effect::Board(BoardCommand::Guide.into()));
        assert!(matches!(h.app.modal(), Some(crate::Modal::Guide(_))));
        let close = tf(
            "board.guide.window_close",
            &[
                ("key", &primary_key(BoardCommand::Guide).unwrap_or_default()),
                ("back", &primary_key(Nav::Back).unwrap_or_default()),
            ],
        );
        let Some((column, row)) = h.find(&close) else {
            panic!("{close:?} is not drawn in the guide window ({locale:?})");
        };
        h.click(column + 1, row);
        assert!(h.app.modal().is_none(), "{locale:?}");
    });
}

/// The position of `text` on the first drawn row that also contains `line`.
fn find_on_line(h: &mut Harness, line: &str, text: &str) -> Option<(u16, u16)> {
    h.lines().iter().enumerate().find_map(|(row, drawn)| {
        if !drawn.contains(line) {
            return None;
        }
        let byte = drawn.find(text)?;
        Some((
            u16::try_from(crate::text::width(&drawn[..byte])).ok()?,
            u16::try_from(row).ok()?,
        ))
    })
}

/// Like [`assert_clicks_match_keys`], for buttons inside a window: each `(action, text, line)`
/// is found on the drawn row that contains `line`.
fn assert_window_buttons_match_keys(
    locale: Locale,
    setup: &dyn Fn(Locale) -> Harness,
    buttons: &[(Action, String, String)],
    context: &str,
) {
    for (action, text, line) in buttons {
        let mut by_key = setup(locale);
        let mut by_click = setup(locale);
        let Some((column, row)) = find_on_line(&mut by_click, line, text) else {
            panic!("{context} ({locale:?}): {text:?} is not drawn");
        };
        let Some(key) = primary_key_event(*action) else {
            panic!("{context}: {action:?} has no key");
        };
        by_key.send(Input::Key(key));
        by_click.click(column + 1, row);
        assert_eq!(
            observed(&mut by_click),
            observed(&mut by_key),
            "{context} ({locale:?}): clicking {text:?} differs from its key"
        );
    }
}

/// The main menu with the help window open on its keys tab.
fn help_open(locale: Locale) -> Harness {
    let mut h = harness(locale, Vec::new());
    h.press(KeyCode::Char('?'));
    h
}

/// The help window on its rules tab.
fn rules_tab(locale: Locale) -> Harness {
    let mut h = help_open(locale);
    h.press(KeyCode::Tab);
    h.lines();
    h
}

/// The help window on its command line tab.
fn command_line_tab(locale: Locale) -> Harness {
    let mut h = help_open(locale);
    h.press(KeyCode::Left);
    h
}

#[test]
fn the_keys_tab_buttons_act_like_their_keys() {
    each_locale(|locale| {
        assert!(matches!(
            help_open(locale).app.modal(),
            Some(crate::Modal::Help(_))
        ));
        let close = tf("help.command_line.footer_close", &[("back", "Esc")]);
        let tab = tf("help.command_line.footer_tab", &[("key", "Tab")]);
        let buttons = [
            (Action::Nav(Nav::FocusNext), tab, close.clone()),
            (Action::Nav(Nav::Back), close.clone(), close),
        ];
        assert_window_buttons_match_keys(locale, &help_open, &buttons, "keys tab");
    });
}

#[test]
fn the_rules_tab_buttons_act_like_their_keys() {
    each_locale(|locale| {
        let close = tf("help.command_line.footer_close", &[("back", "Esc")]);
        let tab = tf("help.command_line.footer_tab", &[("key", "Tab")]);
        let buttons = [
            (Action::Nav(Nav::FocusNext), tab, close.clone()),
            (Action::Nav(Nav::Back), close.clone(), close),
        ];
        assert_window_buttons_match_keys(locale, &rules_tab, &buttons, "rules tab");
    });
}

#[test]
fn the_command_line_tab_buttons_act_like_their_keys() {
    each_locale(|locale| {
        let close = tf("help.command_line.footer_close", &[("back", "Esc")]);
        let tab = tf("help.command_line.footer_tab", &[("key", "Tab")]);
        let buttons = [
            (Action::Nav(Nav::FocusNext), tab, close.clone()),
            (Action::Nav(Nav::Back), close.clone(), close),
        ];
        assert_window_buttons_match_keys(locale, &command_line_tab, &buttons, "command line tab");
    });
}
