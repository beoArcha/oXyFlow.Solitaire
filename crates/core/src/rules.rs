//! Shared pure predicates over cards. Games compose them; none holds state.

use crate::card::{Card, Rank, Suit};

pub(crate) use crate::card::RANKS;

/// How a card may be built onto the top card of a non-empty tableau column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BuildRule {
    /// One rank lower and of the opposite colour (Klondike, FreeCell Classic, Yukon Classic).
    DownAlternating,
    /// One rank lower and of the same suit (Baker's Game, Eight Off, Seahaven, Spider, Russian,
    /// Australian).
    DownSameSuit,
    /// One rank lower or higher and of the same suit (Alaska).
    UpOrDownSameSuit,
    /// One rank lower and of any suit except the top card's own (Moosehide).
    DownOtherSuit,
}

/// The place of `suit` in [`Suit::ALL`].
#[inline]
pub(crate) const fn suit_index(suit: Suit) -> u8 {
    match suit {
        Suit::Clubs => 0,
        Suit::Diamonds => 1,
        Suit::Hearts => 2,
        Suit::Spades => 3,
    }
}

/// Whether the suit at this place of [`Suit::ALL`] is red.
#[inline]
pub(crate) const fn is_red_suit(suit: u8) -> bool {
    matches!(suit, 1 | 2)
}

/// Whether a card of `(lower_suit, lower_rank)` may be built onto `(upper_suit, upper_rank)` under
/// `rule`. Ranks are `0..13` (Ace = 0, King = 12) and suits follow [`Suit::ALL`].
#[inline]
pub(crate) fn fits_by_rule(
    rule: BuildRule,
    upper_suit: u8,
    upper_rank: u8,
    lower_suit: u8,
    lower_rank: u8,
) -> bool {
    match rule {
        BuildRule::DownAlternating => {
            upper_rank > 0
                && upper_rank - 1 == lower_rank
                && is_red_suit(upper_suit) != is_red_suit(lower_suit)
        }
        BuildRule::DownSameSuit => {
            upper_rank > 0 && upper_rank - 1 == lower_rank && upper_suit == lower_suit
        }
        BuildRule::UpOrDownSameSuit => {
            upper_suit == lower_suit && upper_rank.abs_diff(lower_rank) == 1
        }
        BuildRule::DownOtherSuit => {
            upper_rank > 0 && upper_rank - 1 == lower_rank && upper_suit != lower_suit
        }
    }
}

impl BuildRule {
    /// Whether `lower` may be built onto `upper` under this rule.
    #[inline]
    pub(crate) fn fits(self, upper: Card, lower: Card) -> bool {
        fits_by_rule(
            self,
            suit_index(upper.suit),
            upper.rank.index(),
            suit_index(lower.suit),
            lower.rank.index(),
        )
    }
}

/// Which card may start an empty tableau column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EmptyColumn {
    Any,
    KingOnly,
}

/// Whether the destination column of a FreeCell-family supermove is occupied or empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RunTarget {
    Occupied,
    Empty,
}

/// Largest run that can move at once in a FreeCell-family game:
/// `(free_cells + 1) × 2^(empty_columns)` (excluding an empty target column) when empty columns
/// take any card, or `free_cells + 1` when empty columns take kings only.
pub(crate) fn freecell_run_capacity(
    empty_column: EmptyColumn,
    free_cells: usize,
    empty_columns: usize,
    target: RunTarget,
) -> usize {
    match empty_column {
        EmptyColumn::Any => {
            let reserve_target = match target {
                RunTarget::Occupied => 0,
                RunTarget::Empty => 1,
            };
            let usable_empties = empty_columns.saturating_sub(reserve_target);
            let doubling = u32::try_from(usable_empties)
                .ok()
                .and_then(|shift| 1usize.checked_shl(shift))
                .unwrap_or(usize::MAX);
            (free_cells + 1).saturating_mul(doubling)
        }
        EmptyColumn::KingOnly => free_cells + 1,
    }
}

/// Whether king and ace count as adjacent ranks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RankWrap {
    NoWrap,
    Wrap,
}

impl RankWrap {
    #[inline]
    pub(crate) const fn from_bool(wrap: bool) -> Self {
        if wrap { Self::Wrap } else { Self::NoWrap }
    }
}

/// Rank index of a king in the `0..13` rank space.
const KING_RANK: u8 = RANKS - 1;

/// Next rank upward in `0..13`, wrapping from king back to ace.
#[inline]
pub(crate) const fn next_rank_up_wrap(rank: u8) -> u8 {
    if rank >= KING_RANK { 0 } else { rank + 1 }
}

/// Next rank downward in `0..13`, wrapping from ace down to king.
#[inline]
pub(crate) const fn next_rank_down_wrap(rank: u8) -> u8 {
    if rank == 0 { KING_RANK } else { rank - 1 }
}

/// Whether `played` (rank index `0..13`) may be played onto `onto` under `wrap`.
#[inline]
pub(crate) fn rank_plays_onto(played: u8, onto: u8, wrap: RankWrap) -> bool {
    let apart = played.abs_diff(onto);
    apart == 1 || (matches!(wrap, RankWrap::Wrap) && apart == RANKS - 1)
}

/// Whether `played` may be played onto `onto` under `wrap`, with a king on the waste ending the
/// chain when `king_stops` is set.
#[inline]
pub(crate) fn rank_plays_onto_with_king_stops(
    played: u8,
    onto: u8,
    wrap: RankWrap,
    king_stops: bool,
) -> bool {
    !(king_stops && onto == KING_RANK) && rank_plays_onto(played, onto, wrap)
}

fn every_pair(cards: &[Card], fits: fn(Card, Card) -> bool) -> bool {
    cards.windows(2).all(|pair| fits(pair[0], pair[1]))
}

/// `lower` is one rank below `upper` and of the opposite color.
pub fn fits_alternating(upper: Card, lower: Card) -> bool {
    BuildRule::DownAlternating.fits(upper, lower)
}

/// `lower` is one rank below `upper` (wrapping king below ace) and of the opposite color.
pub fn fits_alternating_wrap(upper: Card, lower: Card) -> bool {
    next_rank_down_wrap(upper.rank.index()) == lower.rank.index()
        && upper.suit.color() != lower.suit.color()
}

/// `lower` is one rank below `upper` and of the same suit.
pub fn fits_same_suit(upper: Card, lower: Card) -> bool {
    BuildRule::DownSameSuit.fits(upper, lower)
}

/// `lower` is one rank below `upper`, any suit.
pub fn fits_any_suit(upper: Card, lower: Card) -> bool {
    upper.rank.lower() == Some(lower.rank)
}

/// Every neighbouring pair descends by one rank and alternates color. Empty and single runs pass.
pub fn descending_alternating(cards: &[Card]) -> bool {
    every_pair(cards, fits_alternating)
}

/// Every neighbouring pair descends by one rank (wrapping king below ace) and alternates color.
/// Empty and single runs pass.
pub fn descending_alternating_wrap(cards: &[Card]) -> bool {
    every_pair(cards, fits_alternating_wrap)
}

/// Every neighbouring pair descends by one rank within one suit. Empty and single runs pass.
pub fn descending_same_suit(cards: &[Card]) -> bool {
    every_pair(cards, fits_same_suit)
}

/// Every neighbouring pair descends by one rank, any suit. Empty and single runs pass.
pub fn descending_any_suit(cards: &[Card]) -> bool {
    every_pair(cards, fits_any_suit)
}

/// `card` may go on a foundation whose cards (bottom to top) are `pile`: an ace on an empty
/// foundation, otherwise the next rank up in the suit of the top card.
pub fn builds_foundation_up(pile: &[Card], card: Card) -> bool {
    match pile.last() {
        None => card.rank.index() == 0,
        Some(top) => top.suit == card.suit && top.rank.higher() == Some(card.rank),
    }
}

/// `card` may go on a foundation whose cards (bottom to top) are `pile` and whose starting rank
/// is `base`: `base` on an empty foundation, otherwise the next rank up in the same suit
/// (wrapping from king to ace) until the foundation holds all thirteen ranks.
pub fn builds_foundation_up_from(pile: &[Card], base: Rank, card: Card) -> bool {
    match pile.last() {
        None => card.rank == base,
        Some(top) => {
            pile.len() < usize::from(RANKS)
                && card.rank != base
                && top.suit == card.suit
                && next_rank_up_wrap(top.rank.index()) == card.rank.index()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::{CardId, Rank, Suit};

    fn c(suit: Suit, rank: Rank) -> Card {
        Card {
            id: CardId(0),
            suit,
            rank,
        }
    }

    fn every_card() -> impl Iterator<Item = Card> {
        Suit::ALL
            .into_iter()
            .flat_map(|suit| Rank::ALL.into_iter().map(move |rank| c(suit, rank)))
    }

    #[test]
    fn alternating() {
        let run = [
            c(Suit::Spades, Rank::King),
            c(Suit::Hearts, Rank::Queen),
            c(Suit::Clubs, Rank::Jack),
        ];
        assert!(descending_alternating(&run));
        assert!(!descending_alternating(&[
            c(Suit::Spades, Rank::King),
            c(Suit::Clubs, Rank::Queen)
        ]));
        assert!(!descending_alternating(&[
            c(Suit::Spades, Rank::King),
            c(Suit::Hearts, Rank::Jack)
        ]));
        assert!(!descending_alternating(&[
            c(Suit::Hearts, Rank::Two),
            c(Suit::Spades, Rank::Three)
        ]));
        assert!(descending_alternating(&[]));
        assert!(descending_alternating(&[c(Suit::Hearts, Rank::Ace)]));
        assert!(descending_alternating(&[
            c(Suit::Hearts, Rank::Two),
            c(Suit::Clubs, Rank::Ace)
        ]));
    }

    #[test]
    fn same_suit() {
        let run = [
            c(Suit::Hearts, Rank::Three),
            c(Suit::Hearts, Rank::Two),
            c(Suit::Hearts, Rank::Ace),
        ];
        assert!(descending_same_suit(&run));
        assert!(!descending_same_suit(&[
            c(Suit::Hearts, Rank::Three),
            c(Suit::Spades, Rank::Two)
        ]));
        assert!(!descending_same_suit(&[
            c(Suit::Hearts, Rank::Three),
            c(Suit::Hearts, Rank::Five)
        ]));
        assert!(descending_same_suit(&[]));
        assert!(descending_same_suit(&[c(Suit::Clubs, Rank::King)]));
    }

    #[test]
    fn any_suit() {
        let run = [
            c(Suit::Hearts, Rank::Three),
            c(Suit::Spades, Rank::Two),
            c(Suit::Hearts, Rank::Ace),
        ];
        assert!(descending_any_suit(&run));
        assert!(!descending_any_suit(&[
            c(Suit::Hearts, Rank::Two),
            c(Suit::Hearts, Rank::Three)
        ]));
        assert!(!descending_any_suit(&[
            c(Suit::Hearts, Rank::Two),
            c(Suit::Hearts, Rank::Two)
        ]));
        assert!(!descending_any_suit(&[
            c(Suit::Hearts, Rank::Ace),
            c(Suit::Hearts, Rank::King)
        ]));
        assert!(descending_any_suit(&[]));
        assert!(descending_any_suit(&[c(Suit::Clubs, Rank::Ace)]));
    }

    #[test]
    fn foundation() {
        assert!(builds_foundation_up(&[], c(Suit::Clubs, Rank::Ace)));
        assert!(!builds_foundation_up(&[], c(Suit::Clubs, Rank::Two)));
        let pile = [c(Suit::Clubs, Rank::Ace)];
        assert!(builds_foundation_up(&pile, c(Suit::Clubs, Rank::Two)));
        assert!(!builds_foundation_up(&pile, c(Suit::Spades, Rank::Two)));
        assert!(!builds_foundation_up(&pile, c(Suit::Clubs, Rank::Three)));
        assert!(!builds_foundation_up(&pile, c(Suit::Clubs, Rank::Ace)));
        let almost = [c(Suit::Clubs, Rank::Queen)];
        assert!(builds_foundation_up(&almost, c(Suit::Clubs, Rank::King)));
        let full = [c(Suit::Clubs, Rank::King)];
        assert!(!builds_foundation_up(&full, c(Suit::Clubs, Rank::Ace)));
    }

    #[test]
    fn every_build_rule_accepts_exactly_the_pairs_of_its_definition() {
        for upper in every_card() {
            for lower in every_card() {
                let one_below = upper.rank.lower() == Some(lower.rank);
                let one_above = upper.rank.higher() == Some(lower.rank);
                let same_suit = upper.suit == lower.suit;
                let other_color = upper.suit.color() != lower.suit.color();
                for (rule, expected) in [
                    (BuildRule::DownAlternating, one_below && other_color),
                    (BuildRule::DownSameSuit, one_below && same_suit),
                    (
                        BuildRule::UpOrDownSameSuit,
                        (one_below || one_above) && same_suit,
                    ),
                    (BuildRule::DownOtherSuit, one_below && !same_suit),
                ] {
                    assert_eq!(
                        rule.fits(upper, lower),
                        expected,
                        "{rule:?}: {lower:?} onto {upper:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn freecell_run_capacity_doubles_only_when_empty_columns_accept_any_card() {
        assert_eq!(
            freecell_run_capacity(EmptyColumn::Any, 2, 3, RunTarget::Occupied),
            24
        );
        assert_eq!(
            freecell_run_capacity(EmptyColumn::Any, 2, 3, RunTarget::Empty),
            12
        );
        assert_eq!(
            freecell_run_capacity(EmptyColumn::Any, 2, 0, RunTarget::Empty),
            3
        );
        assert_eq!(
            freecell_run_capacity(EmptyColumn::KingOnly, 2, 3, RunTarget::Occupied),
            3
        );
        assert_eq!(
            freecell_run_capacity(EmptyColumn::KingOnly, 2, 3, RunTarget::Empty),
            3
        );
        assert_eq!(
            freecell_run_capacity(EmptyColumn::Any, 1, 100, RunTarget::Occupied),
            usize::MAX
        );
    }

    #[test]
    fn rank_plays_onto_respects_wrap_setting() {
        assert!(rank_plays_onto(0, 1, RankWrap::NoWrap));
        assert!(rank_plays_onto(1, 0, RankWrap::NoWrap));
        assert!(!rank_plays_onto(0, 0, RankWrap::Wrap));
        assert!(!rank_plays_onto(0, 2, RankWrap::Wrap));
        assert!(!rank_plays_onto(0, 12, RankWrap::NoWrap));
        assert!(!rank_plays_onto(12, 0, RankWrap::NoWrap));
        assert!(rank_plays_onto(0, 12, RankWrap::Wrap));
        assert!(rank_plays_onto(12, 0, RankWrap::Wrap));
    }

    #[test]
    fn king_stops_only_forbids_playing_onto_a_king() {
        assert!(rank_plays_onto_with_king_stops(
            12,
            11,
            RankWrap::NoWrap,
            true
        ));
        assert!(!rank_plays_onto_with_king_stops(
            11,
            12,
            RankWrap::NoWrap,
            true
        ));
        assert!(rank_plays_onto_with_king_stops(12, 0, RankWrap::Wrap, true));
        assert!(!rank_plays_onto_with_king_stops(
            0,
            12,
            RankWrap::Wrap,
            true
        ));
        assert!(rank_plays_onto_with_king_stops(
            0,
            12,
            RankWrap::Wrap,
            false
        ));
    }

    #[test]
    fn alternating_wrap_allows_king_on_ace() {
        let run = [
            c(Suit::Hearts, Rank::Two),
            c(Suit::Clubs, Rank::Ace),
            c(Suit::Diamonds, Rank::King),
            c(Suit::Spades, Rank::Queen),
        ];
        assert!(descending_alternating_wrap(&run));
        assert!(!descending_alternating_wrap(&[
            c(Suit::Clubs, Rank::Ace),
            c(Suit::Spades, Rank::King),
        ]));
        assert!(!descending_alternating_wrap(&[
            c(Suit::Hearts, Rank::King),
            c(Suit::Clubs, Rank::Ace),
        ]));
        assert!(descending_alternating_wrap(&[]));
        assert!(descending_alternating_wrap(&[c(Suit::Hearts, Rank::Ace)]));
    }

    #[test]
    fn foundation_up_from_base_wraps_king_to_ace_and_stops_at_thirteen() {
        let base = Rank::Seven;
        assert!(builds_foundation_up_from(
            &[],
            base,
            c(Suit::Hearts, Rank::Seven)
        ));
        assert!(!builds_foundation_up_from(
            &[],
            base,
            c(Suit::Hearts, Rank::Ace)
        ));
        let mut pile = vec![c(Suit::Hearts, Rank::Seven)];
        for rank in [
            Rank::Eight,
            Rank::Nine,
            Rank::Ten,
            Rank::Jack,
            Rank::Queen,
            Rank::King,
            Rank::Ace,
            Rank::Two,
            Rank::Three,
            Rank::Four,
            Rank::Five,
            Rank::Six,
        ] {
            assert!(
                builds_foundation_up_from(&pile, base, c(Suit::Hearts, rank)),
                "expected {rank:?} to fit"
            );
            assert!(!builds_foundation_up_from(
                &pile,
                base,
                c(Suit::Diamonds, rank)
            ));
            pile.push(c(Suit::Hearts, rank));
        }
        assert_eq!(pile.len(), usize::from(RANKS));
        assert!(!builds_foundation_up_from(
            &pile,
            base,
            c(Suit::Hearts, Rank::Seven)
        ));
        assert!(!builds_foundation_up_from(
            &[c(Suit::Hearts, Rank::Six)],
            base,
            c(Suit::Hearts, Rank::Seven)
        ));
    }
}
