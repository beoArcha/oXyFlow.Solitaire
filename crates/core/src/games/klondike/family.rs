//! Description of the Klondike family: draw-1 and draw-3 variants sharing two rule options and a
//! multi-stage depth-first + packed best-first solver.

use super::Klondike;
use crate::game::{
    DrawCount, Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, OptionDef,
    OptionId, PyramidKind, SINGLE_DECK_SIZE, StockKind, StockPasses,
};
use crate::solver::{self, SolverRecipe};

/// Default solver budget for Klondike draw 1 and draw 3 (T-29, P6-14, P7-55: 5,000-position
/// depth-first pass then packed best-first; on seeds 0–49 in release builds, draw 1 averages 40 ms
/// and draw 3 averages 87 ms within the 32 MiB paired-lane memory budget of T-70).
const SOLVER_BUDGET: u64 = 100_000;

/// Cards turned over per stock draw in Klondike Draw 3.
const DRAW_THREE: u8 = 3;

const PASSES_CHOICES: &[&str] = &["unlimited", "three", "one"];

fn passes_index(options: &GameOptions) -> usize {
    match options.klondike_passes {
        StockPasses::Unlimited => 0,
        StockPasses::Three => 1,
        StockPasses::One => 2,
    }
}

fn set_passes(options: &mut GameOptions, index: usize) -> bool {
    options.klondike_passes = match index {
        0 => StockPasses::Unlimited,
        1 => StockPasses::Three,
        2 => StockPasses::One,
        _ => return false,
    };
    true
}

const OPTIONS: &[OptionDef] = &[
    OptionDef::choice(
        OptionId::KlondikePasses,
        "klondike_passes",
        PASSES_CHOICES,
        passes_index,
        set_passes,
    ),
    OptionDef::bool(
        OptionId::KlondikeAnyEmpty,
        "klondike_any_empty",
        |o| o.klondike_any_empty,
        |o, on| o.klondike_any_empty = on,
    ),
];

struct Plan {
    key: &'static str,
    aliases: &'static [&'static str],
    draw_count: u8,
}

impl DrawCount {
    const fn plan(self) -> Plan {
        match self {
            Self::One => Plan {
                key: "klondike_one",
                aliases: &["klondike", "klondike_1"],
                draw_count: 1,
            },
            Self::Three => Plan {
                key: "klondike_three",
                aliases: &["klondike_3"],
                draw_count: DRAW_THREE,
            },
        }
    }
}

impl GameRules for DrawCount {
    fn family(&self) -> GameFamily {
        GameFamily::Klondike
    }

    fn key(&self) -> &'static str {
        self.plan().key
    }

    fn facts(&self) -> Facts {
        let plan = self.plan();
        Facts {
            aliases: plan.aliases,
            deck_size: SINGLE_DECK_SIZE,
            stock: StockKind::DrawToWaste,
            draw_count: plan.draw_count,
            has_reserve: false,
            waste_moves: true,
            runs: true,
            pair_removal: false,
            foundation: FoundationOrder::AceUp,
            pyramid: PyramidKind::None,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        OPTIONS
    }

    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game> {
        Box::new(Klondike::deal_with(*self, seed, options))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        Some(solver::klondike::recipe(SOLVER_BUDGET))
    }
}
