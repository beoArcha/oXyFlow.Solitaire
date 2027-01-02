//! MCP stdio server (`oxysol-mcp`): it builds the game and drives it over `--dev-bridge`.
//!
//! This package owns the MCP transport, schema and tool dispatch, and the orchestration of the
//! game build and child process. It knows no game types and reads the names it offers from the
//! bridge's `describe` answer.

mod answers;
mod build;
#[cfg(test)]
mod build_tests;
mod error;
mod managed;
mod offered;
mod process;
#[cfg(test)]
mod process_tests;
#[cfg(test)]
mod real_game_tests;
mod resources;
mod screenshots;
mod server;
mod sheets;
#[cfg(test)]
mod sheets_server_tests;
#[cfg(test)]
mod sheets_tests;
mod summary;
#[cfg(test)]
mod summary_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
mod tools;
mod transport;
mod win_timeline;
#[cfg(test)]
mod win_timeline_server_tests;

pub use error::{McpError, describe_error};
pub use transport::serve_repo_stdio;
