//! Shared game building blocks composed by concrete games. Generic types and plain functions
//! only, never `dyn` traits.

mod foundations;
mod reserve;
mod talon;
#[cfg(test)]
mod tests;

pub(crate) use foundations::BaseFoundations;
pub(crate) use reserve::Reserve;
pub(crate) use talon::Talon;
