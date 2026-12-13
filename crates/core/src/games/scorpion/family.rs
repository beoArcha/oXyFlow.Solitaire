//! Description of the Scorpion family: three rule sets over the Scorpion deal layouts, without a
//! solver model.

use super::Scorpion;
use super::setup::{CLASSIC_DEAL, Deal, THREE_BLIND_MICE_DEAL};
use crate::game::{
    Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, OptionDef, PyramidKind,
    SINGLE_DECK_SIZE, ScorpionRules, StockKind,
};
use crate::rules::EmptyColumn;
use crate::solver::SolverRecipe;

/// Cards dealt onto the columns by the one stock deal of Scorpion and Wasp.
const STOCK_DEAL_CARDS: u8 = 3;

const _: () = assert!(STOCK_DEAL_CARDS as usize == super::STOCK_DEAL);

struct Plan {
    key: &'static str,
    aliases: &'static [&'static str],
    deal: Deal,
    empty: EmptyColumn,
}

impl ScorpionRules {
    const fn plan(self) -> Plan {
        match self {
            Self::Classic => Plan {
                key: "scorpion_classic",
                aliases: &["scorpion"],
                deal: CLASSIC_DEAL,
                empty: EmptyColumn::KingOnly,
            },
            Self::Wasp => Plan {
                key: "scorpion_wasp",
                aliases: &["wasp"],
                deal: CLASSIC_DEAL,
                empty: EmptyColumn::Any,
            },
            Self::ThreeBlindMice => Plan {
                key: "scorpion_three_blind_mice",
                aliases: &["three_blind_mice"],
                deal: THREE_BLIND_MICE_DEAL,
                empty: EmptyColumn::KingOnly,
            },
        }
    }

    /// What may be moved onto an empty column.
    pub(crate) const fn empty_column(self) -> EmptyColumn {
        self.plan().empty
    }

    /// The deal of this rule set.
    pub(crate) const fn deal_plan(self) -> Deal {
        self.plan().deal
    }

    /// Whether the deal leaves cards in a stock.
    pub(crate) const fn has_stock(self) -> bool {
        self.plan().deal.stock > 0
    }
}

impl GameRules for ScorpionRules {
    fn family(&self) -> GameFamily {
        GameFamily::Scorpion
    }

    fn key(&self) -> &'static str {
        self.plan().key
    }

    fn facts(&self) -> Facts {
        let plan = self.plan();
        let has_stock = plan.deal.stock > 0;
        Facts {
            aliases: plan.aliases,
            deck_size: SINGLE_DECK_SIZE,
            stock: if has_stock {
                StockKind::DealRows
            } else {
                StockKind::None
            },
            draw_count: if has_stock { STOCK_DEAL_CARDS } else { 0 },
            has_reserve: plan.deal.reserves > 0,
            waste_moves: false,
            runs: true,
            pair_removal: false,
            foundation: FoundationOrder::KingDown,
            pyramid: PyramidKind::None,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        &[]
    }

    fn deal(&self, seed: u64, _options: GameOptions) -> Box<dyn Game> {
        Box::new(Scorpion::deal(*self, seed))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        None
    }
}
