//! Description of Nestor on the shared game contract: belongs to the Monte Carlo family, has no
//! stock, holds four single open reserve cards, removes same-rank pairs, and has no solver model
//! yet.

use super::Nestor;
use crate::game::{
    Facts, FoundationOrder, Game, GameFamily, GameOptions, GameRules, NestorRules, OptionDef,
    PyramidKind, SINGLE_DECK_SIZE, StockKind,
};
use crate::solver_models::recipe::SolverRecipe;

impl GameRules for NestorRules {
    fn family(&self) -> GameFamily {
        GameFamily::MonteCarlo
    }

    fn key(&self) -> &'static str {
        "nestor"
    }

    fn facts(&self) -> Facts {
        Facts {
            aliases: &[],
            deck_size: SINGLE_DECK_SIZE,
            stock: StockKind::None,
            draw_count: 0,
            has_reserve: true,
            has_redeal: false,
            waste_moves: false,
            runs: false,
            pair_removal: true,
            foundation: FoundationOrder::SameRankPairs,
            pyramid: PyramidKind::None,
        }
    }

    fn options(&self) -> &'static [OptionDef] {
        &[]
    }

    fn deal(&self, seed: u64, _options: GameOptions) -> Box<dyn Game> {
        Box::new(Nestor::deal(seed))
    }

    fn solver(&self) -> Option<SolverRecipe> {
        None
    }
}
