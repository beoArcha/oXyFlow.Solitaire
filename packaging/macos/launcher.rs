use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const OPEN_BIN: &str = "/usr/bin/open";
const TERMINAL_BUNDLE_ID: &str = "com.apple.Terminal";
const LAUNCHER_REL_PATH: &str = "Resources/launch-oxysol.command";

fn launcher_path(exe_path: &Path) -> Option<PathBuf> {
    let contents_dir = exe_path.parent()?.parent()?;
    Some(contents_dir.join(LAUNCHER_REL_PATH))
}

fn run() -> Result<(), String> {
    let exe_path =
        env::current_exe().map_err(|err| format!("failed to locate app executable: {err}"))?;
    let launcher = launcher_path(&exe_path)
        .ok_or_else(|| format!("unexpected app bundle layout for {}", exe_path.display()))?;
    if !launcher.is_file() {
        return Err(format!("missing launcher script: {}", launcher.display()));
    }
    let status = Command::new(OPEN_BIN)
        .args(["-b", TERMINAL_BUNDLE_ID])
        .arg(&launcher)
        .status()
        .map_err(|err| format!("failed to start {OPEN_BIN}: {err}"))?;
    if !status.success() {
        return Err(format!("{OPEN_BIN} exited with status {status}"));
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("oXySol: {message}");
            ExitCode::FAILURE
        }
    }
}
