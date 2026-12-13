//! Standalone `oxysol-mcp` stdio server entry point.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use oxysol_mcp::{McpError, serve_repo_stdio};

/// Relative path that identifies the repository root without naming any game.
const MCP_MANIFEST_REL: &str = "dev/mcp-server/Cargo.toml";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("oxysol-mcp: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), McpError> {
    let cwd = std::env::current_dir().map_err(McpError::CurrentDir)?;
    let root = find_repo_root(&cwd)?;
    serve_repo_stdio(root)
}

fn find_repo_root(start: &Path) -> Result<PathBuf, McpError> {
    for ancestor in start.ancestors() {
        if ancestor.join(MCP_MANIFEST_REL).is_file() {
            return Ok(ancestor.to_path_buf());
        }
    }
    Err(McpError::RepoRoot {
        start: start.to_path_buf(),
    })
}
