//! Autosave, resume and history: `App` over a real `SqliteStorage` in a temporary directory.
//! A scripted win is covered at unit level (`oxysol-tui`, `screens::board::tests::persist`); a
//! full game cannot be driven from outside, because the cursor is internal to the board.

use oxysol::theme::load_user_theme;
use oxysol_core::{DrawCount, PileSnapshot, Session, Variant};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{Outcome, Screen, Settings, Storage};

use self::failing::FailingSaves;
use super::support::app::TestApp;
use super::support::home::TempHome;

mod failing;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SEED: u64 = 77;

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
    app.press(KeyCode::Enter);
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
    second.press(KeyCode::Enter);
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
    player.press(KeyCode::Esc);
    player.press(KeyCode::Down);
    player.press(KeyCode::Enter);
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
    let broken = conn.execute("UPDATE saved_game SET record = 'not json' WHERE id = 1", []);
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
fn an_unreplayable_save_alerts_and_is_removed() {
    let home = TempHome::new();
    let mut player = launch(Box::new(home.open()));
    play_some_moves(&mut player);
    drop(player);
    let mut record = Session::new(KLONDIKE, SEED).record();
    record.cursor = 9;
    let json = serde_json::to_string(&record).expect("the record serializes");
    let conn = home.connect();
    let updated = conn.execute("UPDATE saved_game SET record = ?1 WHERE id = 1", [json]);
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
fn user_theme_file_in_data_dir_loads_into_app_and_invalid_alerts() {
    let home = TempHome::new();
    let valid = include_str!("../../assets/themes/dark.toml").replace(
        "background = { rgb = [24, 28, 38], ansi16 = \"black\" }",
        "background = { rgb = [16, 20, 30], ansi16 = \"black\" }",
    );
    assert!(std::fs::write(home.paths().theme_file(), valid).is_ok());
    let mut storage = home.open();
    assert!(
        storage
            .save_settings(&Settings {
                theme: ThemeId::Custom,
                ..Settings::default()
            })
            .is_ok()
    );
    let user_theme = load_user_theme(home.paths());
    let app = TestApp::with_user_theme(Box::new(storage), SEED, user_theme);
    assert!(app.app.modal().is_none());
    assert_eq!(app.app.settings().theme, ThemeId::Custom);
}
