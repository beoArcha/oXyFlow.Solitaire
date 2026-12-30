//! Autosave, resume and history: `App` over a real `SqliteStorage` in a temporary directory.
//! A scripted win is covered at unit level (`oxysol-tui`, `screens::board::tests::persist`); a
//! full game cannot be driven from outside, because the cursor is internal to the board.

use oxysol::solver::ThreadSolver;
use oxysol::storage::quarantine_path;
use oxysol::theme::load_user_theme;
use oxysol_core::{DrawCount, PileSnapshot, Session, Variant};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::theme::{ThemeId, UserTheme};
use oxysol_tui::{Outcome, Proof, Screen, Settings, Storage};

use self::failing::FailingSaves;
use super::support::app::TestApp;
use super::support::home::TempHome;
use super::support::menu::open_main_menu;

mod failing;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const FREECELL: Variant = Variant::FreeCell(oxysol_core::FreeCellRules::Classic);
const SEED: u64 = 77;
/// A FreeCell seed the solver proves winnable, so the proof the application stores is known.
const PROVED_SEED: u64 = 0;

fn launch(storage: Box<dyn Storage>) -> TestApp {
    TestApp::new(storage, SEED)
}

fn piles(app: &TestApp) -> Vec<PileSnapshot> {
    app.app
        .board()
        .session()
        .map(|session| session.game().piles())
        .unwrap_or_default()
}

fn position(app: &TestApp) -> Option<usize> {
    app.app.board().session().map(|s| s.record().cursor)
}

fn play_some_moves(app: &mut TestApp) {
    open_main_menu(app, "new_game", false);
    app.press(KeyCode::Enter);
    app.type_char('s');
    app.wait(30);
    app.type_char('s');
    app.type_char('s');
    app.type_char('u');
    app.wait(12);
}

#[test]
fn resume_in_a_new_app_restores_piles_history_seed_and_time() {
    let home = TempHome::new();
    let mut first = launch(Box::new(home.open()));
    play_some_moves(&mut first);
    let dealt = piles(&first);
    assert_eq!(position(&first), Some(2));
    let played = first.app.board().elapsed(first.now());
    assert_eq!(played, std::time::Duration::from_secs(42));
    first.press(KeyCode::Esc);
    drop(first);

    let mut second = launch(Box::new(home.open()));
    assert_eq!(second.app.screen(), Screen::MainMenu);
    assert!(second.app.modal().is_none());
    open_main_menu(&mut second, "resume", true);
    assert_eq!(second.app.screen(), Screen::Board);
    assert_eq!(piles(&second), dealt);
    assert_eq!(position(&second), Some(2));
    assert!(
        second
            .app
            .board()
            .session()
            .is_some_and(|s| s.seed() == SEED && s.variant() == KLONDIKE)
    );
    assert_eq!(second.app.board().elapsed(second.now()), played);

    second.type_char('r');
    assert_eq!(position(&second), Some(3));
    second.type_char('u');
    second.type_char('u');
    assert_eq!(position(&second), Some(1));
}

#[test]
fn quitting_keeps_the_save_and_leaves_the_history_row_open() {
    let home = TempHome::new();
    let mut player = launch(Box::new(home.open()));
    play_some_moves(&mut player);
    player.type_char('q');
    player.press(KeyCode::Left);
    player.press(KeyCode::Enter);
    assert!(player.app.should_quit());
    drop(player);

    let storage = home.open();
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if g.record.cursor == 2));
    assert!(matches!(
        storage.history(),
        Ok(ref r) if r.len() == 1 && r[0].seed == SEED && r[0].outcome.is_none()
    ));
}

#[test]
fn dealing_over_a_save_records_the_old_game_as_abandoned() {
    let home = TempHome::new();
    let mut player = launch(Box::new(home.open()));
    play_some_moves(&mut player);
    player.type_char('n');
    assert_eq!(position(&player), Some(2), "the question comes first");
    player.press(KeyCode::Left);
    player.press(KeyCode::Enter);
    assert_eq!(position(&player), Some(0));
    drop(player);

    let storage = home.open();
    let rows = storage.history().expect("the history reads");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].seed, SEED);
    assert_eq!(rows[0].outcome, Some(Outcome::Abandoned));
    assert_eq!(rows[0].elapsed_ms, Some(42_000));
    assert_eq!(rows[1].outcome, None);
    assert!(matches!(storage.load_game(), Ok(Some(ref g)) if g.record.cursor == 0));
}

#[test]
fn a_corrupt_save_alerts_is_removed_and_the_menu_stays() {
    let home = TempHome::new();
    let mut player = launch(Box::new(home.open()));
    play_some_moves(&mut player);
    drop(player);
    let conn = home.connect();
    let broken = conn.execute(
        "UPDATE saved_games SET record = 'not json' WHERE game_id = 1",
        [],
    );
    assert_eq!(broken.ok(), Some(1));
    drop(conn);

    let mut player = launch(Box::new(home.open()));
    assert_eq!(player.app.screen(), Screen::MainMenu);
    assert!(player.alert());
    player.press(KeyCode::Enter);
    assert!(player.app.modal().is_none());
    assert_eq!(player.app.screen(), Screen::MainMenu);
    drop(player);

    assert!(matches!(home.open().load_game(), Ok(None)));
}

#[test]
fn a_corrupt_latest_save_is_discarded_and_an_older_valid_save_still_resumes() {
    let home = TempHome::new();
    let mut storage = home.open();
    let spider_variant = Variant::Spider(oxysol_core::SuitCount::One);
    let klondike_id = storage
        .start_game(KLONDIKE, SEED, oxysol_core::GameOptions::DEFAULT, true)
        .expect("klondike starts");
    let klondike_saved = oxysol_tui::SavedGame {
        id: klondike_id,
        record: Session::new(KLONDIKE, SEED).record(),
        elapsed_ms: 14_000,
        undo_allowed: true,
    };
    storage.save_game(&klondike_saved).expect("klondike saves");
    let spider_id = storage
        .start_game(spider_variant, 99, oxysol_core::GameOptions::DEFAULT, true)
        .expect("spider starts");
    storage
        .save_game(&oxysol_tui::SavedGame {
            id: spider_id,
            record: Session::new(spider_variant, 99).record(),
            elapsed_ms: 2_000,
            undo_allowed: true,
        })
        .expect("spider saves");
    drop(storage);

    let conn = home.connect();
    let broken = conn.execute(
        "UPDATE saved_games SET record = 'not json' WHERE variant = '{\"spider\":\"one\"}'",
        [],
    );
    assert_eq!(broken.ok(), Some(1));
    drop(conn);

    let mut player = launch(Box::new(home.open()));
    assert_eq!(player.app.screen(), Screen::MainMenu);
    assert!(player.alert());
    player.press(KeyCode::Enter);
    assert!(player.app.modal().is_none());
    open_main_menu(&mut player, "resume", true);
    assert_eq!(player.app.screen(), Screen::Board);
    assert!(
        player
            .app
            .board()
            .session()
            .is_some_and(|session| session.variant() == KLONDIKE && session.seed() == SEED)
    );
}

#[test]
fn another_window_adding_updating_or_finishing_a_deal_while_the_list_is_open_never_loses_it() {
    let home = TempHome::new();
    let mut window1 = launch(Box::new(home.open()));
    open_main_menu(&mut window1, "new_game", false);
    assert_eq!(window1.app.screen(), Screen::GameSelect);

    let mut window2 = home.open();
    let mut klondike_session = Session::new(KLONDIKE, 101);
    assert_eq!(klondike_session.apply(oxysol_core::Move::Stock), Ok(()));
    let klondike_id = window2
        .start_game(KLONDIKE, 101, oxysol_core::GameOptions::DEFAULT, true)
        .expect("window 2 starts klondike");
    window2
        .save_game(&oxysol_tui::SavedGame {
            id: klondike_id,
            record: klondike_session.record(),
            elapsed_ms: 8_000,
            undo_allowed: true,
        })
        .expect("window 2 saves klondike");
    drop(window2);

    window1.press(KeyCode::Enter);
    assert_eq!(window1.app.screen(), Screen::Board);
    assert!(
        window1
            .app
            .board()
            .session()
            .is_some_and(|s| s.variant() == KLONDIKE && s.seed() == 101 && s.moves_made() == 1),
        "window 1 resumed window 2's deal instead of overwriting it"
    );

    window1.press(KeyCode::Esc);
    open_main_menu(&mut window1, "new_game", true);
    let mut window2 = home.open();
    assert_eq!(klondike_session.apply(oxysol_core::Move::Stock), Ok(()));
    window2
        .save_game(&oxysol_tui::SavedGame {
            id: klondike_id,
            record: klondike_session.record(),
            elapsed_ms: 19_000,
            undo_allowed: true,
        })
        .expect("window 2 advances klondike");
    drop(window2);

    window1.press(KeyCode::Enter);
    assert!(
        window1
            .app
            .board()
            .session()
            .is_some_and(|s| s.moves_made() == 2),
        "window 1 resumed window 2's updated deal"
    );
    assert_eq!(
        window1.app.board().elapsed(window1.now()),
        std::time::Duration::from_secs(19)
    );

    window1.press(KeyCode::Esc);
    open_main_menu(&mut window1, "new_game", true);
    let mut window2 = home.open();
    window2
        .finish_game(klondike_id, Outcome::Won, 25_000, 52)
        .expect("window 2 finishes klondike");
    window2
        .clear_saved_game(KLONDIKE, klondike_id)
        .expect("window 2 clears klondike");
    drop(window2);

    window1.press(KeyCode::Enter);
    assert!(
        window1
            .app
            .board()
            .session()
            .is_some_and(|s| s.variant() == KLONDIKE && s.seed() != 101 && s.moves_made() == 0),
        "window 1 dealt a fresh game after window 2 finished it"
    );
    let history = home.open().history().expect("history reads");
    assert_eq!(history[0].id, klondike_id);
    assert_eq!(history[0].outcome, Some(Outcome::Won));
}

#[test]
fn another_window_adding_a_deal_while_picking_a_seed_causes_a_question_before_replacing_it() {
    let home = TempHome::new();
    let mut window1 = launch(Box::new(home.open()));
    let mut window2 = home.open();
    let mut klondike_session = Session::new(KLONDIKE, 202);
    assert_eq!(klondike_session.apply(oxysol_core::Move::Stock), Ok(()));
    let id = window2
        .start_game(KLONDIKE, 202, oxysol_core::GameOptions::DEFAULT, true)
        .expect("window 2 starts klondike");
    window2
        .save_game(&oxysol_tui::SavedGame {
            id,
            record: klondike_session.record(),
            elapsed_ms: 4_000,
            undo_allowed: true,
        })
        .expect("window 2 saves klondike");
    drop(window2);

    open_main_menu(&mut window1, "new_game_from_seed", false);
    window1.press(KeyCode::Enter);
    window1.press(KeyCode::Enter);
    window1.type_char('3');
    window1.type_char('0');
    window1.type_char('3');
    window1.press(KeyCode::Enter);
    assert!(matches!(
        window1.app.modal(),
        Some(oxysol_tui::Modal::Text(oxysol_tui::TextDialog::Confirm {
            prompt: "menu.confirm.start_over_saved",
            ..
        }))
    ));
}

#[test]
fn a_damaged_database_alerts_once_and_the_next_start_is_quiet() {
    let home = TempHome::new();
    std::fs::write(home.database_file(), b"not a database".repeat(80)).expect("the damaged file");

    let mut player = launch(Box::new(home.open()));
    assert_eq!(player.app.screen(), Screen::MainMenu);
    assert_eq!(player.alert_key(), Some("common.error.database_damaged"));
    player.press(KeyCode::Enter);
    assert!(player.app.modal().is_none());
    play_some_moves(&mut player);
    drop(player);
    assert!(quarantine_path(&home.database_file()).exists());

    let player = launch(Box::new(home.open()));
    assert!(player.app.modal().is_none());
    assert!(matches!(home.open().load_game(), Ok(Some(_))));
}

#[test]
fn a_damaged_database_and_an_unreadable_theme_alert_one_after_the_other() {
    let home = TempHome::new();
    std::fs::write(home.database_file(), b"not a database".repeat(80)).expect("the damaged file");
    std::fs::write(home.paths().theme_file(), "field_edge = ").expect("the broken theme");

    let theme = load_user_theme(home.paths());
    let mut player = TestApp::with_user_theme(Box::new(home.open()), SEED, theme);
    let first = player.alert_key();
    player.press(KeyCode::Enter);
    let second = player.alert_key();
    player.press(KeyCode::Enter);
    assert!(player.app.modal().is_none());
    let shown = [first, second];
    assert!(
        shown.contains(&Some("common.error.database_damaged")),
        "{shown:?}"
    );
    assert!(
        shown.contains(&Some("settings.theme.user_unreadable")),
        "{shown:?}"
    );
}

#[test]
fn an_unreplayable_save_alerts_and_is_removed() {
    let home = TempHome::new();
    let mut player = launch(Box::new(home.open()));
    play_some_moves(&mut player);
    drop(player);
    let mut record = Session::new(KLONDIKE, SEED).record();
    record.cursor = 9;
    let json = serde_json::to_string(&record).expect("the record serializes");
    let conn = home.connect();
    let updated = conn.execute(
        "UPDATE saved_games SET record = ?1 WHERE game_id = 1",
        [json],
    );
    assert_eq!(updated.ok(), Some(1));
    drop(conn);

    let mut player = launch(Box::new(home.open()));
    player.press(KeyCode::Enter);
    assert_eq!(player.app.screen(), Screen::MainMenu);
    assert!(player.alert());
    drop(player);

    let storage = home.open();
    assert!(matches!(storage.load_game(), Ok(None)));
    assert!(matches!(storage.history(), Ok(ref r) if r[0].outcome == Some(Outcome::Abandoned)));
}

#[test]
fn a_storage_that_fails_on_write_alerts_once_and_the_game_goes_on() {
    let home = TempHome::new();
    let mut player = launch(Box::new(FailingSaves(home.open())));
    player.press(KeyCode::Enter);
    player.press(KeyCode::Enter);
    let mut alerts = usize::from(player.alert());
    if player.alert() {
        player.press(KeyCode::Enter);
    }
    for key in ['s', 's', 's', 'u', 's'] {
        player.type_char(key);
        if player.alert() {
            alerts += 1;
            player.press(KeyCode::Enter);
        }
    }
    assert_eq!(alerts, 1);
    assert_eq!(player.app.screen(), Screen::Board);
    assert_eq!(position(&player), Some(3));
    player.press(KeyCode::Esc);
    assert!(!player.alert());
}

#[test]
fn a_restart_without_undo_is_stored_at_once_and_survives_quit_and_resume() {
    let home = TempHome::new();
    let mut player = launch(Box::new(home.open()));
    player.press(KeyCode::Enter);
    player.type_char('u');
    player.press(KeyCode::Enter);
    player.type_char('s');
    player.type_char('R');
    player.press(KeyCode::Left);
    player.press(KeyCode::Enter);
    assert_eq!(player.app.board().restarts(), 1);
    let stored = home.open().history();
    assert!(matches!(stored, Ok(ref rows) if rows[0].counters.restarts == 1));
    player.type_char('s');
    drop(player);

    let mut second = launch(Box::new(home.open()));
    second.press(KeyCode::Enter);
    assert_eq!(second.app.board().restarts(), 1);
    assert!(!second.app.board().undo_allowed());
}

#[test]
fn a_user_theme_file_loads_or_alerts_its_reason() {
    let (home, app) = app_with_theme_file(&custom_theme());
    assert!(app.app.modal().is_none());
    assert_eq!(app.app.settings().theme, ThemeId::Custom);
    assert!(matches!(
        load_user_theme(home.paths()),
        UserTheme::Valid(palette) if palette.background.rgb == [16, 20, 30]
    ));
    drop(app);

    let invalid = custom_theme().replace("field_edge = false", "field_edge = ");
    let (_home, app) = app_with_theme_file(&invalid);
    assert_eq!(app.alert_key(), Some("settings.theme.user_unreadable"));
    assert_eq!(app.app.settings().theme, ThemeId::Dark);

    let low_contrast = custom_theme().replace(
        "text = { rgb = [232, 236, 244], ansi16 = \"white\" }",
        "text = { rgb = [30, 34, 44], ansi16 = \"white\" }",
    );
    let (_home, app) = app_with_theme_file(&low_contrast);
    assert_eq!(app.alert_key(), Some("settings.theme.user_low_contrast"));
    assert_eq!(app.app.settings().theme, ThemeId::Dark);
}

fn custom_theme() -> String {
    include_str!("../../assets/themes/dark.toml").replace(
        "background = { rgb = [24, 28, 38], ansi16 = \"black\" }",
        "background = { rgb = [16, 20, 30], ansi16 = \"black\" }",
    )
}

fn app_with_theme_file(theme: &str) -> (TempHome, TestApp) {
    let home = TempHome::new();
    assert!(std::fs::write(home.paths().theme_file(), theme).is_ok());
    let mut storage = home.open();
    assert!(
        storage
            .save_settings(&Settings {
                theme: ThemeId::Custom,
                ..Settings::default()
            })
            .is_ok()
    );
    drop(storage);
    let user_theme = load_user_theme(home.paths());
    let app = TestApp::with_user_theme(Box::new(home.open()), SEED, user_theme);
    (home, app)
}

#[test]
fn a_chosen_deal_is_proved_by_the_solver_thread_and_the_proof_reaches_the_storage() {
    let home = TempHome::new();
    let mut storage = home.open();
    assert!(
        storage
            .save_settings(&Settings {
                favourites: vec![FREECELL],
                ..Settings::default()
            })
            .is_ok()
    );
    drop(storage);

    let solver = ThreadSolver::spawn().expect("the solver threads start");
    let mut player = TestApp::with_solver(Box::new(home.open()), Box::new(solver), PROVED_SEED);
    player.press(KeyCode::Enter);
    assert_eq!(player.app.screen(), Screen::Board);
    assert!(
        player.app.board().session().is_some_and(|session| {
            session.variant() == FREECELL && session.seed() == PROVED_SEED
        }),
        "the favourite game is dealt from the seed it was started with"
    );

    player.tick_until(|| stored_proof(&home).is_some());
    drop(player);

    let rows = home.open().history().expect("the history reads");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].variant, FREECELL);
    assert_eq!(rows[0].seed, PROVED_SEED);
    assert_eq!(rows[0].proof, Some(Proof::Winnable));
}

fn stored_proof(home: &TempHome) -> Option<String> {
    let conn = home.connect();
    conn.query_row("SELECT proof FROM games ORDER BY id LIMIT 1", [], |row| {
        row.get(0)
    })
    .expect("the proof of the only game reads")
}
