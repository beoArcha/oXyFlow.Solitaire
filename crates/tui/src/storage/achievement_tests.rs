use oxysol_core::achievements::{CounterChange, ids, keys};
use oxysol_core::{FreeCellRules, GameOptions, Variant};

use super::memory::MemoryStorage;
use super::{EarnedAchievement, Outcome, Storage};

#[test]
fn memory_storage_applies_counters_and_keeps_them_across_clear_history() {
    let mut storage = MemoryStorage::new();
    let Ok(id) = storage.start_game(
        Variant::FreeCell(FreeCellRules::Classic),
        1,
        GameOptions::DEFAULT,
        true,
    ) else {
        panic!("start_game failed");
    };
    assert!(storage.finish_game(id, Outcome::Won, 5_000, 30).is_ok());

    let updated = storage.apply_counters(&[
        CounterChange::add_one(keys::WINS),
        CounterChange::add_one(keys::WIN_STREAK),
        CounterChange::keep_max_of(keys::BEST_WIN_STREAK, keys::WIN_STREAK),
    ]);
    let Ok(updated) = updated else {
        panic!("apply_counters failed");
    };
    assert_eq!(updated.get(keys::WINS), 1);
    assert_eq!(updated.get(keys::WIN_STREAK), 1);
    assert_eq!(updated.get(keys::BEST_WIN_STREAK), 1);

    assert!(matches!(
        storage.record_achievement(ids::FIRST_WIN, 1_000),
        Ok(true)
    ));
    assert!(matches!(
        storage.record_achievement(ids::FIRST_WIN, 2_000),
        Ok(false)
    ));
    assert!(matches!(
        storage.record_achievement(ids::FIRST_GAME, 500),
        Ok(true)
    ));

    assert!(storage.clear_history().is_ok());
    assert!(matches!(storage.history(), Ok(ref rows) if rows.is_empty()));
    let Ok(all_counters) = storage.counters() else {
        panic!("counters failed");
    };
    assert_eq!(all_counters.get(keys::WINS), 1);
    assert_eq!(all_counters.get(keys::BEST_WIN_STREAK), 1);

    let Ok(earned) = storage.earned_achievements() else {
        panic!("earned_achievements failed");
    };
    assert_eq!(
        earned,
        vec![
            EarnedAchievement {
                id: ids::FIRST_GAME.to_owned(),
                earned_at_ms: 500,
            },
            EarnedAchievement {
                id: ids::FIRST_WIN.to_owned(),
                earned_at_ms: 1_000,
            },
        ]
    );
}

#[test]
fn failing_memory_storage_fails_counter_and_achievement_calls() {
    let mut storage = MemoryStorage {
        failing: true,
        ..MemoryStorage::new()
    };
    assert!(
        storage
            .apply_counters(&[CounterChange::add_one(keys::WINS)])
            .is_err()
    );
    assert!(storage.counters().is_err());
    assert!(storage.earned_achievements().is_err());
    assert!(storage.record_achievement(ids::FIRST_WIN, 1_000).is_err());
}
