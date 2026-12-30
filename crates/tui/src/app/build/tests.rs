//! Tests of startup summary logging and fallback warnings in `App::new`.

use oxysol_core::{FreeCellRules, Session, Variant};
use tracing::Level;

use crate::app::{App, Deps, DisplayDeps};
use crate::audio::{AudioStatus, NullAudio};
use crate::clipboard::NullClipboard;
use crate::clock::{Clock, VirtualClock};
use crate::export::NullExporter;
use crate::glyphs::GlyphMode;
use crate::screens::board::BoardScreen;
use crate::settings::Settings;
use crate::settings::defaults::sound::TIMBRE;
use crate::solver::NullSolver;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, SavedGame};
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, capture_logs, sound_styles};
use crate::theme::UserTheme;

#[test]
fn startup_summary_logs_audio_terminal_font_and_saved_game_absence() {
    let events = capture_logs(|| {
        let _h = Harness::new();
    });

    let summary = events
        .iter()
        .find(|e| e.level == Level::INFO && e.message.contains("startup state ready"))
        .expect("startup summary event");
    assert_eq!(summary.field("saved_game"), Some("false"));
    assert_eq!(
        summary.field("audio_status"),
        Some(format!("{:?}", AudioStatus::Ready).as_str())
    );
    assert!(summary.field("terminal").is_some(), "{summary:?}");
    assert!(summary.field("glyph_mode").is_some(), "{summary:?}");
    assert!(summary.field("card_font").is_some(), "{summary:?}");
}

#[test]
fn startup_summary_reports_present_saved_game_details() {
    let record = Session::new(Variant::FreeCell(FreeCellRules::Classic), 42).record();
    let storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(7),
            record,
            elapsed_ms: 1_000,
            undo_allowed: true,
        }),
        ..MemoryStorage::new()
    };

    let events = capture_logs(|| {
        let _h = Harness::with(storage, TRUE_COLOR, 120, 40);
    });

    let summary = events
        .iter()
        .find(|e| e.level == Level::INFO && e.message.contains("startup state ready"))
        .expect("startup summary event");
    assert_eq!(summary.field("saved_game"), Some("true"));
    assert!(
        summary
            .field("saved_variant")
            .is_some_and(|v| v.contains("FreeCell")),
        "{summary:?}"
    );
}

#[test]
fn missing_sound_style_falls_back_with_warning() {
    let settings = Settings {
        sound_style: "retired-style".to_owned(),
        ..Settings::default()
    };
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::new()
    };

    let events = capture_logs(|| {
        let _h = Harness::with(storage, TRUE_COLOR, 120, 40);
    });

    let warn = events
        .iter()
        .find(|e| e.level == Level::WARN && e.message.contains("saved sound style is missing"))
        .expect("sound style fallback warning");
    assert_eq!(warn.field("requested"), Some("retired-style"));
    assert_eq!(warn.field("fallback"), Some(TIMBRE));
}

#[test]
fn missing_card_styles_fall_back_with_warnings() {
    let settings = Settings {
        front_style: "gone-front".to_owned(),
        back_style: "gone-back".to_owned(),
        ..Settings::default()
    };
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::new()
    };

    let events = capture_logs(|| {
        let _h = Harness::with(storage, TRUE_COLOR, 120, 40);
    });

    let front = events
        .iter()
        .find(|e| {
            e.level == Level::WARN
                && e.message.contains("saved card style is missing")
                && e.field("kind") == Some("front")
        })
        .expect("front style fallback warning");
    let back = events
        .iter()
        .find(|e| {
            e.level == Level::WARN
                && e.message.contains("saved card style is missing")
                && e.field("kind") == Some("back")
        })
        .expect("back style fallback warning");
    assert_eq!(front.field("requested"), Some("gone-front"));
    assert_eq!(back.field("requested"), Some("gone-back"));
}

/// What the reader makes of a save that names nothing.
fn read_from_an_empty_save() -> Settings {
    toml::from_str("").expect("an empty save reads")
}

fn played_and_cleared() -> MemoryStorage {
    let mut storage = MemoryStorage::new();
    storage
        .counters
        .set(oxysol_core::achievements::keys::GAMES_STARTED, 1);
    storage
}

fn with_history() -> MemoryStorage {
    MemoryStorage {
        history: vec![HistoryRow::open(1, Variant::Golf, 7)],
        ..MemoryStorage::new()
    }
}

#[test]
fn an_upgrade_without_stored_settings_keeps_the_older_values() {
    let old = read_from_an_empty_save();
    assert!(!old.audio.game_music.enabled && !old.audio.menu_music.enabled && old.moves_panel);
    for storage in [with_history(), played_and_cleared()] {
        let h = Harness::with(storage, TRUE_COLOR, 120, 40);
        assert_eq!(h.app.settings(), &old);
        assert_eq!(h.storage.borrow().settings.as_ref(), Some(&old));
    }
    let plain = Harness::with(with_history(), PLAIN, 120, 40);
    assert_eq!(plain.app.settings().glyph_mode, GlyphMode::Ascii);
}

#[test]
fn a_new_player_keeps_the_new_defaults_after_the_first_game() {
    let first = Harness::new();
    let new = Settings::for_caps(&TRUE_COLOR);
    assert_eq!(first.app.settings(), &new);
    let settings = first.storage.borrow().settings.clone();
    assert_eq!(settings.as_ref(), Some(&new));
    let storage = MemoryStorage {
        settings,
        ..with_history()
    };
    let second = Harness::with(storage, TRUE_COLOR, 120, 40);
    assert_eq!(second.app.settings(), &new);
}

#[test]
fn app_and_a_new_board_take_the_time_from_the_caller() {
    let base = crate::clock::Instant::now();
    let clock = VirtualClock::from_instant(base);
    let board = BoardScreen::new(clock.now());
    assert_eq!(board.work_now(), base);

    let app = App::new(
        Deps {
            storage: Box::new(MemoryStorage::new()),
            audio: Box::new(NullAudio::new(AudioStatus::NotBuilt)),
            clipboard: Box::new(NullClipboard),
            exporter: Box::new(NullExporter),
            caps: TRUE_COLOR,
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
            version: crate::test_support::TEST_VERSION,
            zone: crate::app::Zone::Utc,
            catalog: oxysol_core::Catalog::STANDARD,
        },
        clock.now(),
    );
    assert_eq!(app.now(), base);
    assert_eq!(app.board().work_now(), base);
}
