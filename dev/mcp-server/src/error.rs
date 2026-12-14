//! Error types for the `oxysol-mcp` stdio server.

use std::error::Error as StdError;
use std::io;
use std::path::PathBuf;

use rmcp::service::ServerInitializeError;
use thiserror::Error;

/// Errors returned when starting or running the MCP stdio server.
#[derive(Debug, Error)]
pub enum McpError {
    #[error("cannot read the current working directory")]
    CurrentDir(#[source] io::Error),
    #[error("cannot find the repository root above {}", start.display())]
    RepoRoot { start: PathBuf },
    #[error("cannot create tokio runtime")]
    Runtime(#[source] io::Error),
    #[error("MCP stdio handshake failed")]
    Initialize(#[from] Box<ServerInitializeError>),
    #[error("MCP server task failed")]
    Task(#[from] tokio::task::JoinError),
    #[error("cannot remove the screenshot folder")]
    ScreenshotCleanup(#[source] io::Error),
    #[error("the tool router has no `{tool}` tool")]
    MissingTool { tool: &'static str },
    #[error("the `{tool}` tool schema has no `{field}` property")]
    MissingSchemaProperty { tool: &'static str, field: String },
}

/// The message of `error` followed by the messages of its sources, for a log line or a tool answer.
pub fn describe_error(error: &dyn StdError) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_described_error_names_its_cause() {
        let error = McpError::Runtime(io::Error::other("no threads left"));
        assert_eq!(
            describe_error(&error),
            "cannot create tokio runtime: no threads left"
        );
    }
}
