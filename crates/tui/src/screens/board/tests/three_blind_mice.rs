//! Three Blind Mice on the board: the reserve is named as one, gives its cards away and takes none,
//! and nothing speaks of a stock.

use oxysol_core::ScorpionRules;
use ratatui::layout::Rect;

use super::*;
use crate::action::{BoardCommand, BoardInput};
use crate::i18n::{Locale, set_locale};
use crate::test_support::{both_panels, compute};

const MICE: Variant = Variant::Scorpion(ScorpionRules::ThreeBlindMice);
const SIZES: [(u16, u16); 3] = [(100, 30), (130, 40), (200, 60)];
const RESERVE: [PileRef; 2] = [PileRef::Cell(0), PileRef::Cell(1)];
const SEEDS: u64 = 200;

fn sized(seed: u64, (width, height): (u16, u16)) -> Harness {
    set_locale(Locale::EnUs);
    let mut h = Harness::with(
        MemoryStorage {
            settings: Some(both_panels()),
            ..MemoryStorage::default()
        },
        TRUE_COLOR,
        width,
        height,
    );
    h.app.apply(Effect::Start {
        variant: MICE,
        seed: Some(seed),
        undo_allowed: true,
    });
    h
}

fn reserve_move(h: &Harness) -> Option<(PileRef, PileRef)> {
    legal(h).into_iter().find_map(|mv| match mv {
        Move::Transfer { from, to, .. } if RESERVE.contains(&from) => Some((from, to)),
        _ => None,
    })
}

fn with_playable_reserve() -> (Harness, PileRef, PileRef) {
    (1..SEEDS)
        .find_map(|seed| {
            let h = sized(seed, (130, 40));
            reserve_move(&h).map(|(from, to)| (h, from, to))
        })
        .expect("a seed with a playable reserve card")
}

#[test]
fn the_board_draws_cleanly_and_never_speaks_of_a_stock() {
    for size in SIZES {
        let mut h = sized(5, size);
        let lines = h.lines();
        assert_eq!(lines.len(), usize::from(size.1), "{size:?}");
        let full_width = |line: &String| line.chars().count() == usize::from(size.0);
        assert!(lines.iter().all(full_width), "{size:?}");
        let text = h.text().to_lowercase();
        for word in ["deals left", "deal a row", "stock", "waste over"] {
            assert!(!text.contains(word), "{size:?} {word}: {text}");
        }
    }
}

#[test]
fn the_reserve_and_the_foundations_stand_over_evenly_spaced_columns() {
    let piles = Session::new(MICE, 5).game().piles();
    for (width, height) in SIZES {
        let geometry = compute(MICE, &piles, Rect::new(0, 0, width, height));
        let x = |pile| geometry.pile(pile).map(|placed| placed.slot.x);
        let columns: Vec<u16> = (0..10).filter_map(|i| x(PileRef::Tableau(i))).collect();
        assert_eq!(columns.len(), 10);
        let pitch = columns[1] - columns[0];
        assert!(columns.windows(2).all(|pair| pair[1] - pair[0] == pitch));
        for index in 0..2u8 {
            let column = columns[usize::from(index)];
            assert_eq!(x(PileRef::Cell(index)), Some(column));
        }
        for index in 0..4u8 {
            let column = columns[usize::from(index) + 6];
            assert_eq!(x(PileRef::Foundation(index)), Some(column));
        }
    }
}

#[test]
fn the_moves_panel_has_no_stock_entry_and_scorpion_keeps_it() {
    let has_stock_entry = |h: &Harness| {
        let entries = board(h).move_entries();
        assert!(!entries.is_empty());
        entries
            .iter()
            .any(|entry| entry.action == BoardInput::Command(BoardCommand::Stock))
    };
    assert!(!has_stock_entry(&sized(5, (130, 40))));
    let scorpion = start(Variant::Scorpion(ScorpionRules::Classic), 5);
    assert!(has_stock_entry(&scorpion));
}

#[test]
fn a_picked_reserve_card_goes_back_with_esc() {
    let (mut h, from, _) = with_playable_reserve();
    let before = session(&h).game().piles();
    put_cursor(&mut h, from);
    assert!(h.text().contains("Now: Reserve "), "{}", h.text());
    h.press(KeyCode::Enter);
    assert!(board(&h).pick.is_some());
    assert!(h.text().contains("(from: Reserve "), "{}", h.text());
    h.press(KeyCode::Esc);
    assert!(board(&h).pick.is_none());
    assert_eq!(session(&h).game().piles(), before);
    assert_eq!(moves_made(&h), 0);
}

#[test]
fn an_emptied_reserve_place_is_never_a_target_and_refuses_a_drop() {
    let (mut h, from, to) = with_playable_reserve();
    drag(&mut h, from, to);
    assert_eq!(moves_made(&h), 1);
    assert_eq!(pile_len(&h, from), 0);
    put_cursor(&mut h, from);
    assert!(h.text().contains(": empty"), "{}", h.text());

    let sources: Vec<(PileRef, u8)> = legal(&h)
        .into_iter()
        .filter_map(|mv| match mv {
            Move::Transfer { from, count, .. } => Some((from, count)),
            _ => None,
        })
        .collect();
    assert!(!sources.is_empty());
    for (pile, count) in sources {
        h.app.board_mut().cursor = Cursor {
            pile,
            depth: usize::from(count),
        };
        h.press(KeyCode::Enter);
        let picked = board(&h).pick.as_ref().expect("a movable group");
        assert!(
            picked
                .choices
                .iter()
                .all(|choice| !choice.target.is_some_and(|pile| RESERVE.contains(&pile)))
        );
        put_cursor(&mut h, from);
        h.press(KeyCode::Enter);
        assert_eq!(moves_made(&h), 1, "{pile:?}");
        assert_eq!(pile_len(&h, from), 0);
        h.press(KeyCode::Esc);
    }
}
