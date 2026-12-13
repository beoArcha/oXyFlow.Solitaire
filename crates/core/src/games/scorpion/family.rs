//! Description of the Scorpion family: three rule sets over the Scorpion deal layouts, without a
//! solver model.

use super::Scorpion;
use super::setup::{CLASSIC_DEAL, Deal, THREE_BLIND_MICE_DEAL};
use crate::game::{
    Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, OptionDef, PyramidKind,
    SINGLE_DECK_SIZE, ScorpionRules, StockKind,
};
use crate::solver::SolverRecipe;

struct Plan {
    key: &'static str,
    aliases: &'static [&'static str],
    deal: Deal,
}

impl ScorpionRules {
    const fn plan(self) -> Plan {
        match self {
            Self::Classic => Plan {
                key: "scorpion_classic",
                aliases: &["scorpion"],
                deal: CLASSIC_DEAL,
            },
            Self::Wasp => Plan {
                key: "scorpion_wasp",
                aliases: &["wasp"],
                deal: CLASSIC_DEAL,
            },
            Self::ThreeBlindMice => Plan {
                key: "scorpion_three_blind_mice",
                aliases: &["three_blind_mice"],
                deal: THREE_BLIND_MICE_DEAL,
            },
        }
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
            draw_count: u8::try_from(plan.deal.stock).unwrap_or(0),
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
