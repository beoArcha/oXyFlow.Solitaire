//! Error types for the `oxysol-mcp` stdio server.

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
