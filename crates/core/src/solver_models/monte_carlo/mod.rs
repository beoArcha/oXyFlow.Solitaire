//! Monte Carlo solver model: compact 52-bit remaining-card mask + 25-bit grid-occupancy mask +
//! canonical pair ordering between gap closings, searched on the shared engine.

#[allow(
    dead_code,
    reason = "model is exercised by unit tests before being wired into GameRules::solver"
)]
mod dead;
#[cfg(test)]
mod dead_tests;
#[allow(
    dead_code,
    reason = "model is exercised by unit tests before being wired into GameRules::solver"
)]
mod grid;
#[allow(
    dead_code,
    reason = "model is exercised by unit tests before being wired into GameRules::solver"
)]
mod layout;
#[allow(
    dead_code,
    reason = "model is exercised by unit tests before being wired into GameRules::solver"
)]
mod model;
pub(crate) mod nestor;
#[cfg(test)]
mod options_tests;
#[allow(
    dead_code,
    reason = "model is exercised by unit tests before being wired into GameRules::solver"
)]
mod position;
#[cfg(test)]
pub(super) mod reference_tests;
#[allow(
    dead_code,
    reason = "model is exercised by unit tests before being wired into GameRules::solver"
)]
mod steps;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod thirteens_tests;

#[allow(
    unused_imports,
    reason = "re-exported for solver model tests and upcoming integration"
)]
pub(in crate::solver_models) use position::Position;
#[allow(
    unused_imports,
    reason = "re-exported for solver model tests and upcoming integration"
)]
pub(in crate::solver_models) use steps::Step;
