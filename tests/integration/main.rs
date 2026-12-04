//! Integration tests across crate boundaries.

mod audio;
mod autosave;
#[cfg(feature = "dev-bridge")]
mod dev_bridge;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_capture;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_scenarios;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_script;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_script_folder;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_script_refusals;
#[cfg(feature = "dev-bridge")]
mod dev_script_support;
mod guide_setting;
mod migration;
mod sqlite_storage;
