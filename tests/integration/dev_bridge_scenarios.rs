//! Checks for the baseline scenario pack in `dev/scenarios/`: protocol conformance, absence of
//! hard-coded sizes or mouse coordinates, and deterministic execution at `100x30`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use oxysol::dev_bridge::protocol::Command;
use serde_json::{Value, json};

use super::dev_script_support::{path_arg, png_size, read_bytes, read_json, run_script, stderr_of};

const MAX_NAME_LEN: usize = 64;
const FORBIDDEN_KEYS: [&str; 4] = ["cols", "rows", "x", "y"];

fn scenarios_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("dev")
        .join("scenarios")
}

fn scenario_files() -> Result<Vec<PathBuf>, String> {
    let dir = scenarios_dir();
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|err| format!("read {}: {err}", dir.display()))? {
        let entry = entry.map_err(|err| format!("dir entry: {err}"))?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "jsonl") {
            files.push(path);
        }
    }
    files.sort();
    if files.is_empty() {
        return Err(format!("no .jsonl files in {}", dir.display()));
    }
    Ok(files)
}

fn is_valid_frame_name(name: &str) -> bool {
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_';
    let len = name.chars().count();
    (1..=MAX_NAME_LEN).contains(&len) && name.chars().all(allowed)
}

fn check_scenario_file(path: &Path) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|err| format!("read {}: {err}", path.display()))?;
    let mut names = BTreeSet::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let line_no = idx + 1;
        let obj: Value = serde_json::from_str(line)
            .map_err(|err| format!("{}:{line_no}: json: {err}", path.display()))?;
        if let Some(map) = obj.as_object() {
            for key in FORBIDDEN_KEYS {
                if map.contains_key(key) {
                    return Err(format!(
                        "{}:{line_no}: forbidden field `{key}`",
                        path.display()
                    ));
                }
            }
        }
        let cmd: Command = serde_json::from_str(line)
            .map_err(|err| format!("{}:{line_no}: protocol: {err}", path.display()))?;
        match cmd {
            Command::Start(args) if args.cols.is_some() || args.rows.is_some() => {
                return Err(format!("{}:{line_no}: start sets size", path.display()));
            }
            Command::Resize(_) => {
                return Err(format!("{}:{line_no}: resize not allowed", path.display()));
            }
            Command::Mouse(_) => {
                return Err(format!("{}:{line_no}: mouse not allowed", path.display()));
            }
            Command::Snapshot(args) => {
                let name = args.name.as_deref().ok_or_else(|| {
                    format!("{}:{line_no}: snapshot missing name", path.display())
                })?;
                if !is_valid_frame_name(name) {
                    return Err(format!(
                        "{}:{line_no}: invalid frame name `{name}`",
                        path.display()
                    ));
                }
                if !names.insert(name.to_owned()) {
                    return Err(format!(
                        "{}:{line_no}: duplicate frame name `{name}`",
                        path.display()
                    ));
                }
            }
            _ => {}
        }
    }
    if names.is_empty() {
        return Err(format!(
            "{}: must have at least one snapshot",
            path.display()
        ));
    }
    Ok(())
}

#[test]
fn every_baseline_scenario_parses_with_valid_unique_snapshots_and_no_sizes_or_coords()
-> Result<(), String> {
    for path in scenario_files()? {
        check_scenario_file(&path)?;
    }
    Ok(())
}

#[test]
fn a_baseline_scenario_runs_at_100x30_with_clean_manifest_and_identical_svgs() -> Result<(), String>
{
    let scenario = scenarios_dir().join("menu.jsonl");
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let first = dir.path().join("first");
    let second = dir.path().join("second");
    let out1 = run_script(&scenario, &first, &["--dev-viewport", "100x30"])?;
    assert_eq!(out1.status.code(), Some(0), "stderr: {}", stderr_of(&out1));
    assert!(out1.stdout.is_empty());
    let out2 = run_script(&scenario, &second, &["--dev-viewport", "100x30"])?;
    assert_eq!(out2.status.code(), Some(0), "stderr: {}", stderr_of(&out2));

    let manifest = read_json(&first.join("manifest.json"))?;
    assert_eq!(manifest["scenario"], path_arg(&scenario).replace('\\', "/"));
    assert_eq!(manifest["viewports"], json!([{"cols": 100, "rows": 30}]));
    assert_eq!(manifest["errors"], json!([]));
    let frames = manifest["frames"]
        .as_array()
        .ok_or("frames is not a list")?;
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0]["name"], "main-menu");
    assert_eq!(frames[1]["name"], "language-list");

    for frame in frames {
        assert_eq!(frame["cols"], 100);
        assert_eq!(frame["rows"], 30);
        let png_rel = frame["png"].as_str().ok_or("png path")?;
        let png = read_bytes(&first.join(png_rel))?;
        assert_eq!(
            png_size(&png),
            (
                frame["width"].as_u64().unwrap_or(0),
                frame["height"].as_u64().unwrap_or(0)
            )
        );
        let svg_rel = frame["svg"].as_str().ok_or("svg path")?;
        assert_eq!(
            read_bytes(&first.join(svg_rel))?,
            read_bytes(&second.join(svg_rel))?,
            "{svg_rel}"
        );
    }
    Ok(())
}
