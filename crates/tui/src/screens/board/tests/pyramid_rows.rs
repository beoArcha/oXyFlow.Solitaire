//! Row-by-row `Up`/`Down` navigation with `RowWalk` and free-card focus after removals, undo
//! and redo in both Pyramid variants (Classic and Relaxed).

use std::collections::{HashSet, VecDeque};

use oxysol_core::{Move, PileRef, PyramidRules, Variant};
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::screens::board::cursor::{focusable, free_pyramid_target, needs_free_pyramid_focus};
use crate::screens::board::rows::in_next_row;

const PYRAMID_VARIANTS: [Variant; 2] = [
    Variant::Pyramid(PyramidRules::Classic),
    Variant::Pyramid(PyramidRules::Relaxed),
];

fn pos(row: u8, index: u8) -> PileRef {
    PileRef::Pyramid { row, index }
}

fn is_free_pyramid_card(h: &Harness, pile: PileRef) -> bool {
    let game = session(h).game();
    pile.is_pyramid() && pile_len(h, pile) > 0 && !game.is_covered(pile)
}

fn find_pair(variant: Variant) -> (Harness, PileRef, PileRef) {
    for seed in 0..200 {
        let h = start(variant, seed);
        if let Some((first, second)) = legal(&h).into_iter().find_map(|mv| match mv {
            Move::Remove {
                first: first @ PileRef::Pyramid { .. },
                second: Some(second @ PileRef::Pyramid { .. }),
            } => Some((first, second)),
            _ => None,
        }) {
            return (h, first, second);
        }
    }
    unreachable!("a Pyramid deal within seeds 0..200 has a pyramid pair")
}

fn find_waste_pair(variant: Variant) -> (Harness, PileRef) {
    for seed in 0..200 {
        let mut h = start(variant, seed);
        h.type_char('s');
        if let Some(partner) = legal(&h).into_iter().find_map(|mv| match mv {
            Move::Remove {
                first: PileRef::Waste,
                second: Some(p @ PileRef::Pyramid { .. }),
            }
            | Move::Remove {
                first: p @ PileRef::Pyramid { .. },
                second: Some(PileRef::Waste),
            } => Some(p),
            _ => None,
        }) {
            return (h, partner);
        }
    }
    unreachable!("a Pyramid deal within seeds 0..200 pairs the first waste card with the pyramid")
}

fn find_king(variant: Variant) -> (Harness, PileRef) {
    for seed in 0..200 {
        let h = start(variant, seed);
        if let Some(king) = legal(&h).into_iter().find_map(|mv| match mv {
            Move::Remove {
                first: king @ PileRef::Pyramid { .. },
                second: None,
            } => Some(king),
            _ => None,
        }) {
            return (h, king);
        }
    }
    unreachable!("a Pyramid deal within seeds 0..200 has a lone king")
}

#[test]
fn up_and_down_walk_all_seven_rows_one_by_one_and_return_to_the_start_card() {
    for variant in PYRAMID_VARIANTS {
        let mut h = start(variant, 13);
        let origin = pos(6, 3);
        put_cursor(&mut h, origin);

        for expected_row in (0..6u8).rev() {
            h.press(KeyCode::Up);
            assert_eq!(
                match cursor(&h).0 {
                    PileRef::Pyramid { row, .. } => Some(row),
                    _ => None,
                },
                Some(expected_row),
                "{variant:?}: Up should reach row {expected_row}"
            );
        }

        for expected_row in 1..7u8 {
            h.press(KeyCode::Down);
            assert_eq!(
                match cursor(&h).0 {
                    PileRef::Pyramid { row, .. } => Some(row),
                    _ => None,
                },
                Some(expected_row),
                "{variant:?}: Down should reach row {expected_row}"
            );
        }
        assert_eq!(
            cursor(&h).0,
            origin,
            "{variant:?}: RowWalk returns to origin"
        );

        h.press(KeyCode::Down);
        assert!(
            matches!(
                cursor(&h).0,
                PileRef::Stock | PileRef::Waste | PileRef::Foundation(0)
            ),
            "{variant:?}: Down from row 6 reaches the base row, got {:?}",
            cursor(&h).0
        );
    }
}

#[test]
fn up_and_down_pass_over_an_empty_row() {
    for variant in PYRAMID_VARIANTS {
        let h = start(variant, 13);
        let geometry = placed(&h);
        let mut piles = session(&h).game().piles();
        for snapshot in &mut piles {
            if matches!(snapshot.pile, PileRef::Pyramid { row: 4, .. }) {
                snapshot.cards.clear();
            }
        }
        let above = in_next_row(variant, &piles, &geometry, pos(5, 2), pos(5, 2), false);
        assert!(
            matches!(above, Some(PileRef::Pyramid { row: 3, .. })),
            "{variant:?}: expected row 3, got {above:?}"
        );
        let below = in_next_row(
            variant,
            &piles,
            &geometry,
            above.expect("row 3 exists"),
            pos(5, 2),
            true,
        );
        assert!(
            matches!(below, Some(PileRef::Pyramid { row: 5, .. })),
            "{variant:?}: expected row 5, got {below:?}"
        );
    }
}

#[test]
fn every_pile_is_reachable_by_arrow_keys_in_both_pyramid_variants() {
    for variant in PYRAMID_VARIANTS {
        let mut h = start(variant, 13);
        h.lines();
        let piles = session(&h).game().piles();
        let expected: HashSet<PileRef> = piles
            .iter()
            .filter(|snapshot| focusable(variant, snapshot))
            .map(|snapshot| snapshot.pile)
            .collect();
        let start_pile = cursor(&h).0;
        let mut seen = HashSet::from([start_pile]);
        let mut queue = VecDeque::from([start_pile]);
        while let Some(pile) = queue.pop_front() {
            for key in [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right] {
                h.app.board_mut().pointer = Default::default();
                put_cursor(&mut h, pile);
                h.press(key);
                let next = cursor(&h).0;
                if seen.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        assert_eq!(seen, expected, "{variant:?}");
    }
}

#[test]
fn focus_goes_to_a_free_card_after_pair_waste_pair_and_king_removals() {
    for variant in PYRAMID_VARIANTS {
        let (mut h, first, second) = find_pair(variant);
        drag(&mut h, first, second);
        let landed = cursor(&h).0;
        assert!(
            is_free_pyramid_card(&h, landed),
            "{variant:?}: pair left focus on {landed:?}"
        );

        let (mut h, partner) = find_waste_pair(variant);
        assert_eq!(pile_len(&h, PileRef::Waste), 1);
        drag(&mut h, partner, PileRef::Waste);
        let landed = cursor(&h).0;
        assert_eq!(pile_len(&h, PileRef::Waste), 0);
        assert!(
            is_free_pyramid_card(&h, landed),
            "{variant:?}: waste pair left focus on {landed:?}"
        );

        let (mut h, partner) = find_waste_pair(variant);
        drag(&mut h, PileRef::Waste, partner);
        let landed = cursor(&h).0;
        assert!(
            is_free_pyramid_card(&h, landed),
            "{variant:?}: pyramid-target waste pair left focus on {landed:?}"
        );

        let (mut h, king) = find_king(variant);
        put_cursor(&mut h, king);
        h.press(KeyCode::Enter);
        let landed = cursor(&h).0;
        assert!(
            is_free_pyramid_card(&h, landed),
            "{variant:?}: king left focus on {landed:?}"
        );
    }
}

#[test]
fn focus_moves_off_a_last_row_card_and_falls_back_to_waste_or_stock_when_pyramid_is_empty() {
    for variant in PYRAMID_VARIANTS {
        let h = start(variant, 13);
        let geometry = placed(&h);
        let mut piles = session(&h).game().piles();
        let sample_card = piles
            .iter()
            .find_map(|snapshot| snapshot.cards.first().copied())
            .expect("deal has a card");
        for snapshot in &mut piles {
            if matches!(snapshot.pile, PileRef::Pyramid { .. }) {
                snapshot.cards.clear();
            }
        }
        assert_eq!(
            free_pyramid_target(session(&h), &piles, &geometry, pos(0, 0)),
            Some(PileRef::Stock),
            "{variant:?}: empty pyramid with empty waste falls back to stock"
        );
        for snapshot in &mut piles {
            if snapshot.pile == PileRef::Waste {
                snapshot.cards.push(sample_card);
            }
        }
        assert_eq!(
            free_pyramid_target(session(&h), &piles, &geometry, pos(0, 0)),
            Some(PileRef::Waste),
            "{variant:?}: empty pyramid with waste card falls back to waste"
        );
        assert!(needs_free_pyramid_focus(session(&h), &piles, pos(0, 0)));
    }
}

#[test]
fn removing_the_last_card_of_a_row_moves_focus_to_a_free_card_in_another_row() {
    for variant in PYRAMID_VARIANTS {
        let Some((mut h, last)) = (0..120).find_map(|seed| {
            let moves = hint_moves(variant, seed);
            let mut sim = Session::new(variant, seed);
            for (step, &mv) in moves.iter().enumerate() {
                if sim.apply(mv).is_err() {
                    break;
                }
                let piles = sim.game().piles();
                let row6_left: Vec<PileRef> = piles
                    .iter()
                    .filter(|s| {
                        matches!(s.pile, PileRef::Pyramid { row: 6, .. }) && !s.cards.is_empty()
                    })
                    .map(|s| s.pile)
                    .collect();
                if row6_left.len() == 1 {
                    let last = row6_left[0];
                    if sim.legal_moves().iter().any(|next| {
                        matches!(
                            next,
                            Move::Remove { first, second }
                                if *first == last || *second == Some(last)
                        )
                    }) {
                        let h = resumed(variant, seed, &moves[..=step]);
                        if h.app.board().session().is_some() {
                            return Some((h, last));
                        }
                    }
                }
            }
            None
        }) else {
            unreachable!("{variant:?}: some deal within 0..120 clears row 6");
        };
        let mv = legal(&h)
            .into_iter()
            .find(|next| {
                matches!(
                    next,
                    Move::Remove { first, second } if *first == last || *second == Some(last)
                )
            })
            .expect("last card of row 6 is removable");
        match mv {
            Move::Remove {
                first,
                second: None,
            } => {
                put_cursor(&mut h, first);
                h.press(KeyCode::Enter);
            }
            Move::Remove {
                first,
                second: Some(second),
            } => {
                let (a, b) = if first == PileRef::Stock {
                    (second, first)
                } else if second == PileRef::Stock || second == last {
                    (first, second)
                } else {
                    (second, first)
                };
                drag(&mut h, a, b);
            }
            _ => unreachable!(),
        }
        assert_eq!(pile_len(&h, last), 0, "{variant:?}: {last:?} was removed");
        let landed = cursor(&h).0;
        let has_free_pyramid = session(&h).game().piles().iter().any(|s| {
            s.pile.is_pyramid() && !s.cards.is_empty() && !session(&h).game().is_covered(s.pile)
        });
        if has_free_pyramid {
            assert!(
                is_free_pyramid_card(&h, landed),
                "{variant:?}: removing last card of row 6 left focus on {landed:?}"
            );
            assert!(
                !matches!(landed, PileRef::Pyramid { row: 6, .. }),
                "{variant:?}: row 6 is empty, landed on {landed:?}"
            );
        } else {
            assert!(
                matches!(landed, PileRef::Waste | PileRef::Stock),
                "{variant:?}: empty pyramid should land on waste or stock, got {landed:?}"
            );
        }
    }
}

#[test]
fn tripeaks_up_and_down_walk_the_same_piles_as_before() {
    let mut h = start(Variant::TriPeaks, 5);
    let peak = |row, index| PileRef::Pyramid { row, index };
    let cases = [
        (peak(3, 1), KeyCode::Up, peak(1, 0)),
        (peak(3, 2), KeyCode::Up, peak(1, 1)),
        (peak(3, 4), KeyCode::Up, peak(1, 2)),
        (peak(2, 1), KeyCode::Up, peak(0, 0)),
        (peak(2, 4), KeyCode::Up, peak(0, 1)),
        (peak(1, 0), KeyCode::Down, peak(3, 1)),
        (peak(1, 2), KeyCode::Down, peak(3, 4)),
        (peak(0, 0), KeyCode::Down, peak(2, 1)),
        (peak(0, 1), KeyCode::Down, peak(2, 4)),
    ];
    for (from, key, expected) in cases {
        h.app.board_mut().pointer = Default::default();
        put_cursor(&mut h, from);
        h.press(key);
        assert_eq!(cursor(&h).0, expected, "{from:?} {key:?}");
    }
}

#[test]
fn undo_and_redo_keep_focus_on_a_free_card_in_both_pyramid_variants() {
    for variant in PYRAMID_VARIANTS {
        let (mut h, first, second) = find_pair(variant);
        let above = match first {
            PileRef::Pyramid { row, index } => pos(row - 1, index.min(row - 1)),
            other => other,
        };
        drag(&mut h, first, second);
        assert!(is_free_pyramid_card(&h, cursor(&h).0), "{variant:?}");

        h.app.board_mut().cursor.pile = above;
        h.type_char('u');
        let after_undo = cursor(&h).0;
        assert!(
            is_free_pyramid_card(&h, after_undo),
            "{variant:?}: undo left focus on {after_undo:?}"
        );

        put_cursor(&mut h, second);
        h.type_char('r');
        let after_redo = cursor(&h).0;
        assert!(
            is_free_pyramid_card(&h, after_redo),
            "{variant:?}: redo left focus on {after_redo:?}"
        );
    }
}
