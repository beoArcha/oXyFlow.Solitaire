//! Shared game building blocks composed by concrete games. Generic types and plain functions
//! only, never `dyn` traits.

mod column;
mod fans;
mod foundations;
mod grid;
mod ladder;
mod pairs;
mod redeal;
mod reserve;
mod talon;
#[cfg(test)]
mod tests;

pub(crate) use column::Column;
pub(crate) use fans::Fans;
pub(crate) use foundations::BaseFoundations;
pub(crate) use grid::Grid;
pub(crate) use ladder::{Deal, Ladder, LadderRules};
pub(crate) use pairs::PairRule;
pub(crate) use redeal::RedealPool;
pub(crate) use reserve::Reserve;
pub(crate) use talon::Talon;
