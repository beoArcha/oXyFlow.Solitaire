//! Plain-text names of the things on the board, built from localized card and pile names: piles,
//! cards, what a position shows and how many targets a pick has. The `Now:` row of the controls
//! strip is made of them; no color and no symbols, so the text reads the same to a screen reader.

use oxysol_core::{Card, PileRef, Rank, StockKind, Suit, Variant};

use crate::i18n::{t, tf, tn};
use crate::layout::grid::GRID_COLS;

/// What the focused position shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Empty,
    FaceDown,
    Up(Card),
}

const PYRAMID_NAME_KEY: &str = "board.name.pyramid";

/// The localized name of a pile of `variant`, numbered from one: `Tableau 3`, `Foundation 1`.
pub fn pile_name(variant: Variant, pile: PileRef) -> String {
    match pile {
        PileRef::Stock => t("board.name.stock").into_owned(),
        PileRef::Waste => t("board.name.waste").into_owned(),
        PileRef::Foundation(index) => tf("board.name.foundation", &[("number", &ordinal(index))]),
        PileRef::Tableau(index) if variant.spec().stock == StockKind::RefillGrid => {
            let cols = u8::try_from(GRID_COLS).unwrap_or(5);
            tf(
                PYRAMID_NAME_KEY,
                &[
                    ("row", &ordinal(index / cols)),
                    ("position", &ordinal(index % cols)),
                ],
            )
        }
        PileRef::Tableau(index) => tf("board.name.tableau", &[("number", &ordinal(index))]),
        PileRef::Cell(index) if variant.has_reserve() => {
            tf("board.name.reserve", &[("number", &ordinal(index))])
        }
        PileRef::Cell(index) => tf("board.name.free_cell", &[("number", &ordinal(index))]),
        PileRef::Pyramid { row, index } => tf(
            PYRAMID_NAME_KEY,
            &[("row", &ordinal(row)), ("position", &ordinal(index))],
        ),
    }
}

fn ordinal(index: u8) -> String {
    (u16::from(index) + 1).to_string()
}

/// The localized name of a card in words, for example `seven of hearts`.
pub fn card_name(card: Card) -> String {
    tf(
        "board.name.card",
        &[
            ("rank", &t(rank_key(card.rank))),
            ("suit", &t(suit_key(card.suit))),
        ],
    )
}

const fn rank_key(rank: Rank) -> &'static str {
    match rank {
        Rank::Ace => "board.word.ace",
        Rank::Two => "board.word.two",
        Rank::Three => "board.word.three",
        Rank::Four => "board.word.four",
        Rank::Five => "board.word.five",
        Rank::Six => "board.word.six",
        Rank::Seven => "board.word.seven",
        Rank::Eight => "board.word.eight",
        Rank::Nine => "board.word.nine",
        Rank::Ten => "board.word.ten",
        Rank::Jack => "board.word.jack",
        Rank::Queen => "board.word.queen",
        Rank::King => "board.word.king",
    }
}

const fn suit_key(suit: Suit) -> &'static str {
    match suit {
        Suit::Clubs => "board.word.clubs",
        Suit::Diamonds => "board.word.diamonds",
        Suit::Hearts => "board.word.hearts",
        Suit::Spades => "board.word.spades",
    }
}

/// The localized words for what a position shows: `empty`, `face-down card`, or the card.
pub fn look_text(look: Look) -> String {
    match look {
        Look::Empty => t("board.name.empty").into_owned(),
        Look::FaceDown => t("board.name.face_down").into_owned(),
        Look::Up(card) => card_name(card),
    }
}

/// The localized count of targets: `1 target`, `3 targets`.
pub fn targets_text(targets: usize) -> String {
    tn("board.announce.targets", targets, &[])
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxysol_core::{PyramidRules, ScorpionRules};

    #[test]
    fn piles_are_numbered_from_one() {
        let free_cell =
            |pile| pile_name(Variant::FreeCell(oxysol_core::FreeCellRules::Classic), pile);
        assert_eq!(free_cell(PileRef::Tableau(2)), "Tableau 3");
        assert_eq!(free_cell(PileRef::Foundation(0)), "Foundation 1");
        assert_eq!(free_cell(PileRef::Cell(3)), "Free cell 4");
        let mice = Variant::Scorpion(ScorpionRules::ThreeBlindMice);
        assert_eq!(pile_name(mice, PileRef::Cell(1)), "Reserve 2");
        let pyramid = Variant::Pyramid(PyramidRules::Relaxed);
        assert_eq!(pile_name(pyramid, PileRef::Stock), "Stock");
        assert_eq!(
            pile_name(pyramid, PileRef::Pyramid { row: 6, index: 0 }),
            "Row 7, card 1"
        );
    }
}
