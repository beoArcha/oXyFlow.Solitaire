//! Engine of oXySol. Pure logic: no terminal, no files, no clock, no locale.

pub mod achievements;
pub mod card;
pub mod curated;
pub mod deck;
pub mod game;
mod games;
pub mod moves;
pub mod notation;
pub mod pile;
pub mod rng;
pub mod rules;
pub mod session;
pub mod solver;
mod solver_models;
mod table_shape;
#[cfg(test)]
mod test_support;
mod variant;

pub use card::{Card, CardId, Color, Rank, Suit};
pub use game::{
    BelleLucieRules, CanfieldRules, Catalog, DrawCount, Facts, FoundationOrder, FreeCellCells,
    FreeCellRules, Game, GameFamily, GameOptions, GameRules, GolfRules, HintKnowledge, MerciState,
    MonteCarloRules, NestorRules, OptionDef, OptionId, OptionValues, PyramidKind, PyramidRules,
    RedealStatus, ScorpionRules, StockKind, StockPasses, StockStatus, SuitCount, TriPeaksRules,
    Variant, VariantSpec, YukonRules, deal, deal_with,
};
pub use moves::{Move, MoveError};
pub use pile::{PileRef, PileSnapshot, TableCard};
pub use rng::SplitMix64;
pub use session::{HintAnswer, RestoreError, Session, SessionRecord};
pub use solver::{
    Report, SolveBudget, SolverRecipe, Verdict, is_heavy_search, solve, solve_from,
    solve_from_with, solve_stoppable, solve_stoppable_with, solve_with,
};
