//! Monte Carlo solver model: compact 52-bit remaining-card mask + 25-bit grid-occupancy mask +
//! canonical pair ordering between gap closings, searched on the shared engine.

mod dead;
#[cfg(test)]
mod dead_tests;
mod grid;
#[cfg(test)]
mod key_tests;
mod layout;
mod model;
pub(crate) mod nestor;
#[cfg(test)]
mod options_tests;
mod position;
#[cfg(test)]
pub(in crate::solver_models) mod reference_tests;
mod steps;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod thirteens_tests;

pub(crate) use model::recipe;
#[cfg(test)]
pub(in crate::solver_models) use position::Position;
#[cfg(test)]
pub(in crate::solver_models) use steps::Step;
