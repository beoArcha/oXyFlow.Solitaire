//! Nestor solver model: 8 column heights (24 bits), 4 reserve bits and the option bit in an exact
//! `u32` key, searched on the shared engine.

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
mod layout;
#[allow(
    dead_code,
    reason = "model is exercised by unit tests before being wired into GameRules::solver"
)]
mod model;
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
