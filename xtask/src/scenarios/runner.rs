//! Process execution and summary printing for `cargo xtask-art scenarios`.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use super::summary::{CargoLine, extract_cargo_line, parse_manifest};
use super::{SCENARIOS_REL, ScenariosError, Viewport};

const MANIFEST_FILE: &str = "manifest.json";

#[derive(Debug, PartialEq, Eq)]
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
            crate::affected::ROOT,
            "--features",
            crate::DEV_BRIDGE_FEATURE,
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
        for line in BufReader::new(stdout).lines() {
            let line = line.map_err(|source| ScenariosError::ReadOutput {
                program: cargo.to_owned(),
                source,
            })?;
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
    strict: bool,
) -> Result<RunRow, ScenariosError> {
    let scenario_rel = format!("{SCENARIOS_REL}/{scenario}.jsonl");
    let vp_label = viewport.to_string();
    let out_dir = out_base.join(&vp_label).join(scenario);
    let mut cmd = Command::new(exe);
    cmd.arg("--dev-script")
        .arg(&scenario_rel)
        .arg("--dev-out")
        .arg(&out_dir)
        .arg("--dev-viewport")
        .arg(&vp_label);
    if strict {
        cmd.arg("--dev-strict");
    }
    let output = cmd
        .current_dir(root)
        .output()
        .map_err(|source| ScenariosError::Spawn {
            program: exe.display().to_string(),
            source,
        })?;
    summarize_output(&out_dir, scenario, viewport, &output)
}

pub(super) fn summarize_output(
    out_dir: &Path,
    scenario: &str,
    viewport: Viewport,
    output: &Output,
) -> Result<RunRow, ScenariosError> {
    let manifest_path = out_dir.join(MANIFEST_FILE);
    if !manifest_path.is_file() {
        return Ok(failed_row(scenario, viewport, output));
    }
    let text = fs::read_to_string(&manifest_path).map_err(|source| ScenariosError::Io {
        path: manifest_path.clone(),
        source,
    })?;
    let summary = parse_manifest(&text).map_err(|source| ScenariosError::Manifest {
        path: manifest_path,
        source,
    })?;
    if summary.errors == 0 && !output.status.success() {
        return Ok(failed_row(scenario, viewport, output));
    }
    Ok(RunRow {
        scenario: scenario.to_owned(),
        viewport,
        frames: summary.frames,
        errors: summary.errors,
        first_error: summary.first_error,
    })
}

fn failed_row(scenario: &str, viewport: Viewport, output: &Output) -> RunRow {
    RunRow {
        scenario: scenario.to_owned(),
        viewport,
        frames: 0,
        errors: 1,
        first_error: Some(process_error(output)),
    }
}

fn process_error(output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    if stderr.is_empty() {
        format!("process exited with {:?}", output.status.code())
    } else {
        stderr
    }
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
            row.scenario, row.viewport, row.frames, row.errors
        );
    }
    for row in rows.iter().filter(|row| row.errors > 0) {
        let detail = row.first_error.as_deref().unwrap_or("unknown error");
        eprintln!("FAIL {} ({}): {detail}", row.scenario, row.viewport);
    }
}
