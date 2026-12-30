//! Yukon and its family: the [`Ladder`] table with columns whose face-up cards lie in any order.
//! Any of them moves with every card above it, in or out of sequence. Australian Patience adds a
//! stock that is turned one card at a time in a single pass; the others have no stock.

mod family;
mod hints;
#[cfg(test)]
mod tests;

use crate::card::Card;
use crate::game::YukonRules;
use crate::games::HintRule;
#[cfg(test)]
use crate::games::parts::Column;
use crate::games::parts::{Deal, Ladder, LadderRules, Talon};
use crate::moves::MoveError;
use crate::rules::{BuildRule, EmptyColumn};

/// Classic Yukon: column *i* has *i* face-down cards; column 1 one face-up card, the others five.
const CLASSIC_DEAL: Deal = Deal {
    down: [0, 1, 2, 3, 4, 5, 6],
    up: [1, 5, 5, 5, 5, 5, 5],
    stock: 0,
};

/// Australian Patience: four face-up cards in every column, the other 24 cards in the stock.
const AUSTRALIAN_DEAL: Deal = Deal {
    down: [0; 7],
    up: [4; 7],
    stock: 24,
};

const _: () = assert!(CLASSIC_DEAL.uses_the_deck() && AUSTRALIAN_DEAL.uses_the_deck());

/// A game of the Yukon family.
pub(crate) type Yukon = Ladder<YukonRules>;

impl LadderRules for YukonRules {
    const HINT_RULES: &'static [HintRule<Yukon>] = &hints::RULES;

    fn deal(self) -> Deal {
        self.deal_plan()
    }

    fn talon(self, stock: Vec<Card>) -> Option<Talon> {
        self.has_stock().then(|| Talon::new(stock, 1, Some(0)))
    }

    fn build(self) -> BuildRule {
        Self::build(self)
    }

    fn empty_column(self) -> EmptyColumn {
        EmptyColumn::KingOnly
    }

    /// There is no second pass to run out of, so an empty stock is just empty.
    fn turn_stock(self, talon: &mut Talon) -> Result<(), MoveError> {
        talon.draw()
    }

    fn hints_stock(_table: &Yukon) -> bool {
        true
    }
}

#[cfg(test)]
impl Yukon {
    fn empty(rules: YukonRules) -> Self {
        Self::cleared(rules)
    }

    fn deal(rules: YukonRules, seed: u64) -> Self {
        Self::dealt(rules, seed)
    }
}
