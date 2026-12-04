//! Integration tests across crate boundaries.

mod audio;
mod autosave;
#[cfg(feature = "dev-bridge")]
mod dev_bridge;
#[cfg(feature = "dev-bridge")]
mod dev_bridge_capture;
mod guide_setting;
mod migration;
mod sqlite_storage;
