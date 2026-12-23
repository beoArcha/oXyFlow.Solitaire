//! Description of the La Belle Lucie family: one variant, the optional merci rule, and no solver.

use super::BelleLucie;
use crate::game::{
    BelleLucieRules, Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, OptionDef,
    OptionId, PyramidKind, SINGLE_DECK_SIZE, StockKind,
};
use crate::solver_models::recipe::SolverRecipe;

const OPTIONS: &[OptionDef] = &[OptionDef::bool(
    OptionId::BelleLucieMerci,
    "belle_lucie_merci",
    |o| o.belle_lucie_merci,
    |o, on| o.belle_lucie_merci = on,
)];

impl GameRules for BelleLucieRules {
    fn family(&self) -> GameFamily {
        GameFamily::BelleLucie
    }

    fn key(&self) -> &'static str {
        "belle_lucie"
    }

    fn facts(&self) -> Facts {
        Facts {
            aliases: &["la_belle_lucie", "la-belle-lucie"],
            deck_size: SINGLE_DECK_SIZE,
            stock: StockKind::None,
            draw_count: 0,
            has_reserve: false,
            has_redeal: true,
            waste_moves: false,
            runs: false,
            pair_removal: false,
            foundation: FoundationOrder::AceUp,
            pyramid: PyramidKind::None,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        OPTIONS
    }

    fn deal(&self, seed: u64, options: GameOptions) -> Box<dyn Game> {
        Box::new(BelleLucie::deal_with(seed, options))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        None
    }
}
