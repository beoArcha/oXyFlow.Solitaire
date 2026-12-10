//! The harness the integration tests share: a temporary home with its storage, the application
//! with its test dependencies, and steps into the menus.

pub(crate) mod app;
pub(crate) mod home;
#[cfg_attr(
    not(feature = "audio"),
    allow(
        dead_code,
        reason = "the sound device tests are the callers of the menu steps"
    )
)]
pub(crate) mod menu;
#[cfg(feature = "dev-bridge")]
pub(crate) mod program;
