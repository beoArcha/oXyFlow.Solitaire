use super::*;
use crate::action::{Action, BoardCommand, BoardInput, Nav};
use crate::audio::AudioSettings;
use crate::dialog::DialogRequest;
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale};
use crate::input::Input;
use crate::settings::{ColorMode, GlyphMode};
use crate::storage::SavedGame;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::ThemeId;
use crate::widgets::overlay::TextDialog;
use oxysol_core::{DrawCount, Session, Variant};
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseEvent, MouseEventKind};

const FIRST_VARIANT: Variant = Variant::Klondike(DrawCount::One);

fn saved_game(variant: Variant, seed: u64) -> SavedGame {
    SavedGame {
        id: crate::storage::GameId(7),
        record: Session::new(variant, seed).record(),
        elapsed_ms: 90_000,
        undo_allowed: true,
    }
}

#[test]
fn starting_a_game_uses_the_injected_seed_and_records_it() {
    let mut h = Harness::new();
    h.start_first_game();
    assert_eq!(h.app.screen(), Screen::Board);
    let session = h.app.board().session();
    assert!(session.is_some_and(|s| s.variant() == FIRST_VARIANT && s.seed() == 42));
    let history = h.storage.borrow().history.clone();
    assert_eq!(history.len(), 1);
    assert_eq!((history[0].variant, history[0].seed), (FIRST_VARIANT, 42));
    assert!(h.text().contains("Klondike, Draw 1 | seed 42 | Time 0:00"));
}

#[test]
fn every_variant_can_be_started_from_the_list() {
    for variant in Variant::ALL {
        let mut h = Harness::new();
        h.press(KeyCode::Enter);
        h.focus_game_variant(variant);
        h.press(KeyCode::Enter);
        let session = h.app.board().session();
        assert!(
            session.is_some_and(|s| s.variant() == variant),
            "{variant:?}"
        );
    }
}

#[test]
fn a_game_that_cannot_be_recorded_still_starts_with_an_alert() {
    let mut h = Harness::new();
    h.storage.borrow_mut().failing = true;
    h.start_first_game();
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Alert { .. }))
    ));
    assert!(h.app.board().game_id().is_none());
    assert!(h.text().contains("Saving to the database failed"));
}

#[test]
fn the_clock_runs_on_the_board_and_stops_in_modals() {
    let mut h = Harness::new();
    h.start_first_game();
    h.advance(65);
    assert!(h.text().contains("seed 42 | Time 1:05"));
    h.type_char('?');
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    h.advance(30);
    h.press(KeyCode::Esc);
    h.advance(5);
    assert!(h.text().contains("seed 42 | Time 1:10"));
}

#[test]
fn leaving_the_board_stops_the_clock() {
    let mut h = Harness::new();
    h.start_first_game();
    h.advance(10);
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(!h.app.board().clock_running());
}

#[test]
fn help_modal_takes_input_and_closes_on_escape() {
    let mut h = Harness::new();
    h.type_char('?');
    assert!(h.text().contains("Help"));
    h.press(KeyCode::Down);
    assert!(h.app.modal().is_some());
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
}

#[test]
fn a_confirm_modal_applies_its_effect_only_after_yes() {
    let mut h = Harness::new();
    h.app.apply(Effect::Open(DialogRequest::confirm(
        "common.dialog.confirm_title",
        Effect::Quit,
    )));
    assert!(h.text().contains("No"));
    h.press(KeyCode::Enter);
    assert!(!h.app.should_quit());
    h.app.apply(Effect::Open(DialogRequest::confirm(
        "common.dialog.confirm_title",
        Effect::Quit,
    )));
    h.press(KeyCode::Left);
    h.press(KeyCode::Enter);
    assert!(h.app.should_quit());
}

#[test]
fn color_vision_applies_to_the_whole_app_theme() {
    let mut h = Harness::new();
    let settings = Settings {
        color_vision: crate::settings::ColorVision::Monochrome,
        ..Settings::default()
    };
    h.app.apply(Effect::Apply(settings.clone()));
    let expected = crate::theme::Theme::new(settings.theme, settings.color_depth(&h.app.view.caps))
        .with_color_vision(settings.color_vision);
    assert_eq!(h.app.view.theme, expected);
    h.app.apply(Effect::Apply(Settings::default()));
    assert_eq!(
        h.app
            .view
            .theme
            .with_color_vision(crate::settings::ColorVision::Normal),
        h.app.view.theme
    );
}

#[test]
fn applying_settings_saves_them_and_reconfigures_theme_language_and_audio() {
    let mut h = Harness::new();
    let mut settings = Settings {
        locale: Locale::PlPl,
        theme: ThemeId::HighContrast,
        glyph_mode: GlyphMode::Ascii,
        color_mode: ColorMode::Ansi16,
        ..Settings::default()
    };
    settings.audio.master = 30;
    h.app.apply(Effect::Apply(settings.clone()));
    assert_eq!(h.app.settings(), &settings);
    assert_eq!(h.storage.borrow().settings.as_ref(), Some(&settings));
    assert_eq!(h.app.view.theme.id(), ThemeId::HighContrast);
    assert_eq!(
        h.app.view.glyphs,
        Glyphs::styled(GlyphMode::Ascii, "international", "lattice")
    );
    assert_eq!(
        h.app.view.theme.color(crate::theme::Token::Text),
        ratatui::style::Color::White
    );
    assert_eq!(i18n::locale(), Locale::PlPl);
    let configured = h.audio.borrow().configured.clone();
    let last: Option<&AudioSettings> = configured.last();
    assert!(last.is_some_and(|a| a.audio.master == 30));
}

#[test]
fn startup_configures_the_audio_once() {
    let h = Harness::new();
    assert_eq!(h.audio.borrow().configured.len(), 1);
}

#[test]
fn stored_settings_are_loaded_at_startup() {
    let stored = Settings {
        theme: ThemeId::Light,
        ..Settings::default()
    };
    let storage = MemoryStorage {
        settings: Some(stored.clone()),
        ..MemoryStorage::new()
    };
    let h = Harness::with(storage, TRUE_COLOR, 120, 40);
    assert_eq!(h.app.settings(), &stored);
}

#[test]
fn a_failing_save_keeps_the_setting_and_alerts() {
    let mut h = Harness::new();
    h.storage.borrow_mut().failing = true;
    let settings = Settings {
        theme: ThemeId::Light,
        ..Settings::default()
    };
    h.app.apply(Effect::Apply(settings.clone()));
    assert_eq!(h.app.settings(), &settings);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Alert { .. }))
    ));
}

#[test]
fn an_alert_waiting_behind_a_dialog_that_opens_another_waits_for_the_second() {
    let mut h = Harness::new();
    h.start_first_game();
    h.type_char('s');
    h.app.apply(Effect::Open(DialogRequest::Pause));
    h.storage.borrow_mut().failing = true;
    let settings = Settings {
        theme: ThemeId::Light,
        ..Settings::default()
    };
    h.app.apply(Effect::Apply(settings));
    assert!(
        matches!(h.app.modal(), Some(Modal::Text(TextDialog::Pause { .. }))),
        "{}",
        h.text()
    );
    h.press(KeyCode::Right);
    h.press(KeyCode::Enter);
    assert!(
        matches!(h.app.modal(), Some(Modal::Text(TextDialog::Confirm { .. }))),
        "{}",
        h.text()
    );
    h.press(KeyCode::Esc);
    assert!(
        matches!(
            h.app.modal(),
            Some(Modal::Text(TextDialog::Alert {
                message: "common.error.storage"
            }))
        ),
        "{}",
        h.text()
    );
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none(), "{}", h.text());
}

#[test]
fn unreadable_storage_at_startup_opens_an_alert_and_uses_defaults() {
    let storage = MemoryStorage {
        failing: true,
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    assert_eq!(h.app.settings(), &Settings::for_caps(&TRUE_COLOR));
    assert!(h.text().contains("Stored settings could not be read"));
    h.press(KeyCode::Enter);
    assert!(h.text().contains("saved game could not be restored"));
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
}

#[test]
fn a_saved_game_can_be_resumed() {
    let storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(saved_game(
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            99,
        )),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Resume);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(h.app.board().session().is_some_and(|s| s.seed() == 99));
    assert_eq!(h.app.board().game_id(), Some(crate::storage::GameId(7)));
    h.advance(1);
    assert!(h.text().contains("FreeCell | seed 99 | Time 1:31"));
}

#[test]
fn an_unrestorable_saved_game_alerts_instead_of_starting() {
    let mut saved = saved_game(Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 99);
    saved.record.cursor = 5;
    let storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(saved),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Resume);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Alert { .. }))
    ));
}

#[test]
fn a_typed_seed_bypasses_the_seed_source() {
    let mut h = Harness::new();
    h.app.apply(Effect::Start {
        variant: Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        seed: Some(7),
        undo_allowed: true,
    });
    assert!(h.app.board().session().is_some_and(|s| s.seed() == 7));
    h.app.apply(Effect::Start {
        variant: Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        seed: None,
        undo_allowed: true,
    });
    assert!(h.app.board().session().is_some_and(|s| s.seed() == 42));
}

fn hover_at(h: &mut Harness, column: u16, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Moved,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

#[test]
fn a_window_hides_the_language_tooltip_until_the_next_hover_or_focus() {
    let mut h = Harness::new();
    let name = h.app.settings().locale.own_name();
    let Some((column, row)) = h.find("▀") else {
        panic!("the language selector is not drawn");
    };
    hover_at(&mut h, column + 2, row);
    assert!(h.text().contains(name));
    h.type_char('?');
    assert!(h.app.modal().is_some());
    assert!(!h.text().contains(name));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert!(!h.text().contains(name));
    hover_at(&mut h, column + 2, row);
    assert!(h.text().contains(name));
}

#[test]
fn a_window_hides_the_language_tooltip_shown_by_keyboard_focus_too() {
    let mut h = Harness::new();
    let name = h.app.settings().locale.own_name();
    h.press(KeyCode::BackTab);
    assert!(h.text().contains(name));
    h.type_char('?');
    assert!(!h.text().contains(name));
    h.press(KeyCode::Esc);
    assert!(!h.text().contains(name));
    h.press(KeyCode::BackTab);
    assert!(h.text().contains(name));
}

#[test]
fn entering_and_leaving_the_board_updates_audio_in_game_state() {
    use crate::app::DisplayDeps;
    use crate::audio::{Audio, AudioChannel, AudioStatus};
    use crate::caps::TerminalCaps;
    use crate::clipboard::NullClipboard;
    use crate::export::NullExporter;
    use crate::solver::NullSolver;
    use crate::storage::memory::MemoryStorage;
    use crate::test_support::{TEST_VERSION, sound_styles};
    use crate::theme::UserTheme;

    struct TrackInGame(std::rc::Rc<std::cell::RefCell<Vec<bool>>>);

    impl Audio for TrackInGame {
        fn status(&self) -> AudioStatus {
            AudioStatus::Ready
        }
        fn configure(&mut self, _settings: &AudioSettings) {}
        fn play(&mut self, _cue: crate::audio::SoundCue) {}
        fn stop(&mut self, _channel: AudioChannel) {}
        fn set_in_game(&mut self, in_game: bool) {
            self.0.borrow_mut().push(in_game);
        }
    }

    let states = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut app = App::new(
        Deps {
            storage: Box::new(MemoryStorage::new()),
            audio: Box::new(TrackInGame(std::rc::Rc::clone(&states))),
            clipboard: Box::new(NullClipboard),
            exporter: Box::new(NullExporter),
            caps: TerminalCaps {
                color: crate::caps::ColorDepth::TrueColor,
                unicode: true,
                remote: false,
            },
            seeds: Box::new(|| 1),
            unix_ms: Box::new(|| 0),
            seasons_follow_date: false,
            celebration_seed: 0,
            start_seed: None,
            start_game: None,
            start_locale: None,
            start_ascii: false,
            sound_styles: sound_styles(),
            user_theme: UserTheme::Missing,
            solver: Box::new(NullSolver::default()),
            display: DisplayDeps::none(),
            version: TEST_VERSION,
            zone: crate::app::Zone::Utc,
            catalog: oxysol_core::Catalog::STANDARD,
        },
        crate::clock::Instant::now(),
    );
    assert_eq!(*states.borrow(), vec![false]);
    app.apply(Effect::Start {
        variant: FIRST_VARIANT,
        seed: None,
        undo_allowed: true,
    });
    assert_eq!(*states.borrow(), vec![false, true]);
    app.apply(Effect::Goto(Screen::MainMenu));
    assert_eq!(*states.borrow(), vec![false, true, false]);
}

#[test]
fn apply_runs_at_most_once_per_input() {
    use crate::widgets::moves::MoveEntry;
    use crate::widgets::overlay::MovesWindow;

    let mut h = Harness::new();
    let base = h.app.apply_calls();
    h.press(KeyCode::Down);
    assert_eq!(h.app.apply_calls(), base);

    h.press(KeyCode::Up);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.apply_calls(), base + 1);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.apply_calls(), base + 2);

    let on_board = h.app.apply_calls();
    h.press(KeyCode::Right);
    h.send(Input::Tick);
    assert_eq!(h.app.apply_calls(), on_board);

    h.app
        .open_modal(Modal::Moves(MovesWindow::new(vec![MoveEntry {
            action: BoardInput::Command(BoardCommand::Stock),
            label: "Turn stock".to_owned(),
            key: String::new(),
            active: true,
            reason: None,
        }])));
    let before_button = h.app.apply_calls();
    h.press(KeyCode::Enter);
    assert_eq!(h.app.apply_calls(), before_button + 1);
    assert_eq!(
        h.app
            .board()
            .session()
            .map(oxysol_core::Session::moves_made),
        Some(1)
    );
}

#[test]
fn button_actions_work_without_synthesizing_a_key() {
    use crate::widgets::moves::MoveEntry;
    use crate::widgets::overlay::MovesWindow;
    use ratatui::crossterm::event::MouseButton;

    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h.app.apply(Effect::Board(BoardInput::Nav(Nav::Help)));
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    h.press(KeyCode::Esc);

    h.app
        .open_modal(Modal::Moves(MovesWindow::new(vec![MoveEntry {
            action: BoardInput::Command(BoardCommand::Stock),
            label: "Turn stock".to_owned(),
            key: String::new(),
            active: true,
            reason: None,
        }])));
    h.app.solver.search = Some(crate::app::search::Search::new(
        FIRST_VARIANT,
        oxysol_core::GameOptions::DEFAULT,
        true,
        h.now,
    ));
    let (btn_col, btn_row) = h.find("Turn stock").expect("moves window button");
    h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: btn_col,
        row: btn_row,
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(
        h.app
            .board()
            .session()
            .map(oxysol_core::Session::moves_made),
        Some(1)
    );
}

#[test]
fn seed_entry_footer_play_button_starts_the_game_while_field_is_focused() {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    for ch in "12345".chars() {
        h.type_char(ch);
    }
    let effect = h.app.on_footer_click(Action::Nav(Nav::Select));
    h.app.apply(effect);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(
        h.app.board().session().map(oxysol_core::Session::seed),
        Some(12345)
    );
}

#[test]
fn a_footer_click_for_an_action_without_a_key_reaches_the_screen() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);

    let effect = h
        .app
        .dispatch_footer_action(Action::Board(BoardCommand::Moves), None);
    h.app.apply(effect);
    assert!(matches!(h.app.modal(), Some(Modal::Moves(_))));
}
