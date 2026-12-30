//! Nestor solver model: 8 column heights (24 bits), 4 reserve bits and the option bit in an exact
//! `u32` key, searched on the shared engine.

mod dead;
#[cfg(test)]
mod dead_tests;
mod layout;
mod model;
#[cfg(test)]
mod options_tests;
mod position;
#[cfg(test)]
pub(super) mod reference_tests;
mod steps;
#[cfg(test)]
mod tests;

pub(crate) use model::recipe;
#[cfg(test)]
pub(in crate::solver_models) use position::Position;
#[cfg(test)]
pub(in crate::solver_models) use steps::Step;
