//! MCP stdio server (`oxysol-mcp`) wrapping an injected JSON command handler.
//!
//! This package owns only the MCP transport, schema, and tool dispatch; it knows no game types
//! and forwards commands as [`serde_json::Value`] to [`BridgeHandler`].

mod build;
#[cfg(test)]
mod build_tests;
mod error;
mod managed;
mod offered;
mod process;
#[cfg(test)]
mod process_tests;
mod server;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
mod tools;
mod transport;

use serde_json::Value;

pub use error::McpError;
pub use offered::{OfferedNames, OfferedOption, OfferedValues};
pub use transport::{serve_repo_stdio, serve_stdio};

/// Bridge command executor injected by the host application.
pub trait BridgeHandler {
    /// Executes one bridge command JSON object and returns the bridge JSON response.
    fn handle(&mut self, command: Value) -> Value;
}

impl<F> BridgeHandler for F
where
    F: FnMut(Value) -> Value,
{
    fn handle(&mut self, command: Value) -> Value {
        self(command)
    }
}
