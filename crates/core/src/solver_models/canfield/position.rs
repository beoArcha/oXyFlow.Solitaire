//! The Canfield position of the solver: columns, talon, reserve and foundations.
//!
//! Every rank is counted from the base rank of the deal, so the base card of a suit has rank 0 and
//! its foundation is full at rank 12. Columns build round the corner, so counting from another
//! rank changes none of their rules.

use crate::card::{Card, Rank};
use crate::pile::{PileRef, PileSnapshot, TableCard};
use crate::rules::next_rank_down_wrap;
use crate::solver_models::board::{
    Columns, FULL_DECK_BITS, Foundations, Talon, Unplaced, same_talon_parts, talon_parts,
};
use crate::solver_models::face::{self, Face, NONE, RANKS, fill, is_red, rank};
use crate::solver_models::hash::PositionHash;
use crate::variant::{CanfieldRules, GameOptions};

pub(super) const COLUMNS: usize = 4;
/// Building goes round the corner, so one column can grow to the whole deck.
pub(super) const COLUMN_CAPACITY: usize = 52;
pub(super) const TALON_CAPACITY: usize = 34;
pub(super) const RESERVE_CAPACITY: usize = 13;
pub(super) const DRAW_ONE: usize = 1;

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
    pub(super) draw: usize,
    pub(super) partial_move: bool,
    pub(super) columns: Columns<COLUMNS, COLUMN_CAPACITY>,
    pub(super) talon: Talon<TALON_CAPACITY>,
    pub(super) foundations: Foundations,
    pub(super) reserve: [Face; RESERVE_CAPACITY],
    pub(super) reserve_len: u8,
}

/// Whether `lower` may be built onto `upper`: the other color, one rank down round the corner.
#[inline]
pub(super) fn fits(upper: Face, lower: Face) -> bool {
    next_rank_down_wrap(rank(upper)) == rank(lower) && is_red(upper) != is_red(lower)
}

/// The rank under the first foundation that has a card; the deal always starts one.
fn base_rank(piles: &[PileSnapshot]) -> Option<u8> {
    piles
        .iter()
        .filter(|pile| pile.pile.is_foundation())
        .find_map(|pile| pile.cards.first())
        .map(|bottom| bottom.card.rank.index())
}

fn counted_from(base: u8, card: Card) -> Card {
    let rank = (card.rank.index() + RANKS - base) % RANKS;
    Card {
        rank: Rank::ALL[usize::from(rank)],
        ..card
    }
}

fn piles_counted_from(base: u8, piles: &[PileSnapshot]) -> Vec<PileSnapshot> {
    piles
        .iter()
        .map(|pile| PileSnapshot {
            pile: pile.pile,
            cards: pile
                .cards
                .iter()
                .map(|table_card| TableCard {
                    card: counted_from(base, table_card.card),
                    ..*table_card
                })
                .collect(),
        })
        .collect()
}

impl Position {
    /// Reads the snapshot of a Canfield game under `options`. `None` when it is not a whole deck
    /// in piles that the rules allow.
    pub(in crate::solver_models) fn from_piles(
        piles: &[PileSnapshot],
        options: GameOptions,
    ) -> Option<Self> {
        let piles = piles_counted_from(base_rank(piles)?, piles);
        let (columns, talon, foundations) = talon_parts(&piles)?;
        let mut reserve = [NONE; RESERVE_CAPACITY];
        let reserve_len = fill(&mut reserve, face::cards_of(&piles, RESERVE))?;
        let draw = if options.canfield_draw_one {
            DRAW_ONE
        } else {
            usize::from(CanfieldRules::DRAW_COUNT)
        };
        let position = Self {
            draw,
            partial_move: options.canfield_partial_move,
            columns,
            talon,
            foundations,
            reserve,
            reserve_len,
        };
        position.is_whole_game().then_some(position)
    }

    /// Whether every card of the deck is in exactly one place and every column is a built run,
    /// which the steps rely on.
    fn is_whole_game(&self) -> bool {
        let mut unplaced = Unplaced(FULL_DECK_BITS);
        let home = (0..)
            .zip(self.foundations.heights())
            .flat_map(|(suit, height)| {
                let first: Face = suit * RANKS;
                first..first + height.min(RANKS)
            });
        let once = home
            .chain((0..COLUMNS).flat_map(|column| self.columns.cards(column).iter().copied()))
            .chain(self.talon.stock().iter().copied())
            .chain(self.talon.waste().iter().copied())
            .chain(self.reserve().iter().copied())
            .all(|card| unplaced.take(card).is_some());
        let built = (0..COLUMNS).all(|column| {
            let cards = self.columns.cards(column);
            cards.windows(2).all(|pair| fits(pair[0], pair[1]))
        });
        once && built && unplaced.0 == 0
    }

    /// The reserve, its playable card last.
    pub(super) fn reserve(&self) -> &[Face] {
        &self.reserve[..usize::from(self.reserve_len)]
    }

    pub(super) fn reserve_top(&self) -> Option<Face> {
        self.reserve().last().copied()
    }

    /// Whether `card` may be put on `column`. A column is empty only when the reserve is, and then
    /// it takes any card.
    pub(super) fn accepts(&self, column: usize, card: Face) -> bool {
        self.columns.top(column).is_none_or(|top| fits(top, card))
    }

    /// Whether every pile and rule matches `other`, column by column.
    pub(super) fn same(&self, other: &Self) -> bool {
        self.draw == other.draw
            && self.partial_move == other.partial_move
            && self.reserve() == other.reserve()
            && same_talon_parts(
                (&self.foundations, &other.foundations),
                (&self.columns, &other.columns),
                (&self.talon, &other.talon),
            )
    }

    pub(super) fn is_won(&self) -> bool {
        self.foundations.are_full()
    }

    /// Whether the stock moves alone lead from here to the start of a pass and back, so that how
    /// far this pass has gone changes nothing: always when one card is turned at a time, and
    /// otherwise when the waste holds whole draws or the stock is used up.
    fn passes_return_here(&self) -> bool {
        self.talon.stock().is_empty() || self.talon.waste().len().is_multiple_of(self.draw)
    }

    pub(super) fn key(&self) -> u128 {
        let mut hash = PositionHash::new();
        self.columns.feed(&mut hash);
        self.foundations.feed(&mut hash);
        hash.feed(u64::from(self.reserve_len));
        self.talon.feed_set(&mut hash);
        let drawn = if self.passes_return_here() {
            0
        } else {
            self.talon.waste().len()
        };
        hash.feed(u64::try_from(drawn).unwrap_or(u64::MAX));
        hash.key()
    }
}

/// The engine pile of the reserve.
pub(super) const RESERVE: PileRef = PileRef::Cell(0);
