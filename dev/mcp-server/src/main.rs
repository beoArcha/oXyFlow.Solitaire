//! Standalone `oxysol-mcp` stdio server entry point.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use oxysol_mcp::{McpError, describe_error, serve_repo_stdio};

/// Relative path that identifies the repository root without naming any game.
const MCP_MANIFEST_REL: &str = "dev/mcp-server/Cargo.toml";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("oxysol-mcp: {}", describe_error(&err));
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

#[cfg(test)]
mod tests {
    use super::find_repo_root;

    #[test]
    fn find_repo_root_walks_up_to_workspace_root() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = dir.path().join("dev").join("mcp-server").join("Cargo.toml");
        std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        std::fs::write(&manifest, "[package]\nname = \"oxysol-mcp\"\n").unwrap();
        let nested = dir.path().join("crates").join("core").join("src");
        std::fs::create_dir_all(&nested).unwrap();

        assert_eq!(find_repo_root(&nested).unwrap(), dir.path());
    }
}
