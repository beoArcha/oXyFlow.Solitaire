//! Tests of startup summary logging and fallback warnings in `App::new`.

use oxysol_core::{FreeCellRules, Session, Variant};
use tracing::Level;

use crate::audio::AudioStatus;
use crate::settings::Settings;
use crate::settings::defaults::sound::TIMBRE;
use crate::storage::memory::MemoryStorage;
use crate::storage::{GameId, SavedGame};
use crate::test_support::{Harness, TRUE_COLOR, capture_logs};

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
        game: Some(SavedGame {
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
