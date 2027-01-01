//! The one list of the solver's models, for checks that are written once for every [`Model`].

use crate::game::{Game, GameOptions, Variant};
use crate::solver_models::search::Model;
use crate::solver_models::{
    canfield, freecell, golf, klondike, monte_carlo, pyramid, scorpion, spider, tripeaks, yukon,
};
use std::fmt::Debug;

/// A check of one model. `read` is how the solver reads a game of that variant.
pub(in crate::solver_models) trait ModelVisitor {
    type Output;

    fn visit<M: Model<Step: Debug + Eq>>(
        self,
        read: impl Fn(&dyn Game) -> Option<M>,
    ) -> Self::Output;
}

/// Runs `visitor` with the model of `variant`, which must have one.
pub(in crate::solver_models) fn with_model<V: ModelVisitor>(
    variant: Variant,
    visitor: V,
) -> V::Output {
    with_model_with(variant, GameOptions::DEFAULT, visitor)
}

/// Runs `visitor` with the model of `variant` under `options`, which must have one.
pub(in crate::solver_models) fn with_model_with<V: ModelVisitor>(
    variant: Variant,
    options: GameOptions,
    visitor: V,
) -> V::Output {
    match variant {
        Variant::Klondike(draw) => visitor.visit(|game| {
            let recycles = game.stock_status().and_then(|status| status.recycles_left);
            klondike::Position::from_piles_with(draw, &game.piles(), options, recycles)
        }),
        Variant::FreeCell(rules) => visitor.visit(|game| {
            let piles = game.piles();
            let cells = freecell::Position::cells_in_piles(&piles)?;
            freecell::Position::from_piles(rules, cells, &piles)
        }),
        Variant::Spider(_) => {
            visitor.visit(|game| spider::Position::from_piles_with(&game.piles(), options))
        }
        Variant::Pyramid(rules) => visitor.visit(|game| {
            let recycles = game.stock_status().and_then(|status| status.recycles_left);
            pyramid::Position::from_piles(rules, &game.piles(), recycles.unwrap_or(0))
        }),
        Variant::Yukon(rules) => {
            visitor.visit(|game| yukon::Position::from_piles(rules, &game.piles()))
        }
        Variant::Golf => {
            visitor.visit(|game| golf::Position::from_piles_with(&game.piles(), options))
        }
        Variant::TriPeaks => {
            visitor.visit(|game| tripeaks::Position::from_piles_with(&game.piles(), options))
        }
        Variant::Scorpion(rules) => {
            visitor.visit(|game| scorpion::Position::from_piles(rules, &game.piles()))
        }
        Variant::Canfield => {
            visitor.visit(|game| canfield::Position::from_piles(&game.piles(), options))
        }
        Variant::MonteCarlo(rules) => visitor.visit(|game| {
            let auto_close = options.monte_carlo_auto_close;
            monte_carlo::Position::from_piles_with(rules, auto_close, &game.piles())
        }),
        Variant::Nestor => visitor.visit(|game| {
            let reserve_row = options.nestor_reserve_row;
            monte_carlo::nestor::Position::from_piles_with(reserve_row, &game.piles())
        }),
        Variant::BelleLucie => panic!("{variant:?} has no model"),
    }
}
