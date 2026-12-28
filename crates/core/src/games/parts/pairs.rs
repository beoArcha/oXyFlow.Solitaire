//! Pair-removal rules shared by matching games: pairs of equal rank (Monte Carlo, Nestor) or
//! pairs whose rank values add up to a target sum (Monte Carlo Thirteens).

use crate::card::{Card, Rank};

/// Rule deciding whether two cards form a removable pair, or whether a single card leaves alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PairRule {
    /// Two cards of the same rank form a pair; no card leaves alone.
    SameRank,
    /// Two cards whose rank values (Ace = 1 through King = 13) add up to `target` form a pair; a
    /// card whose own value equals `target` leaves alone.
    #[allow(
        dead_code,
        reason = "shared pair rule prepared for Monte Carlo Thirteens"
    )]
    SumTo(u8),
}

impl PairRule {
    /// Pairing value of `rank`: Ace = 1, Two = 2, ..., King = 13.
    pub(crate) fn card_value(rank: Rank) -> u8 {
        rank.index() + 1
    }

    /// Whether `first` and `second` form a removable pair under this rule.
    pub(crate) fn matches(self, first: Card, second: Card) -> bool {
        match self {
            Self::SameRank => first.rank == second.rank,
            Self::SumTo(target) => {
                Self::card_value(first.rank) + Self::card_value(second.rank) == target
            }
        }
    }

    /// Whether `card` may be removed by itself without a partner under this rule.
    pub(crate) fn removes_alone(self, card: Card) -> bool {
        match self {
            Self::SameRank => false,
            Self::SumTo(target) => Self::card_value(card.rank) == target,
        }
    }
}
