//! Description of the Scorpion family: three rule sets over the Scorpion deal layouts and their
//! solver budgets.

use super::setup::{CLASSIC_DEAL, Deal, THREE_BLIND_MICE_DEAL};
use super::{STOCK_DEAL, Scorpion};
use crate::game::{
    Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, OptionDef, PyramidKind,
    SINGLE_DECK_SIZE, ScorpionRules, StockKind,
};
use crate::solver_models::{self, recipe::SolverRecipe};

/// Default solver budget for Scorpion and Three Blind Mice: packed 128-bit best-first with a flat
/// visited table (heavy; 21.46 MiB calculated, 17.94 MiB measured peak heap).
const HEAVY_BUDGET: u64 = 400_000;

/// Default solver budget for Wasp: packed 128-bit best-first with a reserved `HashSet` (light;
/// 5.73 MiB calculated peak heap).
const WASP_BUDGET: u64 = 100_000;

struct Plan {
    key: &'static str,
    aliases: &'static [&'static str],
    deal: Deal,
    budget: u64,
}

impl ScorpionRules {
    const fn plan(self) -> Plan {
        match self {
            Self::Classic => Plan {
                key: "scorpion_classic",
                aliases: &["scorpion"],
                deal: CLASSIC_DEAL,
                budget: HEAVY_BUDGET,
            },
            Self::Wasp => Plan {
                key: "scorpion_wasp",
                aliases: &["wasp"],
                deal: CLASSIC_DEAL,
                budget: WASP_BUDGET,
            },
            Self::ThreeBlindMice => Plan {
                key: "scorpion_three_blind_mice",
                aliases: &["three_blind_mice"],
                deal: THREE_BLIND_MICE_DEAL,
                budget: HEAVY_BUDGET,
            },
        }
    }

    /// The deal of this rule set.
    pub(crate) const fn deal_plan(self) -> Deal {
        self.plan().deal
    }

    /// Whether the deal puts the piles on the table that the rule set names for the solver too.
    const fn deal_matches_table(self) -> bool {
        let deal = self.deal_plan();
        deal.down.len() == self.column_count()
            && deal.up.len() == self.column_count()
            && deal.reserves == self.reserve_count()
            && (deal.stock > 0) == self.has_stock()
    }
}

const _: () = {
    assert!(ScorpionRules::Classic.deal_matches_table());
    assert!(ScorpionRules::Wasp.deal_matches_table());
    assert!(ScorpionRules::ThreeBlindMice.deal_matches_table());
};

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
            draw_count: if has_stock { STOCK_DEAL } else { 0 },
            has_reserve: plan.deal.reserves > 0,
            has_redeal: false,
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
        Some(solver_models::scorpion::recipe(*self, self.plan().budget))
    }
}
