//! What the solver searches with: a compact model of the rules for each game, the parts the models
//! share, the generic searches over them and the recipe that binds a model to a search. Nothing here
//! knows the engine; [`crate::solver`] reaches the position and checks the answer.

mod board;
pub(crate) mod canfield;
mod face;
pub(crate) mod freecell;
pub(crate) mod golf;
mod hash;
pub(crate) mod klondike;
pub(crate) mod monte_carlo;
mod packed;
pub(crate) mod pyramid;
pub(crate) mod recipe;
pub(crate) mod scorpion;
pub(crate) mod search;
pub(crate) mod spider;
#[cfg(test)]
mod tests;
pub(crate) mod tripeaks;
mod waste;
pub(crate) mod yukon;
