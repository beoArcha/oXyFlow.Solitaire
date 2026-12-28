use std::error::Error;

use oxysol_tui::{AssistCounters, GameId, Outcome, Proof, Storage, StorageError};

use crate::storage::SqliteStorage;

type Operation = fn(&mut SqliteStorage, GameId) -> Result<(), StorageError>;

#[test]
fn every_update_of_a_missing_game_reports_the_same_error() {
    let operations: [(&str, Operation); 4] = [
        ("finish_game", |storage, id| {
            storage.finish_game(id, Outcome::Won, 1, 1)
        }),
        ("record_restart", |storage, id| storage.record_restart(id)),
        ("record_assist", |storage, id| {
            storage.record_assist(id, AssistCounters::default())
        }),
        ("record_proof", |storage, id| {
            storage.record_proof(id, Proof::Winnable)
        }),
    ];

    for (name, operation) in operations {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut storage =
            SqliteStorage::open_file(&dir.path().join("oxysol.db")).expect("open database");

        let error = operation(&mut storage, GameId(404))
            .expect_err(&format!("{name} must refuse a missing game"));
        assert!(
            matches!(
                &error,
                StorageError::Corrupt { reason }
                    if reason == "stored value is invalid: no game with id 404"
            ),
            "{name}: {error:?}"
        );
        assert!(
            error.source().is_none(),
            "{name}: an unknown game id is not a wrapped failure"
        );
    }
}
