//! Description of the Spider family: 1-, 2- and 4-suit variants over a double deck, one boolean
//! rule option, a complete depth-first solver for one suit and a pruned multi-phase solver for two
//! and four suits.

use super::Spider;
use crate::game::{
    DOUBLE_DECK_SIZE, Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, OptionDef,
    OptionId, PyramidKind, StockKind, SuitCount,
};
use crate::solver::{self, SolverRecipe};

/// Default solver budget for 1-suit Spider (T-29: complete depth-first search; on seeds 0–49 in
/// release builds it solves 94 % averaging 39 ms, 500 ms worst case).
const ONE_SUIT_BUDGET: u64 = 60_000;

/// Default solver budget for 2- and 4-suit Spider (T-29, P5-05, P7-58, P6-17: four-phase pruned
/// search whose beams keep only back links; on seeds 0–199 in release builds 2-suit averages
/// about 100 ms and 4-suit about 500 ms, slowest 3.4 s, staying under the 32 MiB paired-lane memory budget of
/// T-70).
const MULTI_SUIT_BUDGET: u64 = 1_000_000;

/// Cards dealt from the stock in one row (one onto each of the ten tableau columns).
const DEAL_ROW_CARDS: u8 = 10;

const OPTIONS: &[OptionDef] = &[OptionDef::bool(
    OptionId::SpiderDealEmpty,
    "spider_deal_empty",
    |o| o.spider_deal_empty,
    |o, on| o.spider_deal_empty = on,
)];

struct Plan {
    key: &'static str,
    aliases: &'static [&'static str],
    budget: u64,
}

impl SuitCount {
    const fn plan(self) -> Plan {
        match self {
            Self::One => Plan {
                key: "spider_one",
                aliases: &["spider", "spider_1"],
                budget: ONE_SUIT_BUDGET,
            },
            Self::Two => Plan {
                key: "spider_two",
                aliases: &["spider_2"],
                budget: MULTI_SUIT_BUDGET,
            },
            Self::Four => Plan {
                key: "spider_four",
                aliases: &["spider_4"],
                budget: MULTI_SUIT_BUDGET,
            },
        }
    }
}

impl GameRules for SuitCount {
    fn family(&self) -> GameFamily {
        GameFamily::Spider
    }

    fn key(&self) -> &'static str {
        self.plan().key
    }

    fn facts(&self) -> Facts {
        Facts {
            aliases: self.plan().aliases,
            deck_size: DOUBLE_DECK_SIZE,
            stock: StockKind::DealRows,
            draw_count: DEAL_ROW_CARDS,
            has_reserve: false,
            waste_moves: false,
            runs: true,
            pair_removal: false,
            foundation: FoundationOrder::KingDown,
            pyramid: PyramidKind::None,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        OPTIONS
    }

    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game> {
        Box::new(Spider::deal_with(*self, seed, options))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        Some(solver::spider::recipe(*self, self.plan().budget))
    }
}
