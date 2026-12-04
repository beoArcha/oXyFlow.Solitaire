//! The parameters of a Scorpion rule set: what goes onto an empty column ([`EmptyColumn`]) and
//! how the deck is dealt ([`Deal`]). A new member of the family is one [`ScorpionRules`] value
//! mapped here.

use crate::game::ScorpionRules;

/// Which card may start an empty column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EmptyColumn {
    /// Only a king, or a group with a king at the bottom (Scorpion, Three Blind Mice).
    KingOnly,
    /// Any face-up card or group (Wasp).
    Any,
}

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
const CLASSIC_DEAL: Deal = Deal {
    down: &[3, 3, 3, 3, 0, 0, 0],
    up: &[4, 4, 4, 4, 7, 7, 7],
    stock: 3,
    reserves: 0,
};

/// Three Blind Mice: ten columns of five cards (the last three hold three face-down cards under two
/// face-up ones; the other seven are all face up), and two cards in the reserve.
const THREE_BLIND_MICE_DEAL: Deal = Deal {
    down: &[0, 0, 0, 0, 0, 0, 0, 3, 3, 3],
    up: &[5, 5, 5, 5, 5, 5, 5, 2, 2, 2],
    stock: 0,
    reserves: 2,
};

impl ScorpionRules {
    /// What may be moved onto an empty column.
    pub(crate) const fn empty_column(self) -> EmptyColumn {
        match self {
            ScorpionRules::Classic | ScorpionRules::ThreeBlindMice => EmptyColumn::KingOnly,
            ScorpionRules::Wasp => EmptyColumn::Any,
        }
    }

    /// The deal of this rule set.
    pub(crate) const fn deal_plan(self) -> Deal {
        match self {
            ScorpionRules::Classic | ScorpionRules::Wasp => CLASSIC_DEAL,
            ScorpionRules::ThreeBlindMice => THREE_BLIND_MICE_DEAL,
        }
    }

    /// Whether the deal leaves cards in a stock.
    pub(crate) const fn has_stock(self) -> bool {
        self.deal_plan().stock > 0
    }

    /// Whether the deal puts cards into reserve cells.
    pub(crate) const fn has_reserve(self) -> bool {
        self.deal_plan().reserves > 0
    }
}
