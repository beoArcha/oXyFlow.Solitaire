//! Pile codes: the round trip over every game, their uniqueness, the descriptions and the errors
//! of wrong text.

use std::collections::HashSet;

use crate::game::{Variant, deal};
use crate::notation::{
    CardCode, NotationError, pile_code, pile_description, player_card_code, read_card, read_pile,
};
use crate::pile::{PileRef, PileSnapshot, TableCard};

use super::{MOVES_PER_GAME, SEEDS, freecell, klondike, mice, pyramid};

#[test]
fn every_pile_of_every_variant_reads_back_and_is_unique() {
    for variant in Variant::ALL {
        for seed in SEEDS {
            let mut game = deal(variant, seed);
            for _ in 0..MOVES_PER_GAME {
                check_piles(variant, seed, &game.piles());
                let Some(next) = game.legal_moves().first().copied() else {
                    break;
                };
                assert_eq!(game.apply(next), Ok(()), "{variant:?} seed {seed}");
            }
        }
    }
}

fn check_piles(variant: Variant, seed: u64, piles: &[PileSnapshot]) {
    let mut codes = HashSet::new();
    for pile in piles {
        let code = pile_code(variant, pile.pile);
        assert!(
            codes.insert(code.clone()),
            "{variant:?} seed {seed}: two piles share {code}"
        );
        assert_eq!(
            read_pile(variant, &code),
            Ok(pile.pile),
            "{variant:?} seed {seed}: {code}"
        );
        for &card in &pile.cards {
            let written = player_card_code(card);
            assert_eq!(
                read_card(&written),
                Ok(described(card)),
                "{variant:?} seed {seed}: {written}"
            );
        }
    }
}

fn described(card: TableCard) -> CardCode {
    if card.face_up {
        CardCode::FaceUp {
            suit: card.card.suit,
            rank: card.card.rank,
        }
    } else {
        CardCode::FaceDown
    }
}

#[test]
fn the_pile_codes_of_the_contract_examples() {
    assert_eq!(pile_code(klondike(), PileRef::Stock), "S");
    assert_eq!(pile_code(klondike(), PileRef::Waste), "W");
    assert_eq!(pile_code(klondike(), PileRef::Tableau(2)), "T3");
    assert_eq!(pile_code(klondike(), PileRef::Tableau(9)), "T10");
    assert_eq!(pile_code(klondike(), PileRef::Foundation(0)), "F1");
    assert_eq!(pile_code(freecell(), PileRef::Cell(0)), "C1");
    assert_eq!(pile_code(mice(), PileRef::Cell(1)), "R2");
    assert_eq!(
        pile_code(pyramid(), PileRef::Pyramid { row: 3, index: 1 }),
        "P4.2"
    );
}

#[test]
fn the_pile_descriptions_name_what_a_code_means() {
    assert_eq!(
        pile_description(klondike(), PileRef::Tableau(2)),
        "tableau 3"
    );
    assert_eq!(pile_description(klondike(), PileRef::Stock), "stock");
    assert_eq!(
        pile_description(freecell(), PileRef::Cell(1)),
        "free cell 2"
    );
    assert_eq!(pile_description(mice(), PileRef::Cell(1)), "reserve 2");
    assert_eq!(
        pile_description(pyramid(), PileRef::Pyramid { row: 3, index: 1 }),
        "pyramid position 4.2"
    );
    assert_eq!(
        pile_description(Variant::TriPeaks, PileRef::Pyramid { row: 3, index: 9 }),
        "peak position 4.10"
    );
}

#[test]
fn wrong_pile_text_is_an_error() {
    let cases = [
        (freecell(), "", NotationError::Empty),
        (freecell(), "T", wrong_pile("T", 1)),
        (freecell(), "T0", wrong_pile("T0", 1)),
        (freecell(), "T01", wrong_pile("T01", 1)),
        (freecell(), "T1x", wrong_pile("T1x", 2)),
        (freecell(), "T256", wrong_pile("T256", 3)),
        (freecell(), "T٣", wrong_pile("T٣", 1)),
        (freecell(), "T３", wrong_pile("T３", 1)),
        (freecell(), "S1", wrong_pile("S1", 1)),
        (freecell(), "W2", wrong_pile("W2", 1)),
        (freecell(), "Z1", wrong_pile("Z1", 0)),
        (freecell(), "R1", wrong_pile("R1", 0)),
        (mice(), "C1", wrong_pile("C1", 0)),
        (pyramid(), "P", wrong_pile("P", 1)),
        (pyramid(), "P.", wrong_pile("P.", 1)),
        (pyramid(), "P.1", wrong_pile("P.1", 1)),
        (pyramid(), "P4.", wrong_pile("P4.", 3)),
        (pyramid(), "P0.1", wrong_pile("P0.1", 1)),
        (pyramid(), "P4.0", wrong_pile("P4.0", 3)),
        (pyramid(), "P4.2.3", wrong_pile("P4.2.3", 4)),
        (pyramid(), "P256.1", wrong_pile("P256.1", 3)),
        (pyramid(), "P4.256", wrong_pile("P4.256", 5)),
    ];
    for (variant, text, expected) in cases {
        assert_eq!(
            read_pile(variant, text),
            Err(expected),
            "{variant:?} {text}"
        );
    }
    assert_eq!(read_pile(freecell(), "T10"), Ok(PileRef::Tableau(9)));
    assert_eq!(read_pile(freecell(), "C4"), Ok(PileRef::Cell(3)));
    assert_eq!(read_pile(mice(), "R2"), Ok(PileRef::Cell(1)));
    assert_eq!(
        read_pile(pyramid(), "P4.2"),
        Ok(PileRef::Pyramid { row: 3, index: 1 })
    );
    assert_eq!(read_pile(klondike(), "S"), Ok(PileRef::Stock));
    assert_eq!(read_pile(klondike(), "W"), Ok(PileRef::Waste));
}

#[test]
fn junk_text_is_an_error_for_cards_and_piles() {
    let texts = [
        " ", "zz", "-", "--", "Ä", "T1—W", "\u{0}", "T1-W-", "P4..1", "P4.2.",
    ];
    for variant in Variant::ALL {
        for text in texts {
            assert!(read_card(text).is_err(), "{text:?}");
            assert!(read_pile(variant, text).is_err(), "{variant:?} {text:?}");
        }
    }
}

fn wrong_pile(text: &str, offset: usize) -> NotationError {
    NotationError::Pile {
        offset,
        text: text.to_owned(),
    }
}
