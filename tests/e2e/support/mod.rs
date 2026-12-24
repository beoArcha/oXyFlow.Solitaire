//! What the end-to-end tests share: the in-process harness with its board helpers and pinned
//! deals, and the built program started in a temporary home without the variables of the host that
//! the game reads.

pub(crate) mod board;
pub(crate) mod deals;
pub(crate) mod harness;
pub(crate) mod help;
pub(crate) mod menu;
pub(crate) mod play;
pub(crate) mod player;
pub(crate) mod program;
pub(crate) mod settings;
pub(crate) mod solver;
pub(crate) mod sound;
pub(crate) mod tables;
