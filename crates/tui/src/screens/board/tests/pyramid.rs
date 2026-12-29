use oxysol_core::{Move, PileRef, PyramidRules, Variant};
use ratatui::crossterm::event::KeyCode;

use super::mouse::pile_cell;
use super::*;
use crate::caps::TerminalCaps;
use crate::screens::board::cursor::{Dir, focusable, nearest};
use crate::settings::Settings;
use crate::test_support::{PLAIN, TRUE_COLOR};

const RELAXED: Variant = Variant::Pyramid(PyramidRules::Relaxed);
const PAIR_SEED: u64 = 13;
const KING_SEED: u64 = 1;
const STOCK_PAIR_SEED: u64 = 2;
/// A deal with a free king and a pair in the pyramid.
const KING_AND_PAIR_SEED: u64 = 6;

fn position(row: u8, index: u8) -> PileRef {
    PileRef::Pyramid { row, index }
}

#[test]
fn the_cursor_starts_at_the_bottom_left_of_the_pyramid() {
    let h = start(RELAXED, PAIR_SEED);
    assert_eq!(cursor(&h), (position(6, 0), 1));
}

#[test]
fn a_pair_is_picked_and_removed() {
    let mut h = start(RELAXED, PAIR_SEED);
    let (first, second) = (position(6, 4), position(6, 5));
    assert!(legal(&h).contains(&Move::Remove {
        first,
        second: Some(second)
    }));
    put_cursor(&mut h, first);
    h.press(KeyCode::Enter);
    assert!(board(&h).marks().targets.contains(&second));
    put_cursor(&mut h, second);
    h.press(KeyCode::Enter);
    assert_eq!(pile_len(&h, first), 0);
    assert_eq!(pile_len(&h, second), 0);
    assert_eq!(cues(&h), vec![SoundCue::CardPick, SoundCue::CardPlace]);
    assert_eq!(moves_made(&h), 1);
}

#[test]
fn a_pair_can_be_picked_from_its_second_card() {
    let mut h = start(RELAXED, PAIR_SEED);
    drag(&mut h, position(6, 5), position(6, 4));
    assert_eq!(pile_len(&h, position(6, 4)), 0);
    assert_eq!(pile_len(&h, position(6, 5)), 0);
}

#[test]
fn a_pair_with_the_stock_card_is_dropped_or_clicked_on_the_stock() {
    let ways: [fn(&mut Harness, PileRef); 2] = [
        |h, partner| drag(h, partner, PileRef::Stock),
        |h, partner| {
            click_pile(h, partner);
            click_pile(h, PileRef::Stock);
        },
    ];
    for way in ways {
        assert_stock_pair_leaves(way);
    }
}

#[test]
fn a_click_on_the_stock_draws_when_its_card_is_no_partner_of_the_pick() {
    let mut h = start(RELAXED, PAIR_SEED);
    let stock = pile_len(&h, PileRef::Stock);
    click_pile(&mut h, position(6, 4));
    assert!(!board(&h).marks().targets.contains(&PileRef::Stock));
    click_pile(&mut h, PileRef::Stock);
    assert_eq!(pile_len(&h, PileRef::Stock), stock - 1);
    assert_eq!(pile_len(&h, PileRef::Waste), 1);
}

fn click_pile(h: &mut Harness, pile: PileRef) {
    let (column, row) = pile_cell(h, pile).expect("the pile is drawn");
    h.click(column, row);
}

fn assert_stock_pair_leaves(way: fn(&mut Harness, PileRef)) {
    let mut h = start(RELAXED, STOCK_PAIR_SEED);
    let Some(Move::Remove {
        first: PileRef::Stock,
        second: Some(partner),
    }) = legal(&h).into_iter().find(|mv| {
        matches!(
            mv,
            Move::Remove {
                first: PileRef::Stock,
                second: Some(_)
            }
        )
    })
    else {
        unreachable!("seed 2 pairs the stock card")
    };
    let stock = pile_len(&h, PileRef::Stock);
    way(&mut h, partner);
    assert_eq!(pile_len(&h, PileRef::Waste), 0);
    assert_eq!(pile_len(&h, PileRef::Stock), stock - 1);
    assert_eq!(pile_len(&h, partner), 0);
}

#[test]
fn a_quick_move_on_the_stock_card_removes_a_pair() {
    let mut h = start(RELAXED, STOCK_PAIR_SEED);
    put_cursor(&mut h, PileRef::Stock);
    h.type_char('a');
    assert_eq!(moves_made(&h), 1);
    assert_eq!(cues(&h), vec![SoundCue::CardPlace]);
}

#[test]
fn a_king_is_removed_at_once() {
    let mut h = start(RELAXED, KING_SEED);
    let Some(Move::Remove {
        first: king,
        second: None,
    }) = legal(&h)
        .into_iter()
        .find(|mv| matches!(mv, Move::Remove { second: None, .. }))
    else {
        unreachable!("seed 1 has a king")
    };
    put_cursor(&mut h, king);
    h.press(KeyCode::Enter);
    assert_eq!(pile_len(&h, king), 0);
    assert_eq!(moves_made(&h), 1);
    assert_eq!(cues(&h), vec![SoundCue::CardPlace]);
    assert!(board(&h).marks().selected.is_none());
}

#[test]
fn a_king_is_removed_while_another_card_is_picked_and_that_card_stays() {
    let ways: [fn(&mut Harness, PileRef); 2] = [
        |h, pile| {
            put_cursor(h, pile);
            h.press(KeyCode::Enter);
        },
        click_pile,
    ];
    for way in ways {
        let mut h = start(RELAXED, KING_AND_PAIR_SEED);
        let moves = legal(&h);
        let king = moves.iter().find_map(|mv| match mv {
            Move::Remove {
                first,
                second: None,
            } => Some(*first),
            _ => None,
        });
        let paired = moves.iter().find_map(|mv| match mv {
            Move::Remove {
                first: first @ PileRef::Pyramid { .. },
                second: Some(_),
            } => Some(*first),
            _ => None,
        });
        let (Some(king), Some(paired)) = (king, paired) else {
            unreachable!("seed 6 has a free king and a pair")
        };
        way(&mut h, paired);
        assert!(board(&h).carrying());
        way(&mut h, king);
        assert_eq!(pile_len(&h, king), 0);
        assert_eq!(pile_len(&h, paired), 1);
        assert_eq!(moves_made(&h), 1);
        assert!(!board(&h).carrying());
    }
}

#[test]
fn a_covered_card_or_a_card_without_a_partner_is_refused_by_the_engine() {
    let mut h = start(RELAXED, PAIR_SEED);
    put_cursor(&mut h, position(0, 0));
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.error.blocked"));
    assert_eq!(moves_made(&h), 0);
    assert_eq!(cues(&h), vec![SoundCue::Illegal]);
}

#[test]
fn a_free_card_without_a_partner_says_that_nothing_makes_thirteen_with_it() {
    let ways: [fn(&mut Harness); 2] = [|h| h.press(KeyCode::Enter), |h| h.type_char('a')];
    for way in ways {
        let mut h = start(RELAXED, PAIR_SEED);
        let lonely = (0..7).map(|index| position(6, index)).find(|pile| {
            !legal(&h).iter().any(|mv| {
                matches!(mv, Move::Remove { first, second }
                    if first == pile || *second == Some(*pile))
            })
        });
        let Some(lonely) = lonely else {
            unreachable!("the deal has a free card without a partner")
        };
        put_cursor(&mut h, lonely);
        way(&mut h);
        assert_eq!(status(&h), Some("board.status.no_partner"));
        assert!(h.text().contains("No free card makes 13 with this one."));
        assert_eq!(moves_made(&h), 0);
        assert_eq!(cues(&h), vec![SoundCue::Illegal]);
    }
}

#[test]
fn a_click_on_a_card_without_a_partner_gives_the_same_reason() {
    let mut h = start(RELAXED, 5);
    click_pile(&mut h, position(6, 0));
    assert_eq!(status(&h), Some("board.status.no_partner"));
}

#[test]
fn a_wrong_partner_is_refused_with_the_pair_message() {
    let mut h = start(RELAXED, PAIR_SEED);
    let (first, second) = (position(6, 4), position(6, 5));
    let wrong = (0..7).map(|index| position(6, index)).find(|pile| {
        *pile != first
            && *pile != second
            && !legal(&h).contains(&Move::Remove {
                first,
                second: Some(*pile),
            })
    });
    put_cursor(&mut h, first);
    h.press(KeyCode::Enter);
    put_cursor(&mut h, wrong.unwrap_or(position(6, 0)));
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.error.not_a_pair"));
    assert!(board(&h).marks().selected.is_some());
}

#[test]
fn removed_positions_are_skipped_and_the_cursor_leaves_them() {
    let mut h = start(RELAXED, PAIR_SEED);
    drag(&mut h, position(6, 4), position(6, 5));
    assert!(focusable_cursor(&h));
    assert_ne!(cursor(&h).0, position(6, 5));
    h.lines();
    let piles = session(&h).game().piles();
    let geometry = placed(&h);
    for snapshot in piles.iter().filter(|s| focusable(RELAXED, s)) {
        for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let next = nearest(RELAXED, &piles, &geometry, snapshot.pile, dir);
            assert_ne!(next, Some(position(6, 4)));
            assert_ne!(next, Some(position(6, 5)));
        }
    }
}

fn focusable_cursor(h: &Harness) -> bool {
    let piles = session(h).game().piles();
    piles
        .iter()
        .find(|s| s.pile == board(h).cursor.pile)
        .is_some_and(|s| focusable(RELAXED, s))
}

#[test]
fn arrows_walk_a_row_of_the_pyramid_and_between_rows() {
    let mut h = start(RELAXED, PAIR_SEED);
    for index in 1..7 {
        h.press(KeyCode::Right);
        assert_eq!(cursor(&h).0, position(6, index));
    }
    h.press(KeyCode::Up);
    assert!(matches!(cursor(&h).0, PileRef::Pyramid { row: 5, .. }));
    h.press(KeyCode::Down);
    assert!(matches!(cursor(&h).0, PileRef::Pyramid { row: 6, .. }));
}

#[test]
fn a_fresh_deal_marks_only_the_covered_cards_as_blocked() {
    let h = start(RELAXED, PAIR_SEED);
    let blocked = board(&h).marks().blocked;
    assert_eq!(blocked.len(), 21);
    assert!((0..7).all(|index| !blocked.contains(&position(6, index))));
    assert!(
        blocked
            .iter()
            .all(|pile| matches!(pile, PileRef::Pyramid { row, .. } if *row < 6))
    );
}

fn board_at((width, height): (u16, u16), caps: TerminalCaps) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings::for_caps(&caps)),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, width, height);
    h.app.apply(Effect::Start {
        variant: RELAXED,
        seed: Some(KING_SEED),
        undo_allowed: true,
    });
    h.lines();
    h
}

/// The corner and the side under it of the card at `pile`: what the cards below never hide.
fn corner_and_side(h: &mut Harness, pile: PileRef) -> [String; 2] {
    h.lines();
    let slot = board(h)
        .placed()
        .and_then(|geometry| geometry.pile(pile))
        .expect("the pyramid is placed")
        .slot;
    let buf = h.terminal.backend().buffer();
    [slot.y, slot.y + 1].map(|y| buf[(slot.x, y)].symbol().to_owned())
}

#[test]
fn a_focused_card_under_one_or_two_others_still_looks_covered_without_color() {
    for size in [(100, 30), (130, 40)] {
        for (caps, open, covered) in [
            (TRUE_COLOR, ["╔", "║"], ["╔", "·"]),
            (PLAIN, ["@", "@"], ["@", ":"]),
        ] {
            let mut h = board_at(size, caps);
            let Some(king) = legal(&h).into_iter().find_map(|mv| match mv {
                Move::Remove {
                    first: PileRef::Pyramid { row: 6, index },
                    second: None,
                } => Some(index),
                _ => None,
            }) else {
                unreachable!("the seed deals a king to the bottom row")
            };
            let above = position(5, king.min(5));
            put_cursor(&mut h, position(6, king));
            assert_eq!(corner_and_side(&mut h, position(6, king)), open, "{size:?}");
            put_cursor(&mut h, above);
            assert_eq!(corner_and_side(&mut h, above), covered, "{size:?} by two");
            put_cursor(&mut h, position(6, king));
            h.press(KeyCode::Enter);
            assert_eq!(pile_len(&h, position(6, king)), 0);
            put_cursor(&mut h, above);
            assert_eq!(corner_and_side(&mut h, above), covered, "{size:?} by one");
        }
    }
}
