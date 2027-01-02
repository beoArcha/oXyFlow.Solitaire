//! Integration tests across crate boundaries.
#![allow(
    clippy::expect_used,
    reason = "a helper that cannot prepare its fixture fails the test that asked for it; clippy.toml \
              allows `expect` only inside a `#[test]` function"
)]

mod audio;
mod autosave;
#[cfg(feature = "dev-bridge")]
mod dev_bridge;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_actions;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_capture;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_describe;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_options;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_play;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_scenarios;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_script;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_script_folder;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_script_refusals;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_script_strict;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_warnings;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_win;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_win_strip;
mod migration;
mod sqlite_storage;
mod storage_queries;
mod support;
