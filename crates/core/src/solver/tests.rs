//! Test helpers shared by the solver modules, the tests of the public API, the contract of every
//! model and the oracle that judges them.

mod api;
mod cards;
mod contract;
mod engine;
mod from_position;
mod late_positions;
mod models;
mod naive;
mod oracle;
mod small_positions;
mod walk;

pub(super) use cards::{pile, run_of};
pub(super) use contract::{Checking, CodecContract, Faults, Picks, assert_same_search};
pub(super) use engine::{Engine, after, dealt};
pub(super) use naive::{Naive, NaiveRules, check_naive_rules};
pub(super) use oracle::{Claim, Table, Tally, can_win, check_table_rules};
pub(super) use small_positions::{cards, foundations, random_position};
pub(super) use walk::{NO_HOOKS, same_moves, walk};
