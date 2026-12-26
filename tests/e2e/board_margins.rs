//! The board beside its panels and docked help: no card or aura is cut at an edge, and the panels
//! come and go with the width.

use oxysol_core::PileRef;
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::settings::DockSide;
use tempfile::TempDir;

use crate::support::board::{
    GUIDE_TITLE, MOVES_TITLE, focus_pile, focus_tableau, folder, returning, start_klondike,
};
use crate::support::harness::{Harness, STANDARD_SIZE, Setup, WIDE_SIZE};

/// Klondike, Draw 1, just dealt on a terminal of `size`, with both panels and help docked at `dock`.
fn klondike(folder: &TempDir, size: (u16, u16), dock: DockSide) -> Harness {
    let mut h = Setup {
        size,
        ..returning(|settings| {
            settings.help_dock = dock;
            settings.moves_panel = true;
        })
    }
    .open(folder.path());
    start_klondike(&mut h);
    h
}

/// Asserts that the card under the cursor is drawn whole with its aura on every side; above a card
/// that lies on another one stands that other card.
fn assert_whole_aura(h: &mut Harness, pile: PileRef) {
    h.draw();
    let place = h
        .app
        .board()
        .placed()
        .and_then(|board| board.pile(pile))
        .expect("the pile is on the board");
    let card = place.cards.last().copied().unwrap_or(place.slot);
    let first = card.y == place.slot.y;
    assert!(
        card.x > 0 && card.y > 0,
        "{pile:?} touches the edge: {card:?}"
    );
    let rows: Vec<Vec<char>> = h
        .lines()
        .iter()
        .map(|line| line.chars().collect())
        .collect();
    let (left, right) = (usize::from(card.left()), usize::from(card.right()));
    let (top, bottom) = (usize::from(card.top()), usize::from(card.bottom()));
    let mut around = vec![rows[bottom][left]];
    around.extend((top..bottom).flat_map(|row| [rows[row][left - 1], rows[row][right]]));
    if first {
        around.push(rows[top - 1][left]);
    }
    assert!(
        around.iter().all(|cell| *cell == '░'),
        "{pile:?} {around:?}\n{}",
        h.text()
    );
}

#[test]
fn j_brd_23_every_edge_of_the_board_keeps_its_margin_beside_docked_help() {
    for dock in [DockSide::Right, DockSide::Left] {
        for pile in [
            PileRef::Stock,
            PileRef::Foundation(3),
            PileRef::Tableau(0),
            PileRef::Tableau(6),
        ] {
            let folder = folder();
            let mut h = klondike(&folder, WIDE_SIZE, dock);
            h.press_until(KeyCode::Tab, |h| focus_pile(h) == Some(pile));
            assert_whole_aura(&mut h, pile);
            h.type_char('?');
            let text = h.text();
            for panel in [GUIDE_TITLE, MOVES_TITLE, "◄ Keys ►"] {
                assert!(text.contains(panel), "{panel}: {text}");
            }
            assert_whole_aura(&mut h, pile);
        }
    }
}

#[test]
fn j_brd_23_the_dock_key_and_button_move_help_round_the_board() {
    let docks: [fn(&mut Harness); 2] = [|h| h.type_char('d'), |h| h.click_on("Dock: ")];
    for dock in docks {
        let folder = folder();
        let mut h = klondike(&folder, WIDE_SIZE, DockSide::Centre);
        h.type_char('?');
        for side in [DockSide::Right, DockSide::Left, DockSide::Centre] {
            dock(&mut h);
            assert_eq!(h.saved_settings().help_dock, side);
            if side != DockSide::Centre {
                assert_whole_aura(&mut h, PileRef::Tableau(0));
            }
        }
    }
}

#[test]
fn j_brd_23_the_panels_close_and_open_across_the_width_they_need() {
    let folder = folder();
    let mut h = klondike(&folder, STANDARD_SIZE, DockSide::Centre);
    h.resize(STANDARD_SIZE.0 - 1, STANDARD_SIZE.1);
    let text = h.text();
    assert!(!text.contains(GUIDE_TITLE) && !text.contains(MOVES_TITLE));
    for key in ['g', 'v'] {
        h.resize(STANDARD_SIZE.0 - 1, STANDARD_SIZE.1);
        h.draw();
        h.type_char(key);
        assert!(h.modal().is_some());
        h.resize(STANDARD_SIZE.0, STANDARD_SIZE.1);
        assert!(h.modal().is_none());
        let text = h.text();
        assert!(text.contains(GUIDE_TITLE) && text.contains(MOVES_TITLE));
    }
    for title in [GUIDE_TITLE, MOVES_TITLE] {
        h.click_on(title);
        assert!(!h.text().contains(title));
    }
    focus_tableau(&mut h, 0);
    assert_whole_aura(&mut h, PileRef::Tableau(0));
}
