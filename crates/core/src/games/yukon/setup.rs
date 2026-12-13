//! Deal layouts of the Yukon family. Rule sets compose a [`Deal`] with a building rule in
//! `family.rs`.

use super::COLUMNS;

/// How the shuffled deck is dealt to the columns, column 1 first: `down[i]` face-down cards with
/// `up[i]` face-up cards on top; the `stock` cards that remain go to the stock pile (Australian
/// Patience). The deal must use the whole deck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Deal {
    pub(crate) down: [usize; COLUMNS],
    pub(crate) up: [usize; COLUMNS],
    pub(crate) stock: usize,
}

/// Classic Yukon: column *i* has *i* face-down cards; column 1 one face-up card, the others five.
pub(super) const CLASSIC_DEAL: Deal = Deal {
    down: [0, 1, 2, 3, 4, 5, 6],
    up: [1, 5, 5, 5, 5, 5, 5],
    stock: 0,
};

/// Australian Patience: four face-up cards in every column, the other 24 cards in the stock.
pub(super) const AUSTRALIAN_DEAL: Deal = Deal {
    down: [0; COLUMNS],
    up: [4; COLUMNS],
    stock: 24,
};
