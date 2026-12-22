//! `game_counters` and `best_win` give the same answers on the memory storage and on SQLite:
//! one case list over soft-deleted, unfinished and lost games, `exclude_id`, a tie and an empty
//! history.

use oxysol_core::{DrawCount, FreeCellRules, GameOptions, Variant};
use oxysol_tui::storage::memory::MemoryStorage;
use oxysol_tui::{AssistCounters, GameCounters, GameId, Outcome, Storage};

use super::support::home::TempHome;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const FREECELL: Variant = Variant::FreeCell(FreeCellRules::Classic);
const MISSING: GameId = GameId(404);

fn counters<S: Storage>(storage: &S, id: GameId) -> Option<GameCounters> {
    storage.game_counters(id).expect("the counters read")
}

fn best<S: Storage>(
    storage: &S,
    variant: Variant,
    undo_allowed: bool,
    exclude_id: GameId,
) -> (Option<u64>, Option<u32>) {
    storage
        .best_win(variant, undo_allowed, exclude_id)
        .expect("the best win reads")
}

fn finished<S: Storage>(
    storage: &mut S,
    variant: Variant,
    undo_allowed: bool,
    outcome: Outcome,
    elapsed_ms: u64,
    moves: u32,
) -> GameId {
    let id = storage
        .start_game(variant, 1, GameOptions::DEFAULT, undo_allowed)
        .expect("the game starts");
    storage
        .finish_game(id, outcome, elapsed_ms, moves)
        .expect("the game finishes");
    id
}

fn check<S: Storage>(storage: &mut S) {
    assert_eq!(counters(storage, MISSING), None);
    assert_eq!(best(storage, KLONDIKE, true, MISSING), (None, None));

    let deleted = finished(storage, KLONDIKE, true, Outcome::Won, 10_000, 10);
    let deleted_assist = AssistCounters {
        manual: 3,
        ..AssistCounters::default()
    };
    storage.record_restart(deleted).expect("the restart counts");
    storage
        .record_assist(deleted, deleted_assist)
        .expect("the assist is recorded");
    assert_eq!(
        counters(storage, deleted),
        Some(GameCounters {
            restarts: 1,
            assist: deleted_assist,
        })
    );

    storage.clear_history().expect("the history clears");
    assert_eq!(counters(storage, deleted), None);
    assert_eq!(best(storage, KLONDIKE, true, MISSING), (None, None));

    let recorded = finished(storage, KLONDIKE, true, Outcome::Won, 120_000, 90);
    let assist = AssistCounters {
        manual: 5,
        quick: 2,
        finish: 1,
        failed: 1,
        longest_streak: 2,
        hints: 1,
        undos: 1,
    };
    storage
        .record_restart(recorded)
        .expect("the restart counts");
    storage
        .record_restart(recorded)
        .expect("the restart counts");
    storage
        .record_assist(recorded, assist)
        .expect("the assist is recorded");
    let fastest = finished(storage, KLONDIKE, true, Outcome::Won, 100_000, 95);
    let tied = finished(storage, KLONDIKE, true, Outcome::Won, 100_000, 90);
    finished(storage, KLONDIKE, true, Outcome::Abandoned, 1_000, 1);
    let open = storage
        .start_game(KLONDIKE, 2, GameOptions::DEFAULT, true)
        .expect("the game starts");
    finished(storage, FREECELL, true, Outcome::Won, 1_000, 1);
    finished(storage, KLONDIKE, false, Outcome::Won, 1_000, 1);

    assert_eq!(
        best(storage, KLONDIKE, true, MISSING),
        (Some(100_000), Some(90))
    );
    assert_eq!(
        best(storage, KLONDIKE, true, fastest),
        (Some(100_000), Some(90))
    );
    assert_eq!(
        best(storage, KLONDIKE, true, tied),
        (Some(100_000), Some(90))
    );

    let current = finished(storage, KLONDIKE, true, Outcome::Won, 90_000, 80);

    assert_eq!(
        counters(storage, recorded),
        Some(GameCounters {
            restarts: 2,
            assist,
        })
    );
    assert_eq!(counters(storage, open), Some(GameCounters::default()));
    assert_eq!(counters(storage, deleted), None);
    assert_eq!(counters(storage, MISSING), None);

    assert_eq!(
        best(storage, KLONDIKE, true, current),
        (Some(100_000), Some(90))
    );
    assert_eq!(
        best(storage, KLONDIKE, true, MISSING),
        (Some(90_000), Some(80))
    );
    assert_eq!(
        best(storage, KLONDIKE, false, MISSING),
        (Some(1_000), Some(1))
    );
    assert_eq!(
        best(storage, FREECELL, true, MISSING),
        (Some(1_000), Some(1))
    );
    assert_eq!(best(storage, FREECELL, false, MISSING), (None, None));
}

#[test]
fn sqlite_and_memory_agree_on_game_counters_and_best_win() {
    check(&mut MemoryStorage::new());

    let home = TempHome::new();
    let mut storage = home.open();
    check(&mut storage);
}

#[test]
fn a_free_cell_win_saved_under_its_old_name_still_counts() {
    let home = TempHome::new();
    let mut storage = home.open();
    let old = finished(&mut storage, FREECELL, true, Outcome::Won, 60_000, 70);
    let changed = home
        .connect()
        .execute(
            "UPDATE games SET variant = '\"free_cell\"' WHERE id = ?1",
            [old.0],
        )
        .expect("the row takes the old name");
    assert_eq!(changed, 1);

    assert_eq!(
        best(&storage, FREECELL, true, MISSING),
        (Some(60_000), Some(70))
    );
    let bakers_game = Variant::FreeCell(FreeCellRules::BakersGame);
    assert_eq!(best(&storage, bakers_game, true, MISSING), (None, None));
}
