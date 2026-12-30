//! Klondike: the [`Ladder`] table with a stock drawn to the waste one or three cards at a time.
//! Columns build down in alternating colours, so the face-up cards of a column are always a run.

mod family;
mod hints;
#[cfg(test)]
mod tests;

use crate::card::Card;
use crate::game::{DrawCount, GameOptions, StockPasses};
use crate::games::HintRule;
#[cfg(test)]
use crate::games::parts::Column;
use crate::games::parts::{Deal, Ladder, LadderRules, Talon};
use crate::moves::MoveError;
use crate::rules::{BuildRule, EmptyColumn};

/// Column *i* gets *i* face-down cards under one face-up card, and the stock the other 24.
const DEAL: Deal = Deal {
    down: [0, 1, 2, 3, 4, 5, 6],
    up: [1; 7],
    stock: 24,
};

const _: () = assert!(DEAL.uses_the_deck());

/// Recycles allowed through the stock in the three-pass variant: three passes are the first
/// traversal and two recycles.
const THREE_PASS_RECYCLES: u32 = 2;

/// The draw of the variant and the two options of the player.
#[derive(Debug, Clone, Copy)]
pub(crate) struct KlondikeRules {
    draw: DrawCount,
    passes: StockPasses,
    any_empty: bool,
}

/// A Klondike game.
pub(crate) type Klondike = Ladder<KlondikeRules>;

impl KlondikeRules {
    fn new(draw: DrawCount, options: GameOptions) -> Self {
        Self {
            draw,
            passes: options.klondike_passes,
            any_empty: options.klondike_any_empty,
        }
    }

    fn recycles(self) -> Option<u32> {
        match self.passes {
            StockPasses::Unlimited => None,
            StockPasses::Three => Some(THREE_PASS_RECYCLES),
            StockPasses::One => Some(0),
        }
    }
}

impl LadderRules for KlondikeRules {
    const HINT_RULES: &'static [HintRule<Klondike>] = &hints::RULES;

    fn deal(self) -> Deal {
        DEAL
    }

    fn talon(self, stock: Vec<Card>) -> Option<Talon> {
        let draw = usize::from(self.draw.cards());
        Some(Talon::new(stock, draw, self.recycles()))
    }

    fn build(self) -> BuildRule {
        BuildRule::DownAlternating
    }

    fn empty_column(self) -> EmptyColumn {
        if self.any_empty {
            EmptyColumn::Any
        } else {
            EmptyColumn::KingOnly
        }
    }

    fn turn_stock(self, talon: &mut Talon) -> Result<(), MoveError> {
        talon.draw_or_recycle()
    }

    fn hints_stock(table: &Klondike) -> bool {
        table.stock_is_useful()
    }
}

#[cfg(test)]
impl Klondike {
    fn empty(draw: DrawCount) -> Self {
        Self::empty_with(draw, GameOptions::DEFAULT)
    }

    fn empty_with(draw: DrawCount, options: GameOptions) -> Self {
        Self::cleared(KlondikeRules::new(draw, options))
    }

    fn deal(draw: DrawCount, seed: u64) -> Self {
        Self::dealt(KlondikeRules::new(draw, GameOptions::DEFAULT), seed)
    }
}
