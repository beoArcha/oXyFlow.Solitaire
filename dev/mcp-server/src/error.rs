//! Error types for the `oxysol-mcp` stdio server.

use std::io;

use rmcp::service::ServerInitializeError;
use thiserror::Error;

/// Errors returned when starting or running the MCP stdio server.
#[derive(Debug, Error)]
pub enum McpError {
    #[error("cannot create tokio runtime")]
    Runtime(#[source] io::Error),
    #[error("MCP stdio handshake failed")]
    Initialize(#[from] Box<ServerInitializeError>),
    #[error("MCP server task failed")]
    Task(#[from] tokio::task::JoinError),
    #[error("cannot remove the screenshot folder")]
    ScreenshotCleanup(#[source] io::Error),
}
