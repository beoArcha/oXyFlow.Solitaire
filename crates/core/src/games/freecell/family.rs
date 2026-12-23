//! Description of the FreeCell family: four rule sets over the same deal shapes, a cell-count
//! option for Classic and Baker's Game, and a best-first solver.

use super::FreeCell;
use crate::game::{
    Facts, FoundationOrder, FreeCellCells, FreeCellRules, Game, GameFamily, GameOptions, GameRules,
    OptionDef, OptionId, PyramidKind, SINGLE_DECK_SIZE, StockKind,
};
use crate::solver_models::{self, recipe::SolverRecipe};

/// Default solver budget for FreeCell variants: on seeds 0–49 it decided 98% winnable, 0%
/// unwinnable and 2% unknown, with 210 ms the slowest deal in a release build.
const SOLVER_BUDGET: u64 = 100_000;

const CELLS_OPTIONS: &[OptionDef] = &[OptionDef::choice(
    OptionId::FreeCellCells,
    "freecell_cells",
    &["four", "three", "two", "one"],
    |o| match o.freecell_cells {
        FreeCellCells::Four => 0,
        FreeCellCells::Three => 1,
        FreeCellCells::Two => 2,
        FreeCellCells::One => 3,
    },
    |o, index| {
        o.freecell_cells = match index {
            0 => FreeCellCells::Four,
            1 => FreeCellCells::Three,
            2 => FreeCellCells::Two,
            3 => FreeCellCells::One,
            _ => return false,
        };
        true
    },
)];

struct Plan {
    key: &'static str,
    aliases: &'static [&'static str],
}

impl FreeCellRules {
    const fn plan(self) -> Plan {
        match self {
            Self::Classic => Plan {
                key: "free_cell",
                aliases: &["freecell", "freecell_classic"],
            },
            Self::BakersGame => Plan {
                key: "bakers_game",
                aliases: &["freecell_bakers_game"],
            },
            Self::EightOff => Plan {
                key: "eight_off",
                aliases: &["freecell_eight_off"],
            },
            Self::SeahavenTowers => Plan {
                key: "seahaven_towers",
                aliases: &["seahaven", "freecell_seahaven_towers"],
            },
        }
    }
}

impl GameRules for FreeCellRules {
    fn family(&self) -> GameFamily {
        GameFamily::FreeCell
    }

    fn key(&self) -> &'static str {
        self.plan().key
    }

    fn facts(&self) -> Facts {
        Facts {
            aliases: self.plan().aliases,
            deck_size: SINGLE_DECK_SIZE,
            stock: StockKind::None,
            draw_count: 0,
            has_reserve: false,
            has_redeal: false,
            waste_moves: false,
            runs: true,
            pair_removal: false,
            foundation: FoundationOrder::AceUp,
            pyramid: PyramidKind::None,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        match self {
            Self::Classic | Self::BakersGame => CELLS_OPTIONS,
            Self::EightOff | Self::SeahavenTowers => &[],
        }
    }

    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game> {
        Box::new(FreeCell::deal_with(*self, seed, options))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        Some(solver_models::freecell::recipe(SOLVER_BUDGET))
    }
}
