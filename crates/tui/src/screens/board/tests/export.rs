//! The export from the board: the key, the two mouse ways, the status line that names the file and
//! a failure that leaves the game running.

use oxysol_core::{DrawCount, ScorpionRules, Variant};
use ratatui::crossterm::event::KeyCode;

use super::finish::{KLONDIKE_SEED, at_forced_win};
use super::*;
use crate::Modal;
use crate::action::{BoardCommand, BoardInput};
use crate::effect::Effect;
use crate::export::{ExportFormat, ExportView};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::settings::Settings;
use crate::test_support::{PLAIN, both_panels};
use crate::widgets::controls::keys::labelled;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SEED: u64 = 5;
const STANDARD: (u16, u16) = (130, 40);
const WIDE: (u16, u16) = (200, 40);
const COMPACT: (u16, u16) = (100, 30);
/// The columns the status line keeps for its text: the event row's 42 cells minus the 2-cell sign.
const EVENT_CELLS: usize = 40;
const FOLDER: &str = "~/AppData/Roaming/oXyFlow/oXySol/snapshots";
const SHOWN: &str =
    "Saved ~/AppData/Roaming/oXyFlow/oXySol/snapshots/klondike_one-20261212-101530.json";
const FOLDER_SHOWN: &str = "Saved in ~/AppData/Roaming/oXyFlow/oXySol/snapshots";

fn game_at(size: (u16, u16)) -> Harness {
    let storage = MemoryStorage {
        settings: Some(both_panels()),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, size.0, size.1);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn now_row(h: &mut Harness) -> String {
    h.lines()
        .into_iter()
        .find(|line| line.trim_start().starts_with("Now: "))
        .unwrap_or_default()
}

fn exports(h: &Harness) -> Vec<crate::test_doubles::ExportedGame> {
    h.exporter.borrow().exports.clone()
}

#[test]
fn the_export_key_writes_the_player_json_and_the_now_row_names_the_file() {
    let mut h = game_at(WIDE);
    h.type_char('x');
    let written = exports(&h);
    assert_eq!(written.len(), 1, "one export for one press");
    assert_eq!(written[0].game, "klondike_one");
    assert_eq!(written[0].view, ExportView::Player);
    assert_eq!(written[0].format, ExportFormat::Json);
    let now = now_row(&mut h);
    assert!(now.contains(SHOWN), "{now}");
}

#[test]
fn the_export_key_sends_the_view_and_format_from_the_settings() {
    let mut h = game_at(STANDARD);
    let settings = Settings {
        export_view: ExportView::Full,
        export_format: ExportFormat::Toml,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(settings));
    h.type_char('x');
    let written = exports(&h);
    assert_eq!(written.len(), 1, "one export for one press");
    assert_eq!(written[0].view, ExportView::Full);
    assert_eq!(written[0].format, ExportFormat::Toml);
}

#[test]
fn a_refusal_of_the_moves_panel_replaces_the_export_note() {
    let mut h = game_at(STANDARD);
    for _ in 0..20 {
        h.press(KeyCode::Tab);
        if board(&h).panel_focus.is_some() {
            break;
        }
    }
    assert!(board(&h).panel_focus.is_some(), "the panel has the focus");
    h.type_char('x');
    assert!(now_row(&mut h).contains(FOLDER_SHOWN));
    for _ in 0..20 {
        let index = board(&h).panel_focus.unwrap_or_default();
        let inactive = board(&h)
            .move_entries()
            .get(index)
            .is_some_and(|entry| !entry.active);
        if inactive {
            break;
        }
        h.press(KeyCode::Down);
    }
    assert!(now_row(&mut h).contains(FOLDER_SHOWN));
    h.press(KeyCode::Enter);
    let now = now_row(&mut h);
    assert!(now.contains(&*t("board.status.not_possible")), "{now}");
    assert!(!now.contains("Saved"), "{now}");
}

#[test]
fn a_solver_answer_replaces_the_export_note() {
    let mut h = super::winnable::crowded(
        Locale::EnUs,
        crate::solver::Proof::Winnable,
        crate::solver::Proof::Unwinnable,
    );
    h.solver.borrow_mut().held = true;
    super::winnable::ask_after_a_move(&mut h);
    h.type_char('x');
    assert!(now_row(&mut h).contains(FOLDER_SHOWN));
    h.solver.borrow_mut().release(2);
    h.send(crate::input::Input::Tick);
    let now = now_row(&mut h);
    assert!(now.contains(&*t("board.status.winnable_here_no")), "{now}");
    assert!(!now.contains("Saved"), "{now}");
}

#[test]
fn a_click_on_the_export_row_of_the_side_panel_writes_the_export_at_130_by_40() {
    let mut h = game_at(STANDARD);
    assert!(
        board(&h).chrome().guide.is_some() && board(&h).chrome().moves.is_some(),
        "both panels are open at 130 columns"
    );
    let Some((column, row)) = h.find("• Export the game") else {
        unreachable!("the side panel lists the export row at 130 columns");
    };
    h.click(column + 1, row);
    assert_eq!(exports(&h).len(), 1);
}

#[test]
fn the_export_row_is_drawn_at_every_interface_size() {
    for size in crate::settings::InterfaceSize::ALL {
        let mut h = game_at((size.scale().chrome.standard_min_width, 40));
        let settings = crate::settings::Settings {
            interface_size: size,
            ..h.app.settings().clone()
        };
        h.app.apply(Effect::Apply(settings));
        h.lines();
        assert!(
            h.text().contains("• Export the game"),
            "{size:?} at {} columns",
            size.scale().chrome.standard_min_width
        );
    }
    let mut tall = game_at((200, 60));
    tall.lines();
    assert!(tall.text().contains("• Export the game"), "the tall panel");
}

#[test]
fn a_click_on_the_export_row_of_the_moves_window_writes_the_export_at_100_by_30() {
    let mut h = game_at(COMPACT);
    assert!(
        h.text().contains("v: moves"),
        "the Do row offers the window button at 100 columns"
    );
    h.type_char('v');
    assert!(matches!(h.app.modal(), Some(Modal::Moves(_))));
    let Some((column, row)) = h.find("• Export the game") else {
        unreachable!("the window lists the export row at 100 columns");
    };
    h.click(column + 1, row);
    assert_eq!(exports(&h).len(), 1);
    h.press(KeyCode::Esc);
    let now = now_row(&mut h);
    assert!(now.contains(FOLDER_SHOWN), "{now}");
}

#[test]
fn a_narrow_row_keeps_the_whole_folder_and_drops_the_long_file_name() {
    let scorpion = Variant::Scorpion(ScorpionRules::ThreeBlindMice);
    let mut h = Harness::with(MemoryStorage::default(), TRUE_COLOR, COMPACT.0, COMPACT.1);
    h.app.apply(Effect::Start {
        variant: scorpion,
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.lines();
    h.type_char('x');
    let now = now_row(&mut h);
    assert!(now.contains(FOLDER_SHOWN), "{now}");
    assert!(!now.contains("scorpion_three_blind_mice"), "{now}");
    assert!(!now.contains(".json"), "{now}");
}

#[test]
fn the_ascii_mode_shows_the_whole_folder_message() {
    let scorpion = Variant::Scorpion(ScorpionRules::ThreeBlindMice);
    let mut h = Harness::with(MemoryStorage::default(), PLAIN, COMPACT.0, COMPACT.1);
    h.app.apply(Effect::Start {
        variant: scorpion,
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.lines();
    h.type_char('x');
    let now = now_row(&mut h);
    assert!(now.contains(FOLDER_SHOWN), "{now}");
    assert!(now.is_ascii(), "{now}");
}

#[test]
fn the_export_key_works_in_every_locale_in_ascii_and_high_contrast_at_100_by_30() {
    for locale in Locale::offered() {
        for (caps, theme) in [
            (PLAIN, crate::theme::ThemeId::Dark),
            (TRUE_COLOR, crate::theme::ThemeId::HighContrast),
        ] {
            set_locale(locale);
            let settings = Settings {
                locale,
                theme,
                ..Settings::for_caps(&caps)
            };
            let storage = MemoryStorage {
                settings: Some(settings),
                ..MemoryStorage::default()
            };
            let mut h = Harness::with(storage, caps, 100, 30);
            h.app.apply(Effect::Start {
                variant: KLONDIKE,
                seed: Some(SEED),
                undo_allowed: true,
            });
            h.type_char('x');
            assert_eq!(exports(&h).len(), 1, "{locale:?} {caps:?}");
            let text = h.text();
            let line = text
                .lines()
                .find(|line| {
                    line.contains("Saved") || line.contains("snap") || line.contains(FOLDER)
                })
                .unwrap_or(&text);
            let message = tf("board.status.exported_folder", &[("folder", FOLDER)]);
            assert!(text.contains(&*message), "{locale:?} {caps:?}: {line}");
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_failed_export_says_so_within_the_row_in_every_locale_and_the_game_goes_on() {
    for locale in Locale::offered() {
        set_locale(locale);
        let mut h = game_at(COMPACT);
        h.exporter.borrow_mut().failing = true;
        h.type_char('x');
        let now = now_row(&mut h);
        let message = t("board.status.export_failed");
        assert!(now.contains(&*message), "{locale:?}: {now}");
        assert!(
            message.chars().count() < EVENT_CELLS,
            "{locale:?}: {} cells",
            message.chars().count()
        );
        assert!(
            now.chars().count() <= usize::from(COMPACT.0),
            "{locale:?}: {now}"
        );
        h.type_char('s');
        assert!(
            h.text().contains("Moves: 1"),
            "{locale:?}: the game goes on"
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_x_key_does_nothing_while_a_dialog_holds_the_keys() {
    let mut h = game_at(STANDARD);
    h.type_char('p');
    assert!(
        matches!(h.app.modal(), Some(Modal::Text(_))),
        "pause is open"
    );
    h.type_char('x');
    assert!(exports(&h).is_empty(), "a dialog keeps the key");
}

#[test]
fn on_the_win_dialog_x_still_mutes_and_writes_no_export() {
    let (mut h, _, _) = at_forced_win(KLONDIKE, KLONDIKE_SEED, false);
    h.type_char('f');
    assert!(
        matches!(h.app.modal(), Some(Modal::Win(_))),
        "the game is won"
    );
    let mute = labelled("x", &t("common.dialog.win_mute_now"));
    assert!(h.text().contains(&*mute), "{}", h.text());
    h.type_char('x');
    assert!(exports(&h).is_empty(), "the win dialog keeps its own x");
    let muted = t("common.dialog.win_muted_now");
    assert!(h.text().contains(&*muted), "{}", h.text());
}

#[test]
fn the_export_key_is_bound_to_x_on_the_board_and_nowhere_else_uses_x() {
    let mut binds = 0;
    for binding in crate::input::KEY_TABLE {
        let uses_x = binding
            .keys
            .iter()
            .any(|key| key == &crate::input::KeySpec::ch('x'));
        if binding.action == crate::action::Action::Board(BoardCommand::Export) {
            binds += 1;
            assert_eq!(binding.keys[0].display(), "x");
            assert!(binding.scope.matches(crate::action::Screen::Board));
        } else {
            assert!(!uses_x, "{:?} also uses x", binding.action);
        }
    }
    assert_eq!(binds, 1);
}

#[test]
fn a_board_without_a_game_writes_no_export() {
    let mut board = BoardScreen::new(crate::clock::Instant::now());
    assert_eq!(
        board.dispatch(BoardInput::Command(BoardCommand::Export)),
        Effect::None
    );
}
