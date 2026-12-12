//! Achievement counters, rules and registry (O-121, decision T-71). Pure domain logic: no files,
//! no SQL, no clocks and no presentation.

pub mod counters;
pub mod registry;
pub mod rules;
#[cfg(test)]
mod tests;

pub use counters::{CounterChange, CounterOp, Counters, keys, started_key, variant_name, won_key};
pub use registry::{REGISTRY, check, find, ids};
pub use rules::{
    Achievement, AchievementEntry, AchievementIcon, EveryVariant, Threshold, check_in,
};
