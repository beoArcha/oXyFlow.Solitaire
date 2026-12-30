//! What a game passes to the table: its deal, its stock, what fits where, and its hints.

use super::{COLUMNS, Ladder};
use crate::card::{Card, Rank};
use crate::game::SINGLE_DECK_SIZE;
use crate::games::HintRule;
use crate::games::parts::{Column, Talon};
use crate::moves::MoveError;
use crate::rules::{BuildRule, EmptyColumn};

/// How the shuffled deck is dealt to the columns, column 1 first: `down[i]` face-down cards with
/// `up[i]` face-up cards on top. The `stock` cards that remain go to the stock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Deal {
    pub(crate) down: [usize; COLUMNS],
    pub(crate) up: [usize; COLUMNS],
    pub(crate) stock: usize,
}

impl Deal {
    /// Whether the deal uses the whole deck, for an assertion when the program is compiled.
    pub(crate) const fn uses_the_deck(&self) -> bool {
        let mut cards = self.stock;
        let mut index = 0;
        while index < COLUMNS {
            cards += self.down[index] + self.up[index];
            index += 1;
        }
        cards == SINGLE_DECK_SIZE as usize
    }

    pub(super) fn columns(&self, deck: &mut impl Iterator<Item = Card>) -> [Column; COLUMNS] {
        let mut counts = self.down.into_iter().zip(self.up);
        std::array::from_fn(|_| {
            let (down, up) = counts.next().unwrap_or_default();
            Column {
                down: deck.by_ref().take(down).collect(),
                up: deck.by_ref().take(up).collect(),
            }
        })
    }
}

/// The rules of one game on this table: a small value with the player's options in it.
///
/// Any face-up card is picked up with every card above it. The table never checks that they form a
/// run: a game that moves only runs needs a building rule that keeps every face-up column a run, as
/// Klondike has.
pub(crate) trait LadderRules: std::fmt::Debug + Copy + 'static {
    /// Hint priorities, best first. Only transfers are ranked; the table adds the foundation
    /// take-backs that enable a gain, and the stock when [`LadderRules::hints_stock`] allows it.
    const HINT_RULES: &'static [HintRule<Ladder<Self>>];

    fn deal(self) -> Deal;

    /// The stock with `stock` in it, or `None` for a game that has no stock and no waste.
    ///
    /// The number of recycles given to [`Talon::new`] must agree with [`Self::turn_stock`], because
    /// the legal moves list the stock by [`Talon::can_draw_or_recycle`]. A game that turns with
    /// [`Talon::draw`] gives `Some(0)`; with more, a stock move would be listed that is refused.
    fn talon(self, stock: Vec<Card>) -> Option<Talon>;

    /// Which card fits onto the top card of a column.
    fn build(self) -> BuildRule;

    /// Which card may start an empty column.
    fn empty_column(self) -> EmptyColumn;

    /// Whether `card` may start an empty column.
    fn starts_column(self, card: Card) -> bool {
        self.empty_column() == EmptyColumn::Any || card.rank == Rank::King
    }

    /// Whether `card`, with any cards above it, may be moved onto `column`.
    fn builds_on(self, column: &Column, card: Card) -> bool {
        match column.up.last() {
            Some(&top) => self.build().fits(top, card),
            None => self.starts_column(card),
        }
    }

    /// Plays [`crate::moves::Move::Stock`].
    fn turn_stock(self, talon: &mut Talon) -> Result<(), MoveError>;

    /// Whether the stock, when it can be turned, is worth a hint.
    fn hints_stock(table: &Ladder<Self>) -> bool;
}
