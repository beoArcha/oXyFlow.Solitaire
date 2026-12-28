//! Application layer of oXySol: arguments, paths, persistence, audio output, clipboard, logging,
//! panic hook.

pub mod about;
pub mod audio;
pub mod cli;
pub mod clipboard;
pub mod console;
#[cfg(feature = "dev-bridge")]
pub mod dev_bridge;
pub mod error;
pub mod logging;
pub mod new_window;
pub mod panic_hook;
pub mod paths;
pub mod priority;
pub mod seed;
pub mod snapshot;
pub mod solver;
pub mod storage;
pub mod theme;

#[cfg(test)]
mod test_support;
