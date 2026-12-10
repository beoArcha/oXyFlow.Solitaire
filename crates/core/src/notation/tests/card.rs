//! Card codes: the round trip, the descriptions and the errors of wrong text.

use crate::card::{Card, CardId, Rank, Suit};
use crate::notation::{CardCode, FACE_DOWN, NotationError, card_code, player_card_code, read_card};
use crate::pile::TableCard;

#[test]
fn every_card_reads_back_as_it_was_written() {
    for rank in Rank::ALL {
        for suit in Suit::ALL {
            let card = Card {
                id: CardId(0),
                suit,
                rank,
            };
            let face_up = TableCard {
                card,
                face_up: true,
            };
            let code = player_card_code(face_up);
            assert_eq!(code, card_code(card));
            assert_eq!(code.chars().count(), 2, "{code}");
            assert_eq!(read_card(&code), Ok(CardCode::FaceUp { suit, rank }));
            let face_down = TableCard {
                card,
                face_up: false,
            };
            assert_eq!(player_card_code(face_down), FACE_DOWN);
            assert_eq!(read_card(FACE_DOWN), Ok(CardCode::FaceDown));
        }
    }
}

#[test]
fn the_card_codes_of_the_contract() {
    let ace = Card {
        id: CardId(0),
        suit: Suit::Spades,
        rank: Rank::Ace,
    };
    let ten = Card {
        id: CardId(0),
        suit: Suit::Hearts,
        rank: Rank::Ten,
    };
    assert_eq!(card_code(ace), "AS");
    assert_eq!(card_code(ten), "TH");
    assert_eq!(
        player_card_code(TableCard {
            card: ten,
            face_up: false,
        }),
        "XX"
    );
}

#[test]
fn the_card_descriptions_name_what_a_code_means() {
    assert_eq!(
        CardCode::FaceUp {
            suit: Suit::Spades,
            rank: Rank::Ace,
        }
        .description(),
        "ace of spades"
    );
    assert_eq!(
        CardCode::FaceUp {
            suit: Suit::Hearts,
            rank: Rank::Ten,
        }
        .text(),
        "TH"
    );
    assert_eq!(CardCode::FaceDown.description(), "face-down card");
}

#[test]
fn wrong_card_text_is_an_error() {
    let cases = [
        ("", NotationError::Empty),
        ("A", wrong_card("A", 1)),
        ("1S", wrong_card("1S", 0)),
        ("AX", wrong_card("AX", 1)),
        ("ASX", wrong_card("ASX", 2)),
        ("10S", wrong_card("10S", 0)),
        ("as", wrong_card("as", 0)),
        ("ÄS", wrong_card("ÄS", 0)),
    ];
    for (text, expected) in cases {
        assert_eq!(read_card(text), Err(expected), "{text}");
    }
    assert_eq!(read_card("XX"), Ok(CardCode::FaceDown));
}

fn wrong_card(text: &str, offset: usize) -> NotationError {
    NotationError::Card {
        offset,
        text: text.to_owned(),
    }
}
