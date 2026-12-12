//! The one list of the solver's models, for checks that are written once for every [`Model`].

use crate::game::{Game, Variant};
use crate::solver::search::Model;
use crate::solver::{freecell, golf, klondike, pyramid, spider, tripeaks, yukon};
use std::fmt::Debug;

/// A check of one model. `read` is how the solver reads a game of that variant.
pub(in crate::solver) trait ModelVisitor {
    type Output;

    fn visit<M: Model<Step: Debug + Eq>>(
        self,
        read: impl Fn(&dyn Game) -> Option<M>,
    ) -> Self::Output;
}

/// Runs `visitor` with the model of `variant`, which must have one.
pub(in crate::solver) fn with_model<V: ModelVisitor>(variant: Variant, visitor: V) -> V::Output {
    match variant {
        Variant::Klondike(draw) => {
            visitor.visit(|game| klondike::Position::from_piles(draw, &game.piles()))
        }
        Variant::FreeCell(rules) => visitor.visit(|game| {
            let piles = game.piles();
            let cells = freecell::Position::cells_in_piles(&piles)?;
            freecell::Position::from_piles(rules, cells, &piles)
        }),
        Variant::Spider(_) => visitor.visit(|game| spider::Position::from_piles(&game.piles())),
        Variant::Pyramid(rules) => visitor.visit(|game| {
            let recycles = game.stock_status().and_then(|status| status.recycles_left);
            pyramid::Position::from_piles(rules, &game.piles(), recycles.unwrap_or(0))
        }),
        Variant::Yukon(rules) => {
            visitor.visit(|game| yukon::Position::from_piles(rules, &game.piles()))
        }
        Variant::Golf => visitor.visit(|game| golf::Position::from_piles(&game.piles())),
        Variant::TriPeaks => visitor.visit(|game| tripeaks::Position::from_piles(&game.piles())),
        Variant::Scorpion(_) => panic!("{variant:?} has no model"),
    }
}
