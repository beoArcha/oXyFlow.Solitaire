//! The deal layouts of the Scorpion family ([`Deal`]). Each rule set picks one in
//! `family.rs`, which also says what may go onto an empty column.

/// How the shuffled deck is dealt to the columns, column 1 first: `down[i]` face-down cards with
/// `up[i]` face-up cards on top; the `stock` cards that remain stay in the stock pile, and
/// `reserves` cards go face up into reserve cells. The deal must use the whole deck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Deal {
    pub(crate) down: &'static [usize],
    pub(crate) up: &'static [usize],
    pub(crate) stock: usize,
    pub(crate) reserves: usize,
}

/// Scorpion and Wasp: seven columns of seven cards (the first four hold three face-down cards
/// under four face-up ones; the other three are all face up), and three cards in the stock.
pub(super) const CLASSIC_DEAL: Deal = Deal {
    down: &[3, 3, 3, 3, 0, 0, 0],
    up: &[4, 4, 4, 4, 7, 7, 7],
    stock: 3,
    reserves: 0,
};

/// Three Blind Mice: ten columns of five cards (the last three hold three face-down cards under two
/// face-up ones; the other seven are all face up), and two cards in the reserve.
pub(super) const THREE_BLIND_MICE_DEAL: Deal = Deal {
    down: &[0, 0, 0, 0, 0, 0, 0, 3, 3, 3],
    up: &[5, 5, 5, 5, 5, 5, 5, 2, 2, 2],
    stock: 0,
    reserves: 2,
};
