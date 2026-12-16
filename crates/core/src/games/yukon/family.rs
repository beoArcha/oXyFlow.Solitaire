//! Description of the Yukon family: every variant is one [`Plan`] composed from a building rule,
//! a deal layout and a solver budget.

use super::Yukon;
use super::setup::{AUSTRALIAN_DEAL, CLASSIC_DEAL, Deal};
use crate::game::{
    Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, OptionDef, PyramidKind,
    SINGLE_DECK_SIZE, StockKind, YukonRules,
};
use crate::rules::BuildRule;
use crate::solver::{self, SolverRecipe};

/// Default solver budget for Yukon variants without a stock (T-41, P8-61: packed best-first with
/// a 5,000-node DFS probe for Classic/Alaska/Moosehide and plain best-first for Russian; on seeds
/// 0–49 quiet release builds average 156.5 ms Classic, 5.8 ms Russian, 65.8 ms Alaska, 2.7 ms
/// Moosehide).
const STANDARD_BUDGET: u64 = 100_000;

/// Default solver budget for Australian Patience (T-41, P8-61: packed 128-bit best-first with a
/// flat visited table; on seeds 0–49 quiet release builds average 637.7 ms with 1,878.3 ms slowest
/// and 15.77 MiB measured peak heap, within the 32 MiB paired-lane memory budget of T-70).
const AUSTRALIAN_BUDGET: u64 = 300_000;

struct Plan {
    key: &'static str,
    aliases: &'static [&'static str],
    build: BuildRule,
    deal: Deal,
    budget: u64,
}

impl YukonRules {
    const fn plan(self) -> Plan {
        match self {
            Self::Classic => Plan {
                key: "yukon_classic",
                aliases: &["yukon"],
                build: BuildRule::DownAlternating,
                deal: CLASSIC_DEAL,
                budget: STANDARD_BUDGET,
            },
            Self::Russian => Plan {
                key: "yukon_russian",
                aliases: &["russian"],
                build: BuildRule::DownSameSuit,
                deal: CLASSIC_DEAL,
                budget: STANDARD_BUDGET,
            },
            Self::Alaska => Plan {
                key: "yukon_alaska",
                aliases: &["alaska"],
                build: BuildRule::UpOrDownSameSuit,
                deal: CLASSIC_DEAL,
                budget: STANDARD_BUDGET,
            },
            Self::Moosehide => Plan {
                key: "yukon_moosehide",
                aliases: &["moosehide"],
                build: BuildRule::DownOtherSuit,
                deal: CLASSIC_DEAL,
                budget: STANDARD_BUDGET,
            },
            Self::Australian => Plan {
                key: "yukon_australian",
                aliases: &["australian"],
                build: BuildRule::DownSameSuit,
                deal: AUSTRALIAN_DEAL,
                budget: AUSTRALIAN_BUDGET,
            },
        }
    }

    /// The building rule of this rule set.
    pub(crate) const fn build(self) -> BuildRule {
        self.plan().build
    }

    /// The deal of this rule set.
    pub(crate) const fn deal_plan(self) -> Deal {
        self.plan().deal
    }

    /// Whether the deal leaves cards in a stock, which is drawn once through to the waste.
    pub(crate) const fn has_stock(self) -> bool {
        self.plan().deal.stock > 0
    }
}

impl GameRules for YukonRules {
    fn family(&self) -> GameFamily {
        GameFamily::Yukon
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
                StockKind::DrawToWaste
            } else {
                StockKind::None
            },
            draw_count: u8::from(has_stock),
            has_reserve: false,
            waste_moves: has_stock,
            runs: true,
            pair_removal: false,
            foundation: FoundationOrder::AceUp,
            pyramid: PyramidKind::None,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        &[]
    }

    fn deal(&self, seed: u64, _options: GameOptions) -> Box<dyn Game> {
        Box::new(Yukon::deal(*self, seed))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        Some(solver::yukon::recipe(*self, self.plan().budget))
    }
}
