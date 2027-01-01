//! Test helpers shared by the models, the contract of every model and
//! the oracle that judges them.

mod cards;
mod contract;
mod engine;
mod late_positions;
mod models;
mod naive;
mod oracle;
mod same_moves;
mod small_positions;
mod walk;

pub(super) use cards::{pile, run_of};
pub(super) use contract::{Checking, CodecContract, Faults, Picks, assert_same_search};
pub(super) use engine::advanced;
pub(super) use naive::{Naive, NaiveRules, check_naive_rules};
pub(super) use oracle::{Claim, Table, Tally, can_win, check_table_rules, check_table_rules_with};
pub(super) use small_positions::{cards, foundations, random_position};
pub(super) use walk::{NO_HOOKS, same_moves, walk, walk_with};
