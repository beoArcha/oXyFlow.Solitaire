//! Playing on the board of a [`Harness`] with the keys and with the mouse.

use oxysol_core::PileRef;
use oxysol_tui::Screen;
use oxysol_tui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};

use super::harness::Harness;

/// The name of Klondike, Draw 1, in the game menu.
pub(crate) const KLONDIKE_ONE_LABEL: &str = "Klondike, Draw 1";

/// The row above the board with the seed, the time and the moves.
pub(crate) fn header_line(h: &mut Harness) -> String {
    h.lines()
        .into_iter()
        .find(|line| line.contains("seed "))
        .expect("the board header is drawn")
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
fn cell_of(h: &mut Harness, pile: PileRef) -> (u16, u16) {
    h.draw();
    let geometry = h.app.board().placed().expect("the board is drawn");
    let placed = geometry.pile(pile).expect("the game has the pile");
    let rect = placed.cards.last().copied().unwrap_or(placed.slot);
    (rect.x + rect.width / 2, rect.y + rect.height / 2)
}

/// Drags the top card of `from` onto `to` with the left mouse button.
pub(crate) fn drag(h: &mut Harness, from: PileRef, to: PileRef) {
    let source = cell_of(h, from);
    let target = cell_of(h, to);
    h.mouse(MouseEventKind::Down(MouseButton::Left), source);
    h.mouse(MouseEventKind::Drag(MouseButton::Left), target);
    h.mouse(MouseEventKind::Up(MouseButton::Left), target);
}
