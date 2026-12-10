//! Card codes: a rank then a suit (`AS`, `TH`), and `XX` for a card the player view hides.

use crate::card::{Card, Rank, Suit};
use crate::pile::TableCard;

use super::error::NotationError;

/// The code of a face-down card in the player view.
pub const FACE_DOWN: &str = "XX";

/// The two characters of a card's face, whatever its orientation: rank then suit.
pub fn card_code(card: Card) -> String {
    CardCode::FaceUp {
        suit: card.suit,
        rank: card.rank,
    }
    .text()
}

/// The code of a card in the player view: [`FACE_DOWN`] when it lies face down.
pub fn player_card_code(card: TableCard) -> String {
    if card.face_up {
        card_code(card.card)
    } else {
        FACE_DOWN.to_owned()
    }
}

/// Reads a two-character card code, [`FACE_DOWN`] included.
pub fn read_card(text: &str) -> Result<CardCode, NotationError> {
    if text.is_empty() {
        return Err(NotationError::Empty);
    }
    if text == FACE_DOWN {
        return Ok(CardCode::FaceDown);
    }
    let mut characters = text.char_indices();
    let Some((rank_at, rank_character)) = characters.next() else {
        return Err(NotationError::Empty);
    };
    let Some(rank) = rank_from(rank_character) else {
        return Err(wrong_card(text, rank_at));
    };
    let Some((suit_at, suit_character)) = characters.next() else {
        return Err(wrong_card(text, text.len()));
    };
    let Some(suit) = suit_from(suit_character) else {
        return Err(wrong_card(text, suit_at));
    };
    if let Some((extra_at, _)) = characters.next() {
        return Err(wrong_card(text, extra_at));
    }
    Ok(CardCode::FaceUp { suit, rank })
}

/// A card as a code names it: a suit and a rank, or the face-down placeholder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardCode {
    /// The suit and rank of a card's code; the identity a deal gives it is not part of a code.
    FaceUp { suit: Suit, rank: Rank },
    /// The [`FACE_DOWN`] placeholder.
    FaceDown,
}

impl CardCode {
    /// The two characters: `AS`, `TH` or `XX`.
    pub fn text(self) -> String {
        match self {
            CardCode::FaceUp { suit, rank } => {
                format!("{}{}", rank_code(rank), suit_code(suit))
            }
            CardCode::FaceDown => FACE_DOWN.to_owned(),
        }
    }

    /// The English name for the export's guide: `ace of spades` or `face-down card`.
    pub fn description(self) -> String {
        match self {
            CardCode::FaceUp { suit, rank } => {
                format!("{} of {}", rank_name(rank), suit_name(suit))
            }
            CardCode::FaceDown => "face-down card".to_owned(),
        }
    }
}

fn wrong_card(text: &str, offset: usize) -> NotationError {
    NotationError::Card {
        offset,
        text: text.to_owned(),
    }
}

fn rank_code(rank: Rank) -> char {
    match rank {
        Rank::Ace => 'A',
        Rank::Two => '2',
        Rank::Three => '3',
        Rank::Four => '4',
        Rank::Five => '5',
        Rank::Six => '6',
        Rank::Seven => '7',
        Rank::Eight => '8',
        Rank::Nine => '9',
        Rank::Ten => 'T',
        Rank::Jack => 'J',
        Rank::Queen => 'Q',
        Rank::King => 'K',
    }
}

fn rank_from(character: char) -> Option<Rank> {
    match character {
        'A' => Some(Rank::Ace),
        '2' => Some(Rank::Two),
        '3' => Some(Rank::Three),
        '4' => Some(Rank::Four),
        '5' => Some(Rank::Five),
        '6' => Some(Rank::Six),
        '7' => Some(Rank::Seven),
        '8' => Some(Rank::Eight),
        '9' => Some(Rank::Nine),
        'T' => Some(Rank::Ten),
        'J' => Some(Rank::Jack),
        'Q' => Some(Rank::Queen),
        'K' => Some(Rank::King),
        _ => None,
    }
}

fn suit_code(suit: Suit) -> char {
    match suit {
        Suit::Spades => 'S',
        Suit::Hearts => 'H',
        Suit::Diamonds => 'D',
        Suit::Clubs => 'C',
    }
}

fn suit_from(character: char) -> Option<Suit> {
    match character {
        'S' => Some(Suit::Spades),
        'H' => Some(Suit::Hearts),
        'D' => Some(Suit::Diamonds),
        'C' => Some(Suit::Clubs),
        _ => None,
    }
}

fn rank_name(rank: Rank) -> &'static str {
    match rank {
        Rank::Ace => "ace",
        Rank::Two => "two",
        Rank::Three => "three",
        Rank::Four => "four",
        Rank::Five => "five",
        Rank::Six => "six",
        Rank::Seven => "seven",
        Rank::Eight => "eight",
        Rank::Nine => "nine",
        Rank::Ten => "ten",
        Rank::Jack => "jack",
        Rank::Queen => "queen",
        Rank::King => "king",
    }
}

fn suit_name(suit: Suit) -> &'static str {
    match suit {
        Suit::Spades => "spades",
        Suit::Hearts => "hearts",
        Suit::Diamonds => "diamonds",
        Suit::Clubs => "clubs",
    }
}
