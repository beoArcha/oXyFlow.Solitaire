//! The keys that move by rows of piles: `Shift+Up` and `Shift+Down` with `PgUp` and `PgDn`, `Home`
//! and `End`, and `Left` and `Right` round the ends of a row.

use std::collections::BTreeMap;

use oxysol_core::{DrawCount, FreeCellRules, PileSnapshot};
use ratatui::crossterm::event::{KeyEvent, KeyModifiers};

use super::*;
use crate::input::Input;
use crate::screens::board::cursor::focusable;
use crate::settings::Settings;

const SEED: u64 = 5;
const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const FREECELL: Variant = Variant::FreeCell(FreeCellRules::Classic);

fn shifted(h: &mut Harness, code: KeyCode) {
    h.send(Input::Key(KeyEvent::new(code, KeyModifiers::SHIFT)));
}

/// Puts the cursor on `pile` as if it had not come there by rows.
fn stand_on(h: &mut Harness, pile: PileRef) {
    h.app.board_mut().pointer = Default::default();
    put_cursor(h, pile);
}

/// The rows of the drawn table from top to bottom, each left to right.
fn rows(h: &Harness) -> Vec<Vec<PileRef>> {
    let geometry = placed(h);
    let variant = session(h).variant();
    let mut rows: BTreeMap<u16, Vec<(u16, PileRef)>> = BTreeMap::new();
    let piles: Vec<PileSnapshot> = session(h).game().piles();
    for snapshot in piles.iter().filter(|snapshot| focusable(variant, snapshot)) {
        if let Some(pile) = geometry.pile(snapshot.pile) {
            let row = rows.entry(pile.slot.y).or_default();
            row.push((pile.slot.x, snapshot.pile));
        }
    }
    rows.into_values()
        .map(|mut row| {
            row.sort_by_key(|(x, _)| *x);
            row.into_iter().map(|(_, pile)| pile).collect()
        })
        .collect()
}

fn row_of(rows: &[Vec<PileRef>], pile: PileRef) -> usize {
    rows.iter()
        .position(|row| row.contains(&pile))
        .unwrap_or_else(|| panic!("{pile:?} is in no row"))
}

/// Checks the row keys from every pile of the drawn table. A card in hand, if any, must stay there.
fn check_every_row_key(h: &mut Harness, context: &str) {
    let rows = rows(h);
    let carrying = board(h).carrying();
    for (index, row) in rows.iter().enumerate() {
        let (first, last) = (row[0], row[row.len() - 1]);
        for &pile in row {
            for (code, other, expected) in [
                (KeyCode::Up, KeyCode::PageUp, index.saturating_sub(1)),
                (
                    KeyCode::Down,
                    KeyCode::PageDown,
                    (index + 1).min(rows.len() - 1),
                ),
            ] {
                stand_on(h, pile);
                shifted(h, code);
                let reached = cursor(h).0;
                assert_eq!(
                    row_of(&rows, reached),
                    expected,
                    "{context}: {code:?} from {pile:?}"
                );
                stand_on(h, pile);
                h.press(other);
                assert_eq!(cursor(h).0, reached, "{context}: {other:?} from {pile:?}");
            }
            stand_on(h, pile);
            h.press(KeyCode::Home);
            assert_eq!(cursor(h).0, first, "{context}: Home from {pile:?}");
            stand_on(h, pile);
            h.press(KeyCode::End);
            assert_eq!(cursor(h).0, last, "{context}: End from {pile:?}");
        }
        stand_on(h, first);
        h.press(KeyCode::Left);
        assert_eq!(cursor(h).0, last, "{context}: Left from {first:?}");
        h.press(KeyCode::Right);
        assert_eq!(cursor(h).0, first, "{context}: Right from {last:?}");
    }
    assert_eq!(board(h).carrying(), carrying, "{context}: the card in hand");
}

/// Picks up the first card that Enter picks up without playing it.
fn pick_up(h: &mut Harness) -> bool {
    let piles: Vec<PileRef> = rows(h).into_iter().flatten().collect();
    piles
        .into_iter()
        .filter(|pile| *pile != PileRef::Stock)
        .any(|pile| {
            stand_on(h, pile);
            h.press(KeyCode::Enter);
            board(h).carrying()
        })
}

#[test]
fn every_row_key_follows_the_drawn_rows_in_every_variant() {
    for variant in Variant::DEFINED {
        let mut h = start(variant, SEED);
        check_every_row_key(&mut h, &format!("{variant:?}"));
    }
}

#[test]
fn every_row_key_works_with_a_card_in_hand() {
    let mut carried = Vec::new();
    for variant in Variant::DEFINED {
        let found = (0..40).find_map(|seed| {
            let mut h = start(variant, seed);
            pick_up(&mut h).then_some(h)
        });
        let Some(mut h) = found else {
            continue;
        };
        h.app.apply(Effect::Apply(Settings {
            carry_navigation: crate::settings::CarryNavigation::EveryPile,
            ..h.app.settings().clone()
        }));
        carried.push(variant);
        check_every_row_key(&mut h, &format!("{variant:?} with a card in hand"));
    }
    let never: Vec<Variant> = Variant::DEFINED
        .into_iter()
        .filter(|variant| !carried.contains(variant))
        .collect();
    assert_eq!(
        never,
        [Variant::Golf, Variant::TriPeaks],
        "only Golf and TriPeaks play straight to the waste without holding a card"
    );
}

#[test]
fn a_row_key_leaves_the_moves_panel_for_the_board_in_every_variant() {
    for variant in Variant::DEFINED {
        for (code, modifiers) in [
            (KeyCode::Up, KeyModifiers::SHIFT),
            (KeyCode::Down, KeyModifiers::SHIFT),
            (KeyCode::PageUp, KeyModifiers::NONE),
            (KeyCode::PageDown, KeyModifiers::NONE),
            (KeyCode::Home, KeyModifiers::NONE),
            (KeyCode::End, KeyModifiers::NONE),
        ] {
            let key = Input::Key(KeyEvent::new(code, modifiers));
            let mut plain = wide(variant);
            plain.send(key.clone());
            let mut h = wide(variant);
            assert!(board(&h).moves_shown(), "{variant:?}");
            h.app.board_mut().panel_focus = Some(0);
            h.send(key);
            assert_eq!(board(&h).panel_focus, None, "{variant:?} {code:?}");
            assert_eq!(cursor(&h), cursor(&plain), "{variant:?} {code:?}");
        }
    }
}

fn wide(variant: Variant) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            moves_panel: true,
            ..Settings::for_caps(&TRUE_COLOR)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 160, 50);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.lines();
    h
}

#[test]
fn going_through_the_rows_and_back_ends_on_the_same_pile_in_every_variant() {
    for variant in Variant::DEFINED {
        let mut h = start(variant, SEED);
        let rows = rows(&h);
        for (index, row) in rows.iter().enumerate() {
            for &pile in row {
                for (away, back, steps) in [
                    (KeyCode::PageUp, KeyCode::PageDown, index),
                    (KeyCode::PageDown, KeyCode::PageUp, rows.len() - 1 - index),
                ] {
                    stand_on(&mut h, pile);
                    for _ in 0..steps {
                        h.press(away);
                    }
                    for _ in 0..steps {
                        h.press(back);
                    }
                    assert_eq!(cursor(&h).0, pile, "{variant:?}: {away:?} and back");
                }
            }
        }
    }
}

#[test]
fn a_step_along_the_upper_row_starts_a_new_way_down() {
    let mut h = start(KLONDIKE, SEED);
    stand_on(&mut h, PileRef::Tableau(2));
    h.press(KeyCode::PageUp);
    assert_eq!(cursor(&h).0, PileRef::Waste);
    h.press(KeyCode::End);
    h.press(KeyCode::PageDown);
    assert_eq!(cursor(&h).0, PileRef::Tableau(6));
}

#[test]
fn a_row_key_leaves_a_deep_card_at_once_and_does_not_take_the_run() {
    let mut h = start(FREECELL, 1);
    stand_on(&mut h, PileRef::Tableau(2));
    for _ in 0..3 {
        h.press(KeyCode::Up);
    }
    assert_eq!(cursor(&h), (PileRef::Tableau(2), 4));
    shifted(&mut h, KeyCode::Up);
    assert_eq!(cursor(&h), (PileRef::Cell(2), 1));
    shifted(&mut h, KeyCode::Down);
    assert_eq!(cursor(&h), (PileRef::Tableau(2), 1));
    shifted(&mut h, KeyCode::Down);
    assert_eq!(cursor(&h), (PileRef::Tableau(2), 1));
}

#[test]
fn removed_pyramid_cards_are_no_ends_of_a_row() {
    let gone = PileRef::Pyramid { row: 6, index: 6 };
    let variant = Variant::Pyramid(oxysol_core::PyramidRules::Relaxed);
    let opened = (0..200).find_map(|seed| {
        let session = Session::new(variant, seed);
        let removal = *session
            .legal_moves()
            .iter()
            .find(|mv| mv.source() == Some(gone) || mv.target() == Some(gone))?;
        Some(resumed(variant, seed, &[removal]))
    });
    let Some(mut h) = opened else {
        unreachable!("some deal can remove the last card of the bottom row at once")
    };
    assert!(!rows(&h).iter().flatten().any(|pile| *pile == gone));
    check_every_row_key(&mut h, "Pyramid with a gap");
}
