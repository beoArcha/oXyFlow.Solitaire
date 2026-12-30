use super::*;
use oxysol_core::{DrawCount, Session};

#[test]
fn settings_and_game_round_trip() {
    let mut storage = MemoryStorage::new();
    assert!(matches!(storage.load_settings(), Ok(None)));
    let settings = Settings::default();
    assert!(storage.save_settings(&settings).is_ok());
    assert!(matches!(storage.load_settings(), Ok(Some(ref s)) if *s == settings));

    let variant = Variant::Klondike(DrawCount::One);
    let saved = SavedGame {
        id: GameId(1),
        record: Session::new(variant, 7).record(),
        elapsed_ms: 1_500,
        undo_allowed: false,
    };
    assert!(storage.save_game(&saved).is_ok());
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == saved));
    assert!(storage.clear_game().is_ok());
    assert!(matches!(storage.load_game(), Ok(None)));
}

#[test]
fn history_rows_get_distinct_ids_and_close() {
    let mut storage = MemoryStorage::new();
    let first = storage.start_game(
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        1,
        oxysol_core::GameOptions::DEFAULT,
        true,
    );
    let second = storage.start_game(
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        2,
        oxysol_core::GameOptions::DEFAULT,
        true,
    );
    let (Ok(first), Ok(second)) = (first, second) else {
        panic!("start_game failed");
    };
    assert_ne!(first, second);
    assert!(storage.finish_game(first, Outcome::Won, 9, 40).is_ok());
    assert_eq!(storage.history[0].finished, Some((Outcome::Won, 9)));
    assert_eq!(storage.history[0].moves, Some(40));
    assert!(
        storage
            .finish_game(GameId(99), Outcome::Won, 9, 40)
            .is_err()
    );
}

#[test]
fn failing_storage_fails_every_call() {
    let mut storage = MemoryStorage {
        failing: true,
        ..MemoryStorage::new()
    };
    assert!(storage.load_settings().is_err());
    assert!(storage.save_settings(&Settings::default()).is_err());
    assert!(storage.load_game().is_err());
    assert!(storage.clear_game().is_err());
    assert!(
        storage
            .start_game(
                Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
                1,
                oxysol_core::GameOptions::DEFAULT,
                true
            )
            .is_err()
    );
    assert!(storage.record_proof(GameId(1), Proof::Winnable).is_err());
    assert!(storage.record_restart(GameId(1)).is_err());
    assert!(
        storage
            .record_assist(GameId(1), AssistCounters::default())
            .is_err()
    );
    assert!(storage.history().is_err());
    assert!(storage.game_counters(GameId(1)).is_err());
    assert!(
        storage
            .best_win(
                Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
                true,
                GameId(1)
            )
            .is_err()
    );
    assert!(storage.clear_history().is_err());
}

#[test]
fn history_lists_rows_oldest_first_with_their_results() {
    let mut storage = MemoryStorage::new();
    let Ok(first) = storage.start_game(
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        1,
        oxysol_core::GameOptions::DEFAULT,
        true,
    ) else {
        panic!("start_game failed");
    };
    assert!(
        storage
            .start_game(
                Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
                2,
                oxysol_core::GameOptions::DEFAULT,
                false
            )
            .is_ok()
    );
    assert!(storage.finish_game(first, Outcome::Won, 9, 40).is_ok());
    let Ok(records) = storage.history() else {
        panic!("history failed");
    };
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].seed, 1);
    assert_eq!(records[0].outcome, Some(Outcome::Won));
    assert_eq!(records[0].moves, Some(40));
    assert!(records[0].undo_allowed);
    assert_eq!(records[1].outcome, None);
    assert!(!records[1].undo_allowed);
}

#[test]
fn a_recorded_proof_shows_in_the_history() {
    let mut storage = MemoryStorage::new();
    let Ok(id) = storage.start_game(
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        1,
        oxysol_core::GameOptions::DEFAULT,
        true,
    ) else {
        panic!("start_game failed");
    };
    assert!(storage.record_proof(id, Proof::Winnable).is_ok());
    assert!(storage.record_proof(GameId(99), Proof::Winnable).is_err());
    let Ok(records) = storage.history() else {
        panic!("history failed");
    };
    assert_eq!(records[0].proof, Some(Proof::Winnable));
}

#[test]
fn recorded_assist_counters_replace_those_of_their_row_only() {
    let mut storage = MemoryStorage::new();
    let (Ok(first), Ok(_)) = (
        storage.start_game(
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            1,
            oxysol_core::GameOptions::DEFAULT,
            true,
        ),
        storage.start_game(
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            2,
            oxysol_core::GameOptions::DEFAULT,
            true,
        ),
    ) else {
        panic!("start_game failed");
    };
    let assist = AssistCounters {
        quick: 7,
        ..AssistCounters::default()
    };
    assert!(
        storage
            .record_assist(first, AssistCounters { quick: 1, ..assist })
            .is_ok()
    );
    assert!(storage.record_assist(first, assist).is_ok());
    let Ok(records) = storage.history() else {
        panic!("history failed");
    };
    assert_eq!(records[0].counters.assist, assist);
    assert_eq!(records[1].counters.assist, AssistCounters::default());
}

#[test]
fn a_recorded_restart_adds_to_the_count_of_its_row_only() {
    let mut storage = MemoryStorage::new();
    let (Ok(first), Ok(second)) = (
        storage.start_game(
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            1,
            oxysol_core::GameOptions::DEFAULT,
            false,
        ),
        storage.start_game(
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            2,
            oxysol_core::GameOptions::DEFAULT,
            false,
        ),
    ) else {
        panic!("start_game failed");
    };
    assert!(storage.record_restart(first).is_ok());
    assert!(storage.record_restart(first).is_ok());
    assert!(storage.record_restart(GameId(99)).is_err());
    let Ok(records) = storage.history() else {
        panic!("history failed");
    };
    assert_eq!(records[0].counters.restarts, 2);
    assert_eq!(records[1].counters, GameCounters::default());
    assert_eq!(records[1].id, second);
}

#[test]
fn clear_history_hides_existing_rows_keeps_saved_game_and_records_new_games() {
    let mut storage = MemoryStorage::new();
    let Ok(first) = storage.start_game(
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        1,
        oxysol_core::GameOptions::DEFAULT,
        true,
    ) else {
        panic!("start_game failed");
    };
    assert!(storage.finish_game(first, Outcome::Won, 9, 40).is_ok());
    assert!(storage.record_proof(first, Proof::Winnable).is_ok());
    let saved = SavedGame {
        id: first,
        record: Session::new(Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 1).record(),
        elapsed_ms: 500,
        undo_allowed: true,
    };
    assert!(storage.save_game(&saved).is_ok());
    assert!(storage.clear_history().is_ok());
    assert!(matches!(storage.history(), Ok(ref rows) if rows.is_empty()));
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == saved));
    assert!(
        storage
            .start_game(
                Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
                2,
                oxysol_core::GameOptions::DEFAULT,
                false
            )
            .is_ok()
    );
    let Ok(records) = storage.history() else {
        panic!("history failed");
    };
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].seed, 2);
}

#[test]
fn memory_storage_keeps_one_deal_per_variant_and_resumes_the_last_played() {
    let mut storage = MemoryStorage::new();
    let klondike = Variant::Klondike(DrawCount::One);
    let spider = Variant::Spider(oxysol_core::SuitCount::One);
    let k_saved = SavedGame {
        id: GameId(1),
        record: Session::new(klondike, 7).record(),
        elapsed_ms: 1_500,
        undo_allowed: true,
    };
    let s_saved = SavedGame {
        id: GameId(2),
        record: Session::new(spider, 9).record(),
        elapsed_ms: 3_000,
        undo_allowed: false,
    };
    assert!(storage.save_game(&k_saved).is_ok());
    assert!(storage.save_game(&s_saved).is_ok());
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == s_saved));
    assert!(matches!(storage.load_saved_game(klondike), Ok(Some(ref g)) if *g == k_saved));
    assert!(matches!(storage.load_saved_game(spider), Ok(Some(ref g)) if *g == s_saved));
    assert_eq!(storage.saved.latest(), Some(&s_saved));

    assert!(storage.clear_saved_game(spider, s_saved.id).is_ok());
    assert!(matches!(storage.load_saved_game(spider), Ok(None)));
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == k_saved));
    assert_eq!(storage.saved.latest(), Some(&k_saved));
}

#[test]
fn memory_storage_does_not_overwrite_or_clear_a_newer_deal_with_an_older_id() {
    let mut storage = MemoryStorage::new();
    let klondike = Variant::Klondike(DrawCount::One);
    let deal_a = SavedGame {
        id: GameId(1),
        record: Session::new(klondike, 10).record(),
        elapsed_ms: 5_000,
        undo_allowed: true,
    };
    let deal_b = SavedGame {
        id: GameId(2),
        record: Session::new(klondike, 20).record(),
        elapsed_ms: 2_000,
        undo_allowed: true,
    };
    assert!(storage.save_game(&deal_a).is_ok());
    assert!(storage.save_game(&deal_b).is_ok());

    let mut deal_a_later = deal_a.clone();
    deal_a_later.elapsed_ms = 12_000;
    assert!(storage.save_game(&deal_a_later).is_ok());
    assert_eq!(storage.saved.get(klondike), Some(&deal_b));

    assert!(storage.clear_saved_game(klondike, deal_a.id).is_ok());
    assert_eq!(storage.saved.get(klondike), Some(&deal_b));

    assert!(storage.clear_saved_game(klondike, deal_b.id).is_ok());
    assert_eq!(storage.saved.get(klondike), None);
}

#[test]
fn memory_storage_isolates_a_damaged_save_from_the_others() {
    let mut storage = MemoryStorage::new();
    let klondike = Variant::Klondike(DrawCount::One);
    let spider = Variant::Spider(oxysol_core::SuitCount::One);
    let k_saved = SavedGame {
        id: GameId(1),
        record: Session::new(klondike, 7).record(),
        elapsed_ms: 1_500,
        undo_allowed: true,
    };
    assert!(storage.save_game(&k_saved).is_ok());
    storage
        .saved
        .insert_damaged(spider.spec().name, GameId(2), "bad json");

    assert!(matches!(
        storage.load_game(),
        Err(StorageError::Corrupt { .. })
    ));
    assert!(matches!(storage.load_saved_game(klondike), Ok(Some(ref g)) if *g == k_saved));
    assert!(matches!(
        storage.load_saved_game(spider),
        Err(StorageError::Corrupt { .. })
    ));
    let listed = storage.saved_games().expect("saved games list");
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].variant, Some(spider));
    assert!(matches!(listed[0].game, Err(StorageError::Corrupt { .. })));
    assert_eq!(listed[1].variant, Some(klondike));
    assert_eq!(listed[1].game.as_ref().ok(), Some(&k_saved));

    assert!(storage.clear_game().is_ok());
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == k_saved));
}

#[test]
fn memory_storage_clear_game_removes_only_the_latest_row() {
    let klondike = Variant::Klondike(DrawCount::One);
    let spider = Variant::Spider(oxysol_core::SuitCount::One);
    let k_saved = SavedGame {
        id: GameId(1),
        record: Session::new(klondike, 7).record(),
        elapsed_ms: 1_500,
        undo_allowed: true,
    };
    let s_saved = SavedGame {
        id: GameId(2),
        record: Session::new(spider, 9).record(),
        elapsed_ms: 3_000,
        undo_allowed: true,
    };
    let mut storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(k_saved.clone()),
        ..MemoryStorage::new()
    };
    assert!(storage.save_game(&s_saved).is_ok());
    assert!(storage.clear_game().is_ok());
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == k_saved));
}
