//! `SqliteStorage` against real database files in a temporary home: the round trip of every row,
//! the history, clearing it, a damaged row of each table, and settings written by older builds.

use oxysol_core::achievements::{CounterChange, started_key, won_key};
use oxysol_core::{DrawCount, GameOptions, MonteCarloRules, Move, PileRef, Session, Variant};
use oxysol_tui::audio::AudioChannel;
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{GameId, Outcome, Proof, SavedGame, Settings, Storage, StorageError};

use super::support::home::TempHome;

mod files;
mod saved_games;
mod seasons;
mod settings_older_row;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

fn saved_game(id: GameId, seed: u64, elapsed_ms: u64) -> SavedGame {
    let mut session = Session::new(KLONDIKE, seed);
    assert!(session.apply(Move::Stock).is_ok());
    SavedGame {
        id,
        record: session.record(),
        elapsed_ms,
        undo_allowed: true,
    }
}

#[test]
fn missing_rows_are_none() {
    let home = TempHome::new();
    let storage = home.open();
    assert!(matches!(storage.load_settings(), Ok(None)));
    assert!(matches!(storage.load_game(), Ok(None)));
    assert!(matches!(storage.history(), Ok(ref rows) if rows.is_empty()));
}

#[test]
fn settings_round_trip_and_replace() {
    let home = TempHome::new();
    let mut storage = home.open();
    let mut settings = Settings::default();
    assert!(storage.save_settings(&settings).is_ok());
    assert!(matches!(storage.load_settings(), Ok(Some(ref s)) if *s == settings));

    settings.audio.master = 12;
    settings.audio.game_music.enabled = true;
    assert!(storage.save_settings(&settings).is_ok());
    assert!(matches!(storage.load_settings(), Ok(Some(ref s)) if *s == settings));
}

#[test]
fn game_round_trip_replace_and_clear() {
    let home = TempHome::new();
    let mut storage = home.open();
    let id = storage
        .start_game(KLONDIKE, 7, GameOptions::DEFAULT, true)
        .expect("the game starts");

    let first = saved_game(id, 7, 1_500);
    assert!(storage.save_game(&first).is_ok());
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == first));

    let second = saved_game(id, 7, 9_000);
    assert!(storage.save_game(&second).is_ok());
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == second));

    assert!(storage.clear_game().is_ok());
    assert!(matches!(storage.load_game(), Ok(None)));
    assert!(storage.clear_game().is_ok());
}

#[test]
fn a_saved_game_keeps_the_undo_mode_of_its_game() {
    let home = TempHome::new();
    let mut storage = home.open();
    for undo_allowed in [false, true] {
        let id = storage
            .start_game(KLONDIKE, 7, GameOptions::DEFAULT, undo_allowed)
            .expect("the game starts");
        let saved = SavedGame {
            undo_allowed,
            ..saved_game(id, 7, 1_000)
        };
        assert!(storage.save_game(&saved).is_ok());
        assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == saved));
        drop(storage);
        storage = home.open();
        assert!(
            matches!(storage.load_game(), Ok(Some(ref g)) if g.undo_allowed == undo_allowed),
            "undo_allowed = {undo_allowed} survives a reopen"
        );
    }
}

#[test]
fn history_keeps_exact_seeds_variants_and_outcomes() {
    let home = TempHome::new();
    let mut storage = home.open();
    let seeds = [0, 1, u64::from(u32::MAX), 1 << 63, u64::MAX];
    let mut ids = Vec::new();
    for seed in seeds {
        ids.push(
            storage
                .start_game(KLONDIKE, seed, GameOptions::DEFAULT, true)
                .expect("the game starts"),
        );
    }
    assert!(
        storage
            .start_game(
                Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
                99,
                GameOptions::DEFAULT,
                true
            )
            .is_ok()
    );
    assert!(
        storage
            .finish_game(ids[4], Outcome::Won, 61_000, 87)
            .is_ok()
    );
    assert!(
        storage
            .finish_game(ids[0], Outcome::Abandoned, 5, 0)
            .is_ok()
    );

    let rows = storage.history().expect("the history reads");
    let stored: Vec<u64> = rows.iter().map(|row| row.seed).collect();
    assert_eq!(stored, [0, 1, u64::from(u32::MAX), 1 << 63, u64::MAX, 99]);
    assert_eq!(
        rows[5].variant,
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic)
    );
    assert_eq!(rows[4].outcome, Some(Outcome::Won));
    assert_eq!(rows[4].elapsed_ms, Some(61_000));
    assert_eq!(rows[4].moves, Some(87));
    assert_eq!(rows[1].moves, None);
    assert!(rows.iter().all(|row| row.undo_allowed));
    assert_eq!(rows[0].outcome, Some(Outcome::Abandoned));
    assert_eq!(rows[1].outcome, None);
    assert!(rows[1].finished_at_ms.is_none());
    assert!(
        rows[4]
            .finished_at_ms
            .is_some_and(|end| end >= rows[4].started_at_ms)
    );
    assert!(rows[0].started_at_ms > 0);
}

#[test]
fn reopening_keeps_everything() {
    let home = TempHome::new();
    let settings = Settings {
        guide_panel: false,
        ..Settings::default()
    };
    let saved;
    {
        let mut storage = home.open();
        assert!(storage.save_settings(&settings).is_ok());
        let id = storage
            .start_game(KLONDIKE, u64::MAX, GameOptions::DEFAULT, true)
            .expect("the game starts");
        saved = saved_game(id, u64::MAX, 4_200);
        assert!(storage.save_game(&saved).is_ok());
        assert!(
            storage
                .finish_game(id, Outcome::Abandoned, 4_200, 3)
                .is_ok()
        );
    }

    let storage = home.open();
    assert!(matches!(storage.load_settings(), Ok(Some(ref s)) if *s == settings));
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == saved));
    let rows = storage.history();
    assert!(matches!(
        rows,
        Ok(ref r) if r.len() == 1 && r[0].seed == u64::MAX && r[0].outcome == Some(Outcome::Abandoned)
    ));
}

#[test]
fn finishing_an_unknown_game_is_an_error() {
    let home = TempHome::new();
    let mut storage = home.open();
    let result = storage.finish_game(GameId(404), Outcome::Won, 1, 1);
    assert!(matches!(result, Err(StorageError::Corrupt { .. })));
}

#[test]
fn clear_history_soft_deletes_rows_keeps_saved_game_and_records_new_games() {
    let home = TempHome::new();
    let mut storage = home.open();
    let first = storage
        .start_game(KLONDIKE, 10, GameOptions::DEFAULT, true)
        .expect("the game starts");
    assert!(storage.finish_game(first, Outcome::Won, 15_000, 52).is_ok());
    assert!(storage.record_proof(first, Proof::Winnable).is_ok());

    let active = storage
        .start_game(
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            20,
            GameOptions::DEFAULT,
            false,
        )
        .expect("the game starts");
    let session = Session::new(Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 20);
    let saved = SavedGame {
        id: active,
        record: session.record(),
        elapsed_ms: 4_500,
        undo_allowed: false,
    };
    assert!(storage.save_game(&saved).is_ok());

    assert!(storage.clear_history().is_ok());
    assert!(matches!(storage.history(), Ok(ref rows) if rows.is_empty()));
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == saved && !g.undo_allowed));

    drop(storage);
    let mut storage = home.open();
    assert!(matches!(storage.history(), Ok(ref rows) if rows.is_empty()));
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == saved && !g.undo_allowed));

    let fresh = storage
        .start_game(KLONDIKE, 30, GameOptions::DEFAULT, true)
        .expect("the game starts");
    assert!(storage.finish_game(fresh, Outcome::Won, 10_000, 40).is_ok());
    assert!(storage.record_proof(fresh, Proof::Winnable).is_ok());
    let rows = storage.history().expect("the history reads");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].seed, 30);
    assert_eq!(rows[0].proof, Some(Proof::Winnable));

    let conn = home.connect();
    let counts: Result<(i64, i64), _> = conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(is_deleted), 0) FROM games",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    );
    assert!(matches!(counts, Ok((3, 2))));
}

#[test]
fn a_saved_game_resumed_after_clearing_history_counts_when_finished() {
    let home = TempHome::new();
    let mut storage = home.open();
    let old = storage
        .start_game(KLONDIKE, 1, GameOptions::DEFAULT, true)
        .expect("the game starts");
    assert!(storage.finish_game(old, Outcome::Won, 9_000, 40).is_ok());
    let active = storage
        .start_game(KLONDIKE, 2, GameOptions::DEFAULT, true)
        .expect("the game starts");
    let saved = SavedGame {
        id: active,
        record: Session::new(KLONDIKE, 2).record(),
        elapsed_ms: 1_000,
        undo_allowed: true,
    };
    assert!(storage.save_game(&saved).is_ok());
    assert!(storage.clear_history().is_ok());
    assert!(storage.finish_game(active, Outcome::Won, 5_000, 30).is_ok());
    let rows = storage.history().expect("the history reads");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].seed, 2);
    assert_eq!(rows[0].outcome, Some(Outcome::Won));
}

#[test]
fn a_damaged_settings_row_is_corrupt_and_leaves_the_game_alone() {
    let home = TempHome::new();
    let mut storage = home.open();
    assert!(storage.save_settings(&Settings::default()).is_ok());
    let id = storage
        .start_game(KLONDIKE, 5, GameOptions::DEFAULT, true)
        .expect("the game starts");
    let saved = saved_game(id, 5, 1_000);
    assert!(storage.save_game(&saved).is_ok());
    drop(storage);
    damage_row(&home, "UPDATE settings SET json = 'not json'");

    let storage = home.open();
    assert!(matches!(
        storage.load_settings(),
        Err(StorageError::Corrupt { .. })
    ));
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if *g == saved));
    assert!(matches!(storage.history(), Ok(ref rows) if rows.len() == 1));
}

#[test]
fn a_damaged_history_row_is_corrupt_and_leaves_settings_alone() {
    let cases = [
        ("outcome = 'lost'", "an unknown outcome"),
        ("proof = 'maybe'", "an unknown proof"),
        ("elapsed_ms = -1", "a negative duration"),
        ("moves = -1", "a negative move count"),
        ("options = 'not json'", "options that do not parse"),
        ("variant = '\"nope\"'", "an unknown variant"),
    ];
    for (damage, what) in cases {
        let home = TempHome::new();
        let mut storage = home.open();
        let settings = Settings::default();
        assert!(storage.save_settings(&settings).is_ok());
        let id = storage
            .start_game(KLONDIKE, 5, GameOptions::DEFAULT, true)
            .expect("the game starts");
        assert!(storage.finish_game(id, Outcome::Won, 1_000, 10).is_ok());
        drop(storage);
        damage_row(&home, &format!("UPDATE games SET {damage} WHERE id = 1"));

        let storage = home.open();
        assert!(
            matches!(storage.history(), Err(StorageError::Corrupt { .. })),
            "{what} must be reported as a corrupt row"
        );
        assert!(
            matches!(storage.load_settings(), Ok(Some(ref s)) if *s == settings),
            "{what} must not cost the settings"
        );
    }
}

fn damage_row(home: &TempHome, statement: &str) {
    let conn = home.connect();
    let changed = conn.execute(statement, []);
    assert_eq!(changed.ok(), Some(1), "the row is damaged by `{statement}`");
}

#[test]
fn a_saved_game_without_its_game_row_loads_as_undo_allowed() {
    let home = TempHome::new();
    let mut storage = home.open();
    let id = storage
        .start_game(KLONDIKE, 5, GameOptions::DEFAULT, false)
        .expect("the game starts");
    assert!(storage.save_game(&saved_game(id, 5, 1_000)).is_ok());
    drop(storage);
    damage_row(&home, &format!("DELETE FROM games WHERE id = {}", id.0));

    let storage = home.open();
    assert!(matches!(
        storage.load_game(),
        Ok(Some(ref g)) if g.id == id && g.undo_allowed
    ));
}

#[test]
fn a_settings_row_from_a_build_before_the_guide_panel_keeps_its_meaning() {
    let home = TempHome::new();
    drop(home.open());
    let legacy = r#"{"theme":"light","volume":30,"cues":false,"music":true,"sound_style":"retro"}"#;
    let conn = home.connect();
    let inserted = conn.execute(
        "INSERT OR REPLACE INTO settings (id, json) VALUES (1, ?1)",
        [legacy],
    );
    assert_eq!(inserted.ok(), Some(1));
    drop(conn);

    let settings = home
        .open()
        .load_settings()
        .expect("the settings read")
        .expect("the legacy row loads");
    assert_eq!(settings.theme, ThemeId::Light);
    assert!(settings.guide_panel, "a missing field keeps the panel on");
    assert_eq!(settings.sound_style, "retro");
    assert_eq!(settings.audio.master, 30);
    assert!(settings.audio.game_music.enabled);
    assert!(!settings.audio.menu_music.enabled);
    assert!(!settings.audio.win_music.enabled);
    assert!(!settings.audio.effects.enabled);
    for channel in AudioChannel::ALL {
        assert_eq!(settings.audio.channel(channel).level, 100);
    }
}

#[test]
fn monte_carlo_save_restore_undo_and_statistics_survive_reopen() {
    const MONTE_CARLO: Variant = Variant::MonteCarlo(MonteCarloRules::Classic);
    let home = TempHome::new();
    let mut storage = home.open();

    let id = storage
        .start_game(MONTE_CARLO, 42, GameOptions::DEFAULT, true)
        .expect("Monte Carlo game starts");
    let mut session = Session::new(MONTE_CARLO, 42);
    let pair = Move::Remove {
        first: PileRef::Tableau(2),
        second: Some(PileRef::Tableau(7)),
    };
    assert_eq!(session.apply(pair), Ok(()));
    let before_close = session.game().piles();
    assert_eq!(session.apply(Move::Stock), Ok(()));
    let after_close = session.game().piles();
    let saved = SavedGame {
        id,
        record: session.record(),
        elapsed_ms: 12_500,
        undo_allowed: true,
    };
    assert!(storage.save_game(&saved).is_ok());
    assert!(
        storage
            .apply_counters(&[
                CounterChange::add_one(started_key(MONTE_CARLO)),
                CounterChange::add_one(won_key(MONTE_CARLO)),
            ])
            .is_ok()
    );
    assert!(storage.finish_game(id, Outcome::Won, 12_500, 26).is_ok());
    drop(storage);

    let storage = home.open();
    let loaded = storage
        .load_game()
        .expect("saved game loads")
        .expect("saved game present");
    assert_eq!(loaded, saved);
    let mut restored = Session::restore(loaded.record).expect("saved record restores");
    assert_eq!(restored.game().piles(), after_close);
    assert!(restored.undo().expect("undo"));
    assert_eq!(restored.game().piles(), before_close);

    let history = storage.history().expect("history reads");
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].variant, MONTE_CARLO);
    assert_eq!(history[0].seed, 42);
    assert_eq!(history[0].outcome, Some(Outcome::Won));
    assert_eq!(history[0].moves, Some(26));
    assert_eq!(history[0].elapsed_ms, Some(12_500));

    let counters = storage.counters().expect("counters read");
    assert_eq!(counters.get(&started_key(MONTE_CARLO)), 1);
    assert_eq!(counters.get(&won_key(MONTE_CARLO)), 1);
}

#[test]
fn nestor_save_restore_undo_and_statistics_survive_reopen() {
    let home = TempHome::new();
    let mut storage = home.open();

    let id = storage
        .start_game(Variant::Nestor, 42, GameOptions::DEFAULT, true)
        .expect("Nestor game starts");
    let mut session = Session::new(Variant::Nestor, 42);
    let col_pair = Move::Remove {
        first: PileRef::Tableau(2),
        second: Some(PileRef::Tableau(7)),
    };
    assert_eq!(session.apply(col_pair), Ok(()));
    let before_free_pair = session.game().piles();
    let free_pair = Move::Remove {
        first: PileRef::Cell(0),
        second: Some(PileRef::Cell(2)),
    };
    assert_eq!(session.apply(free_pair), Ok(()));
    let after_free_pair = session.game().piles();
    let saved = SavedGame {
        id,
        record: session.record(),
        elapsed_ms: 8_400,
        undo_allowed: true,
    };
    assert!(storage.save_game(&saved).is_ok());
    assert!(
        storage
            .apply_counters(&[
                CounterChange::add_one(started_key(Variant::Nestor)),
                CounterChange::add_one(won_key(Variant::Nestor)),
            ])
            .is_ok()
    );
    assert!(storage.finish_game(id, Outcome::Won, 8_400, 26).is_ok());
    drop(storage);

    let storage = home.open();
    let loaded = storage
        .load_game()
        .expect("saved game loads")
        .expect("saved game present");
    assert_eq!(loaded, saved);
    let mut restored = Session::restore(loaded.record).expect("saved record restores");
    assert_eq!(restored.game().piles(), after_free_pair);
    assert!(restored.undo().expect("undo"));
    assert_eq!(restored.game().piles(), before_free_pair);

    let history = storage.history().expect("history reads");
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].variant, Variant::Nestor);
    assert_eq!(history[0].seed, 42);
    assert_eq!(history[0].outcome, Some(Outcome::Won));
    assert_eq!(history[0].moves, Some(26));
    assert_eq!(history[0].elapsed_ms, Some(8_400));

    let counters = storage.counters().expect("counters read");
    assert_eq!(counters.get(&started_key(Variant::Nestor)), 1);
    assert_eq!(counters.get(&won_key(Variant::Nestor)), 1);
}
