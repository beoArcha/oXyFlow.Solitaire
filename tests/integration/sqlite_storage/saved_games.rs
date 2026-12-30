//! Per-game unfinished deals in SQLite: independent saves per variant, last-played ordering,
//! two windows writing at once, and isolation of damaged rows.

use oxysol_core::{DrawCount, FreeCellRules, GameOptions, Move, Session, SuitCount, Variant};
use oxysol_tui::{Outcome, SavedGame, Storage, StorageError};

use crate::support::home::TempHome;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SPIDER: Variant = Variant::Spider(SuitCount::One);
const FREECELL: Variant = Variant::FreeCell(FreeCellRules::Classic);

fn deal_with_stock_moves(
    storage: &mut impl Storage,
    variant: Variant,
    seed: u64,
    moves: usize,
    elapsed_ms: u64,
    undo_allowed: bool,
) -> SavedGame {
    let id = storage
        .start_game(variant, seed, GameOptions::DEFAULT, undo_allowed)
        .expect("game starts");
    let mut session = Session::new(variant, seed);
    for _ in 0..moves {
        assert_eq!(session.apply(Move::Stock), Ok(()));
    }
    let saved = SavedGame {
        id,
        record: session.record(),
        elapsed_ms,
        undo_allowed,
    };
    storage.save_game(&saved).expect("game saves");
    saved
}

#[test]
fn two_games_stopped_in_turn_both_come_back_and_the_last_played_resumes() {
    let home = TempHome::new();
    let mut storage = home.open();
    let klondike = deal_with_stock_moves(&mut storage, KLONDIKE, 7, 2, 12_000, true);
    let spider = deal_with_stock_moves(&mut storage, SPIDER, 9, 1, 25_000, false);
    assert_eq!(
        storage.load_game().expect("latest loads"),
        Some(spider.clone())
    );

    let mut updated_klondike = klondike.clone();
    updated_klondike.elapsed_ms = 19_000;
    storage
        .save_game(&updated_klondike)
        .expect("re-save Klondike");
    drop(storage);

    let storage = home.open();
    assert_eq!(
        storage.load_game().expect("latest after reopen"),
        Some(updated_klondike.clone())
    );
    assert_eq!(
        storage.load_saved_game(KLONDIKE).expect("Klondike loads"),
        Some(updated_klondike.clone())
    );
    assert_eq!(
        storage.load_saved_game(SPIDER).expect("Spider loads"),
        Some(spider.clone())
    );
    let listed = storage.saved_games().expect("saved_games lists");
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].variant, Some(KLONDIKE));
    assert_eq!(listed[1].variant, Some(SPIDER));
    assert_eq!(listed[0].game.as_ref().ok(), Some(&updated_klondike));
    assert_eq!(listed[1].game.as_ref().ok(), Some(&spider));
}

#[test]
fn finishing_abandoning_restarting_or_clearing_one_game_leaves_the_other() {
    let home = TempHome::new();
    let mut storage = home.open();
    let klondike = deal_with_stock_moves(&mut storage, KLONDIKE, 7, 1, 10_000, false);
    let spider = deal_with_stock_moves(&mut storage, SPIDER, 9, 1, 20_000, true);

    storage
        .record_restart(klondike.id)
        .expect("restart Klondike");
    storage
        .finish_game(klondike.id, Outcome::Abandoned, 10_000, 1)
        .expect("abandon Klondike");
    storage
        .clear_saved_game(KLONDIKE, klondike.id)
        .expect("clear Klondike save");

    assert!(matches!(storage.load_saved_game(KLONDIKE), Ok(None)));
    assert_eq!(
        storage.load_saved_game(SPIDER).expect("Spider untouched"),
        Some(spider.clone())
    );
    assert_eq!(
        storage.load_game().expect("Spider is now latest"),
        Some(spider.clone())
    );
    let counters = storage
        .game_counters(spider.id)
        .expect("spider counters")
        .expect("spider row exists");
    assert_eq!(counters.restarts, 0);

    let freecell_id = storage
        .start_game(FREECELL, 11, GameOptions::DEFAULT, true)
        .expect("FreeCell starts");
    let freecell = SavedGame {
        id: freecell_id,
        record: Session::new(FREECELL, 11).record(),
        elapsed_ms: 5_000,
        undo_allowed: true,
    };
    storage.save_game(&freecell).expect("save FreeCell");
    storage
        .finish_game(freecell.id, Outcome::Won, 5_000, 52)
        .expect("win FreeCell");
    storage.clear_game().expect("clear latest (FreeCell)");
    assert_eq!(storage.load_game().expect("Spider remains"), Some(spider));
}

#[test]
fn two_windows_saving_different_and_same_variants_keep_each_others_deals() {
    let home = TempHome::new();
    let mut first = home.open();
    let mut second = home.open();

    let klondike = deal_with_stock_moves(&mut first, KLONDIKE, 1, 1, 3_000, true);
    let spider = deal_with_stock_moves(&mut second, SPIDER, 2, 1, 6_000, true);

    let mut klondike_later = klondike.clone();
    klondike_later.elapsed_ms = 9_000;
    first
        .save_game(&klondike_later)
        .expect("first updates Klondike");

    assert_eq!(
        second
            .load_saved_game(KLONDIKE)
            .expect("second sees Klondike"),
        Some(klondike_later.clone())
    );
    assert_eq!(
        first.load_saved_game(SPIDER).expect("first sees Spider"),
        Some(spider.clone())
    );
    assert_eq!(
        second.load_game().expect("latest is Klondike"),
        Some(klondike_later.clone())
    );

    let mut second_klondike = klondike_later;
    second_klondike.elapsed_ms = 15_000;
    second
        .save_game(&second_klondike)
        .expect("second overwrites Klondike");
    assert_eq!(
        first.load_saved_game(KLONDIKE).expect("last write wins"),
        Some(second_klondike.clone())
    );
    assert_eq!(
        first.load_saved_game(SPIDER).expect("Spider still intact"),
        Some(spider.clone())
    );

    first
        .clear_saved_game(KLONDIKE, second_klondike.id)
        .expect("first clears only Klondike");
    assert_eq!(second.load_game().expect("Spider survives"), Some(spider));
}

#[test]
fn a_damaged_save_of_one_game_does_not_take_the_others_with_it() {
    let home = TempHome::new();
    let mut storage = home.open();
    let klondike = deal_with_stock_moves(&mut storage, KLONDIKE, 7, 1, 8_000, true);
    let _spider = deal_with_stock_moves(&mut storage, SPIDER, 9, 1, 14_000, true);
    drop(storage);

    {
        let conn = home.connect();
        let changed = conn
            .execute(
                "UPDATE saved_games SET record = 'not json' WHERE variant = '{\"spider\":\"one\"}'",
                [],
            )
            .expect("damage Spider");
        assert_eq!(changed, 1);
    }

    let mut storage = home.open();
    assert!(matches!(
        storage.load_game(),
        Err(StorageError::Corrupt { .. })
    ));
    assert_eq!(
        storage
            .load_saved_game(KLONDIKE)
            .expect("Klondike unaffected"),
        Some(klondike.clone())
    );
    assert!(matches!(
        storage.load_saved_game(SPIDER),
        Err(StorageError::Corrupt { .. })
    ));
    let listed = storage.saved_games().expect("saved_games still lists");
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].variant, Some(SPIDER));
    assert!(matches!(listed[0].game, Err(StorageError::Corrupt { .. })));
    assert_eq!(listed[1].variant, Some(KLONDIKE));
    assert_eq!(listed[1].game.as_ref().ok(), Some(&klondike));

    storage
        .clear_game()
        .expect("remove only the damaged latest row");
    assert_eq!(
        storage.load_game().expect("Klondike resumes"),
        Some(klondike)
    );
}

#[test]
fn an_unknown_variant_key_or_mismatched_record_fails_only_its_own_row() {
    let home = TempHome::new();
    let mut storage = home.open();
    let klondike = deal_with_stock_moves(&mut storage, KLONDIKE, 7, 1, 5_000, true);
    drop(storage);

    {
        let conn = home.connect();
        let bad_record = serde_json::to_string(&klondike.record).expect("record json");
        conn.execute(
            "INSERT INTO saved_games (variant, game_id, record, elapsed_ms, app_version, saved_seq)
             VALUES ('{\"spider\":\"one\"}', ?1, ?2, 0, '0', 2)",
            rusqlite::params![klondike.id.0, bad_record],
        )
        .expect("insert mismatched row");
        conn.execute(
            "INSERT INTO saved_games (variant, game_id, record, elapsed_ms, app_version, saved_seq)
             VALUES ('\"nope\"', ?1, ?2, 0, '0', 3)",
            rusqlite::params![klondike.id.0, bad_record],
        )
        .expect("insert unknown variant row");
    }

    let storage = home.open();
    let listed = storage.saved_games().expect("list all rows");
    assert_eq!(listed.len(), 3);
    assert_eq!(listed[0].variant, None);
    assert!(matches!(listed[0].game, Err(StorageError::Corrupt { .. })));
    assert_eq!(listed[1].variant, Some(SPIDER));
    assert!(matches!(listed[1].game, Err(StorageError::Corrupt { .. })));
    assert_eq!(listed[2].variant, Some(KLONDIKE));
    assert_eq!(listed[2].game.as_ref().ok(), Some(&klondike));
}

#[test]
fn saving_an_older_deal_from_another_window_does_not_overwrite_the_newer_deal() {
    let home = TempHome::new();
    let mut window1 = home.open();
    let mut window2 = home.open();

    let deal_a = deal_with_stock_moves(&mut window1, KLONDIKE, 10, 1, 5_000, true);
    window2
        .finish_game(deal_a.id, Outcome::Abandoned, 5_000, 1)
        .expect("window 2 abandons A");
    let deal_b = deal_with_stock_moves(&mut window2, KLONDIKE, 20, 1, 2_000, true);
    assert!(deal_b.id.0 > deal_a.id.0);

    let mut deal_a_later = deal_a.clone();
    deal_a_later.elapsed_ms = 12_000;
    window1
        .save_game(&deal_a_later)
        .expect("window 1 saves A after its next move");

    assert_eq!(
        window2
            .load_saved_game(KLONDIKE)
            .expect("read Klondike save"),
        Some(deal_b),
        "deal B must keep the slot when window 1 saves older deal A"
    );
}

#[test]
fn clearing_an_older_deal_from_another_window_does_not_remove_the_newer_deal() {
    let home = TempHome::new();
    let mut window1 = home.open();
    let mut window2 = home.open();

    let deal_a = deal_with_stock_moves(&mut window1, KLONDIKE, 10, 1, 5_000, true);
    window2
        .finish_game(deal_a.id, Outcome::Abandoned, 5_000, 1)
        .expect("window 2 abandons A");
    let deal_b = deal_with_stock_moves(&mut window2, KLONDIKE, 20, 1, 2_000, true);
    assert!(deal_b.id.0 > deal_a.id.0);

    window1
        .finish_game(deal_a.id, Outcome::Won, 15_000, 52)
        .expect("window 1 finishes A");
    window1
        .clear_saved_game(KLONDIKE, deal_a.id)
        .expect("window 1 clears A");

    assert_eq!(
        window2
            .load_saved_game(KLONDIKE)
            .expect("read Klondike save"),
        Some(deal_b),
        "deal B must keep the slot when window 1 finishes and clears older deal A"
    );
}

#[test]
fn single_window_save_update_win_and_give_up_work_with_id_checks() {
    let home = TempHome::new();
    let mut storage = home.open();
    let mut deal_a = deal_with_stock_moves(&mut storage, KLONDIKE, 10, 1, 5_000, true);
    deal_a.elapsed_ms = 9_000;
    storage.save_game(&deal_a).expect("update own deal");
    assert_eq!(
        storage.load_saved_game(KLONDIKE).expect("load own deal"),
        Some(deal_a.clone())
    );

    storage
        .finish_game(deal_a.id, Outcome::Abandoned, 9_000, 1)
        .expect("give up deal A");
    storage
        .clear_saved_game(KLONDIKE, deal_a.id)
        .expect("clear deal A");
    assert_eq!(storage.load_saved_game(KLONDIKE).expect("cleared"), None);

    let deal_b = deal_with_stock_moves(&mut storage, KLONDIKE, 20, 1, 3_000, true);
    assert_eq!(
        storage.load_saved_game(KLONDIKE).expect("deal B stored"),
        Some(deal_b.clone())
    );
    storage
        .finish_game(deal_b.id, Outcome::Won, 15_000, 52)
        .expect("win deal B");
    storage
        .clear_saved_game(KLONDIKE, deal_b.id)
        .expect("clear deal B");
    assert_eq!(storage.load_saved_game(KLONDIKE).expect("cleared"), None);
}

#[test]
fn clearing_a_corrupt_save_uses_its_game_id_and_leaves_a_newer_deal_alone() {
    let home = TempHome::new();
    let mut window1 = home.open();
    let mut window2 = home.open();
    let deal_a = deal_with_stock_moves(&mut window1, KLONDIKE, 10, 1, 5_000, true);
    {
        let conn = home.connect();
        conn.execute(
            "UPDATE saved_games SET record = 'not json' WHERE variant = '{\"klondike\":\"one\"}'",
            [],
        )
        .expect("corrupt deal A");
    }
    let listed = window1.saved_games().expect("list corrupt row");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].variant, Some(KLONDIKE));
    assert_eq!(listed[0].id, deal_a.id);
    assert!(matches!(listed[0].game, Err(StorageError::Corrupt { .. })));

    let deal_b = deal_with_stock_moves(&mut window2, KLONDIKE, 20, 1, 2_000, true);
    window1
        .clear_saved_game(KLONDIKE, listed[0].id)
        .expect("stale corrupt clear is a no-op");
    assert_eq!(
        window2.load_saved_game(KLONDIKE).expect("deal B survives"),
        Some(deal_b.clone())
    );

    let mut storage = home.open();
    {
        let conn = home.connect();
        conn.execute(
            "UPDATE saved_games SET record = 'still bad' WHERE variant = '{\"klondike\":\"one\"}'",
            [],
        )
        .expect("corrupt deal B");
    }
    storage
        .clear_saved_game(KLONDIKE, deal_b.id)
        .expect("matching corrupt clear removes row");
    assert_eq!(
        storage.load_saved_game(KLONDIKE).expect("row removed"),
        None
    );
}
