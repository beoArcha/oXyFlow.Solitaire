//! The harness the integration tests share: a temporary home with its storage, the application
//! with its test dependencies, and steps into the menus.

pub(crate) mod app;
pub(crate) mod home;
pub(crate) mod menu;
#[cfg(feature = "dev-bridge")]
pub(crate) mod program;
