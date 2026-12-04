//! Process execution and summary printing for `cargo xtask scenarios`.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::summary::{CargoLine, extract_cargo_line, parse_manifest};
use super::{SCENARIOS_REL, ScenariosError, Viewport};

const MANIFEST_FILE: &str = "manifest.json";

pub struct RunRow {
    pub scenario: String,
    pub viewport: Viewport,
    pub frames: usize,
    pub errors: usize,
    pub first_error: Option<String>,
}

pub fn build_dev_binary(cargo: &str, root: &Path) -> Result<PathBuf, ScenariosError> {
    let mut child = Command::new(cargo)
        .args([
            "build",
            "--bin",
            "oxysol",
            "--features",
            "dev-bridge",
            "--message-format=json",
        ])
        .current_dir(root)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|source| ScenariosError::Spawn {
            program: cargo.to_owned(),
            source,
        })?;

    let mut executable = None;
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            match extract_cargo_line(&line) {
                Some(CargoLine::Executable(path)) => executable = Some(path),
                Some(CargoLine::Message(text)) => eprint!("{text}"),
                None => {}
            }
        }
    }

    let status = child.wait().map_err(|source| ScenariosError::Wait {
        program: cargo.to_owned(),
        source,
    })?;
    if !status.success() {
        return Err(ScenariosError::BuildFailed {
            code: status.code(),
        });
    }
    executable.ok_or(ScenariosError::ExecutableNotFound)
}

pub fn run_one(
    root: &Path,
    exe: &Path,
    out_base: &Path,
    scenario: &str,
    viewport: Viewport,
) -> Result<RunRow, ScenariosError> {
    let scenario_rel = format!("{SCENARIOS_REL}/{scenario}.jsonl");
    let vp_label = viewport.label();
    let out_dir = out_base.join(&vp_label).join(scenario);
    let output = Command::new(exe)
        .arg("--dev-script")
        .arg(&scenario_rel)
        .arg("--dev-out")
        .arg(&out_dir)
        .arg("--dev-viewport")
        .arg(&vp_label)
        .current_dir(root)
        .output()
        .map_err(|source| ScenariosError::Spawn {
            program: exe.display().to_string(),
            source,
        })?;

    let manifest_path = out_dir.join(MANIFEST_FILE);
    if manifest_path.is_file() {
        let text = fs::read_to_string(&manifest_path).map_err(|source| ScenariosError::Io {
            path: manifest_path.clone(),
            source,
        })?;
        let summary = parse_manifest(&text).map_err(|source| ScenariosError::Manifest {
            path: manifest_path,
            source,
        })?;
        let (errors, first_error) = if summary.errors == 0 && !output.status.success() {
            (
                1,
                Some(format!("process exited with {:?}", output.status.code())),
            )
        } else {
            (summary.errors, summary.first_error)
        };
        return Ok(RunRow {
            scenario: scenario.to_owned(),
            viewport,
            frames: summary.frames,
            errors,
            first_error,
        });
    }

    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    let message = if stderr.is_empty() {
        format!("process exited with {:?}", output.status.code())
    } else {
        stderr
    };
    Ok(RunRow {
        scenario: scenario.to_owned(),
        viewport,
        frames: 0,
        errors: 1,
        first_error: Some(message),
    })
}

pub fn print_table(rows: &[RunRow]) {
    let name_width = rows
        .iter()
        .map(|row| row.scenario.len())
        .max()
        .unwrap_or(0)
        .max("scenario".len());
    println!(
        "{:<name_width$}  {:<8}  {:>6}  {:>6}",
        "scenario", "viewport", "frames", "errors"
    );
    for row in rows {
        println!(
            "{:<name_width$}  {:<8}  {:>6}  {:>6}",
            row.scenario,
            row.viewport.label(),
            row.frames,
            row.errors
        );
    }
    for row in rows.iter().filter(|row| row.errors > 0) {
        let detail = row.first_error.as_deref().unwrap_or("unknown error");
        eprintln!("FAIL {} ({}): {detail}", row.scenario, row.viewport);
    }
}
