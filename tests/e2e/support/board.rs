//! Playing on the board of a [`Harness`] with the keys and with the mouse.

use std::path::Path;

use oxysol_core::{GameOptions, PileRef, Variant};
use oxysol_tui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};
use oxysol_tui::{Modal, Screen, Settings};
use tempfile::TempDir;

use super::deals::Deal;
use super::harness::{Harness, Setup};

/// The name of Klondike, Draw 1, in the game menu.
pub(crate) const KLONDIKE_ONE_LABEL: &str = "Klondike, Draw 1";

/// The titles of the side panels.
pub(crate) const GUIDE_TITLE: &str = "Guide (g: hide)";
pub(crate) const MOVES_TITLE: &str = "Possible moves (v: hide)";

/// The row above the board with the seed, the time and the moves.
pub(crate) fn header_line(h: &mut Harness) -> String {
    h.lines()
        .into_iter()
        .find(|line| line.contains("seed "))
        .expect("the board header is drawn")
}

/// The row under the board that says what lies under the cursor and what happened last.
pub(crate) fn now_line(h: &mut Harness) -> String {
    h.lines()
        .into_iter()
        .find(|line| line.contains("Now: "))
        .expect("the board says what is under the cursor")
}

/// The row under the board with the keys that help now.
pub(crate) fn do_line(h: &mut Harness) -> String {
    h.lines()
        .into_iter()
        .find(|line| line.contains("Do: "))
        .expect("the board names its keys")
}

/// The moves and draws the running game counts.
pub(crate) fn moves(h: &Harness) -> usize {
    h.app.board().session().expect("a game runs").moves_made()
}

/// Opens `setup` in `folder`, without auto-finish, on a game of `deal` that an earlier run left
/// after the first `count` moves of its line, and resumes it.
pub(crate) fn open_deal(folder: &Path, deal: &Deal, mut setup: Setup, count: usize) -> Harness {
    let mut settings = setup.stored_settings.take().unwrap_or_default();
    settings.auto_finish = false;
    setup.stored_settings = Some(settings);
    open_deal_as_set(folder, deal, setup, count)
}

/// Does what [`open_deal`] does and keeps the auto-finish as `setup` has it.
pub(crate) fn open_deal_as_set(folder: &Path, deal: &Deal, setup: Setup, count: usize) -> Harness {
    let settings = Settings {
        game_options: deal.options,
        ..setup.stored_settings.clone().unwrap_or_default()
    };
    let mut h = Setup {
        saved_game: Some(deal.play_first(count, deal.options)),
        stored_settings: Some(settings),
        ..setup
    }
    .open(folder);
    h.click_on("Resume");
    assert_eq!(h.screen(), Screen::Board);
    h.draw();
    h
}

/// The pile under the cursor.
pub(crate) fn focus_pile(h: &mut Harness) -> Option<PileRef> {
    h.app.board().marks().focus.map(|pos| pos.pile)
}

/// Walks the cursor to the tableau `column` with the arrow keys.
pub(crate) fn focus_tableau(h: &mut Harness, column: u8) {
    let mut reached = false;
    let mut seen = None;
    for _ in 0..10 {
        seen = focus_pile(h);
        match seen {
            Some(PileRef::Tableau(current)) if current == column => {
                reached = true;
                break;
            }
            Some(PileRef::Tableau(current)) if current < column => h.press(KeyCode::Right),
            Some(PileRef::Tableau(_)) => h.press(KeyCode::Left),
            _ => break,
        }
    }
    assert!(
        reached,
        "column {column} was not reached; the cursor is on {seen:?}"
    );
}

/// Starts Klondike, Draw 1, from the main menu with the keys.
pub(crate) fn start_klondike(h: &mut Harness) {
    h.press(KeyCode::Enter);
    assert_eq!(h.screen(), Screen::GameSelect);
    h.focus_variant(KLONDIKE_ONE_LABEL);
    h.press(KeyCode::Enter);
    assert_eq!(h.screen(), Screen::Board);
    h.draw();
    assert_eq!(focus_pile(h), Some(PileRef::Tableau(0)));
}

/// Carries the top card of the fourth column onto the first one with the keys: a legal first move
/// of Klondike seed 5.
pub(crate) fn play_seed_five_move(h: &mut Harness) {
    focus_tableau(h, 3);
    h.press(KeyCode::Enter);
    let marks = h.app.board().marks();
    assert_eq!(
        marks.selected.map(|pos| pos.pile),
        Some(PileRef::Tableau(3))
    );
    assert!(marks.targets.contains(&PileRef::Tableau(0)));
    assert!(h.text().contains("Carrying:"));
    focus_tableau(h, 0);
    h.press(KeyCode::Enter);
}

/// A cell of the top card of `pile` as drawn now, or of its empty slot.
pub(crate) fn cell_of(h: &mut Harness, pile: PileRef) -> (u16, u16) {
    h.draw();
    let geometry = h.app.board().placed().expect("the board is drawn");
    let placed = geometry.pile(pile).expect("the game has the pile");
    let rect = placed.cards.last().copied().unwrap_or(placed.slot);
    (rect.x + rect.width / 2, rect.y + rect.height / 2)
}

/// Clicks the top card of `pile`, or its empty slot.
pub(crate) fn click_pile(h: &mut Harness, pile: PileRef) {
    let (column, row) = cell_of(h, pile);
    h.click(column, row);
}

/// Drags the top card of `from` onto `to` with the left mouse button.
pub(crate) fn drag(h: &mut Harness, from: PileRef, to: PileRef) {
    let source = cell_of(h, from);
    let target = cell_of(h, to);
    h.mouse(MouseEventKind::Down(MouseButton::Left), source);
    h.mouse(MouseEventKind::Drag(MouseButton::Left), target);
    h.mouse(MouseEventKind::Up(MouseButton::Left), target);
}

/// Asserts that the screen shows `expected` somewhere.
pub(crate) fn assert_shown(h: &mut Harness, expected: &str) {
    let text = h.text();
    assert!(text.contains(expected), "expected {expected}:\n{text}");
}

/// Asserts that the screen shows `unexpected` nowhere.
pub(crate) fn assert_hidden(h: &mut Harness, unexpected: &str) {
    let text = h.text();
    assert!(!text.contains(unexpected), "{unexpected}:\n{text}");
}

/// Asserts that the row under the board says `expected`.
pub(crate) fn assert_now(h: &mut Harness, expected: &str) {
    let line = now_line(h);
    assert!(line.contains(expected), "expected {expected}: {line}");
}

/// Asserts that the row above the board says `expected`.
pub(crate) fn assert_header(h: &mut Harness, expected: &str) {
    let line = header_line(h);
    assert!(line.contains(expected), "expected {expected}: {line}");
}

/// The game on the board: its variant, seed, rule options and whether undo is on.
pub(crate) fn dealt(h: &Harness) -> (Variant, u64, GameOptions, bool) {
    assert_eq!((h.screen(), h.modal()), (Screen::Board, None));
    let board = h.app.board();
    let record = board.session().expect("a game is on the board").record();
    (
        record.variant,
        record.seed,
        record.options,
        board.undo_allowed(),
    )
}

/// How many cards lie in `pile`.
pub(crate) fn cards_in(h: &Harness, pile: PileRef) -> usize {
    let game = h.app.board().session().expect("a game runs").game();
    game.piles()
        .iter()
        .find(|snapshot| snapshot.pile == pile)
        .expect("the game has the pile")
        .cards
        .len()
}

/// Clicks the row `label` in the window of possible moves, which stays open unless the move opens
/// another one, and closes it.
pub(crate) fn click_move(h: &mut Harness, label: &str) {
    h.type_char('v');
    assert!(matches!(h.modal(), Some(Modal::Moves(_))));
    h.click_on(label);
    if matches!(h.modal(), Some(Modal::Moves(_))) {
        h.press(KeyCode::Esc);
        assert!(h.modal().is_none());
    }
}

/// A start at the smallest size with the settings of a returning player after `change`.
pub(crate) fn returning(change: impl FnOnce(&mut Settings)) -> Setup {
    let mut settings = Settings {
        low_vision_offered: true,
        ..Settings::default()
    };
    change(&mut settings);
    Setup::with_settings(settings)
}

/// Klondike, Draw 1, just dealt under the settings of a returning player after `change`.
pub(crate) fn klondike_with(folder: &TempDir, change: impl FnOnce(&mut Settings)) -> Harness {
    let mut h = returning(change).open(folder.path());
    start_klondike(&mut h);
    h
}

/// The folder of one journey, removed when the journey ends.
pub(crate) fn folder() -> TempDir {
    tempfile::tempdir().expect("a temporary folder for the journey")
}
