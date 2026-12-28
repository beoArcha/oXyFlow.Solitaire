//! Move codes: the round trip over every legal move, the shaped moves of a deal, the descriptions
//! and the errors of wrong text.

use std::collections::HashSet;

use crate::game::{Variant, deal};
use crate::moves::Move;
use crate::notation::{NotationError, move_code, move_description, read_move};
use crate::pile::{PileRef, PileSnapshot};

use super::{MOVES_PER_GAME, SEEDS, klondike, mice, pyramid};

#[test]
fn every_legal_move_of_every_variant_reads_back_and_is_unique() {
    for variant in Variant::DEFINED {
        for seed in SEEDS {
            let mut game = deal(variant, seed);
            for _ in 0..MOVES_PER_GAME {
                let moves = game.legal_moves();
                check_moves(variant, seed, &moves);
                let Some(next) = moves.first().copied() else {
                    break;
                };
                assert_eq!(game.apply(next), Ok(()), "{variant:?} seed {seed}");
            }
        }
    }
}

fn check_moves(variant: Variant, seed: u64, moves: &[Move]) {
    let mut codes = HashSet::new();
    for &mv in moves {
        let code = move_code(variant, mv);
        assert!(
            codes.insert(code.clone()),
            "{variant:?} seed {seed}: two moves share {code}"
        );
        assert_eq!(
            read_move(variant, &code),
            Ok(mv),
            "{variant:?} seed {seed}: {code}"
        );
        assert!(
            !move_description(variant, mv).is_empty(),
            "{variant:?} seed {seed}: {code}"
        );
    }
}

#[test]
fn every_pile_of_a_deal_reads_back_inside_a_move() {
    for variant in Variant::DEFINED {
        for seed in SEEDS {
            check_deal_moves(variant, &deal(variant, seed).piles());
        }
    }
}

fn check_deal_moves(variant: Variant, piles: &[PileSnapshot]) {
    for from in piles {
        for to in piles {
            if variant.spec().pair_removal {
                check_removals(variant, from.pile, to.pile);
            } else {
                check_transfers(variant, from.pile, to.pile);
            }
        }
    }
}

fn check_transfers(variant: Variant, from: PileRef, to: PileRef) {
    for count in [1, 3, 12] {
        let mv = Move::Transfer { from, to, count };
        let code = move_code(variant, mv);
        assert_eq!(read_move(variant, &code), Ok(mv), "{variant:?}: {code}");
    }
}

fn check_removals(variant: Variant, first: PileRef, second: PileRef) {
    for mv in [
        Move::Remove {
            first,
            second: Some(second),
        },
        Move::Remove {
            first,
            second: None,
        },
    ] {
        let code = move_code(variant, mv);
        assert_eq!(read_move(variant, &code), Ok(mv), "{variant:?}: {code}");
    }
}

#[test]
fn the_move_codes_of_the_contract_examples() {
    assert_eq!(
        move_code(
            klondike(),
            Move::Transfer {
                from: PileRef::Tableau(2),
                to: PileRef::Foundation(0),
                count: 1,
            }
        ),
        "T3-F1"
    );
    assert_eq!(
        move_code(
            klondike(),
            Move::Transfer {
                from: PileRef::Tableau(1),
                to: PileRef::Tableau(4),
                count: 3,
            }
        ),
        "T2-T5x3"
    );
    assert_eq!(move_code(klondike(), Move::Stock), "S");
    assert_eq!(
        move_code(
            pyramid(),
            Move::Remove {
                first: PileRef::Waste,
                second: Some(PileRef::Pyramid { row: 6, index: 0 }),
            }
        ),
        "W-P7.1"
    );
    assert_eq!(
        move_code(
            pyramid(),
            Move::Remove {
                first: PileRef::Waste,
                second: None,
            }
        ),
        "W-"
    );
    assert_eq!(
        move_code(
            mice(),
            Move::Transfer {
                from: PileRef::Cell(1),
                to: PileRef::Tableau(0),
                count: 1,
            }
        ),
        "R2-T1"
    );
}

#[test]
fn the_move_descriptions_name_what_a_code_means() {
    assert_eq!(move_description(klondike(), Move::Stock), "turn the stock");
    assert_eq!(
        move_description(
            klondike(),
            Move::Transfer {
                from: PileRef::Tableau(2),
                to: PileRef::Foundation(0),
                count: 1,
            }
        ),
        "move 1 card from tableau 3 to foundation 1"
    );
    assert_eq!(
        move_description(
            klondike(),
            Move::Transfer {
                from: PileRef::Tableau(1),
                to: PileRef::Tableau(4),
                count: 3,
            }
        ),
        "move 3 cards from tableau 2 to tableau 5"
    );
    assert_eq!(
        move_description(
            pyramid(),
            Move::Remove {
                first: PileRef::Waste,
                second: Some(PileRef::Pyramid { row: 6, index: 0 }),
            }
        ),
        "remove the pair at waste and pyramid position 7.1"
    );
    assert_eq!(
        move_description(
            pyramid(),
            Move::Remove {
                first: PileRef::Waste,
                second: None,
            }
        ),
        "remove the king at waste"
    );
}

#[test]
fn wrong_move_text_is_an_error() {
    let cases = [
        (klondike(), "", NotationError::Empty),
        (klondike(), "T1", wrong_move("T1", 0)),
        (klondike(), "T1-", wrong_move("T1-", 3)),
        (klondike(), "-W", wrong_pile("-W", 0)),
        (klondike(), "T1-Wx0", wrong_count("T1-Wx0", 5)),
        (klondike(), "T1-Wx1", wrong_count("T1-Wx1", 5)),
        (klondike(), "T1-Wx", wrong_count("T1-Wx", 5)),
        (klondike(), "T1-Wx2x3", wrong_count("T1-Wx2x3", 6)),
        (klondike(), "Z1-W", wrong_pile("Z1-W", 0)),
        (pyramid(), "W", wrong_move("W", 0)),
        (pyramid(), "P4.2-P5.1x2", wrong_move("P4.2-P5.1x2", 10)),
        (pyramid(), "P4.2-P5.1x", wrong_count("P4.2-P5.1x", 10)),
    ];
    for (variant, text, expected) in cases {
        assert_eq!(
            read_move(variant, text),
            Err(expected),
            "{variant:?} {text}"
        );
    }
    assert_eq!(read_move(klondike(), "S"), Ok(Move::Stock));
    assert_eq!(
        read_move(pyramid(), "P4.2-P5.1"),
        Ok(Move::Remove {
            first: PileRef::Pyramid { row: 3, index: 1 },
            second: Some(PileRef::Pyramid { row: 4, index: 0 }),
        })
    );
    assert_eq!(
        read_move(pyramid(), "W-"),
        Ok(Move::Remove {
            first: PileRef::Waste,
            second: None,
        })
    );
    assert_eq!(read_move(Variant::BelleLucie, "D"), Ok(Move::Redeal));
    assert_eq!(move_code(Variant::BelleLucie, Move::Redeal), "D");
    assert_eq!(
        read_move(Variant::BelleLucie, "T3.1-F1"),
        Ok(Move::Extract {
            from: PileRef::Tableau(2),
            index: 0,
            to: PileRef::Foundation(0),
        })
    );
    assert_eq!(
        move_code(
            Variant::BelleLucie,
            Move::Extract {
                from: PileRef::Tableau(2),
                index: 0,
                to: PileRef::Foundation(0),
            }
        ),
        "T3.1-F1"
    );
    assert!(read_move(Variant::BelleLucie, "T3.0-F1").is_err());
    assert!(read_move(Variant::BelleLucie, "T3.1-F1x2").is_err());
    assert!(read_move(Variant::BelleLucie, "F1.1-T2").is_err());
}

#[test]
fn junk_text_is_an_error_for_moves() {
    let texts = [
        " ", "zz", "-", "--", "Ä", "T1—W", "\u{0}", "T1-W-", "P4..1", "P4.2.",
    ];
    for variant in Variant::ALL {
        for text in texts {
            assert!(read_move(variant, text).is_err(), "{variant:?} {text:?}");
        }
    }
}

fn wrong_pile(text: &str, offset: usize) -> NotationError {
    NotationError::Pile {
        offset,
        text: text.to_owned(),
    }
}

fn wrong_move(text: &str, offset: usize) -> NotationError {
    NotationError::Move {
        offset,
        text: text.to_owned(),
    }
}

fn wrong_count(text: &str, offset: usize) -> NotationError {
    NotationError::Count {
        offset,
        text: text.to_owned(),
    }
}
