//! Checks for the baseline scenario pack in `dev/scenarios/`: protocol conformance, absence of
//! hard-coded sizes or mouse coordinates, and deterministic execution at `100x30`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use oxysol::dev_bridge::protocol::Command;
use oxysol_tui::CelebrationId;
use serde_json::{Value, json};

use super::support::program::{
    bridge_responses, path_arg, png_size, read_bytes, read_json, read_text, run_script, stderr_of,
};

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
            Command::WinStrip(args) => {
                let name = args.name.as_deref().ok_or_else(|| {
                    format!("{}:{line_no}: win_strip missing name", path.display())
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
    let names: Vec<_> = frames.iter().map(|frame| &frame["name"]).collect();
    assert_eq!(
        names,
        ["main-menu", "language-list", "season-begins", "season-over"]
    );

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

/// The scenarios that walk a menu, which reach it by id.
const MENU_SCENARIOS: [&str; 4] = [
    "achievements.jsonl",
    "game_select.jsonl",
    "settings.jsonl",
    "stats.jsonl",
];

fn commands_of(name: &str) -> Result<Vec<Command>, String> {
    let path = scenarios_dir().join(name);
    read_text(&path)?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            serde_json::from_str(line).map_err(|err| format!("{}: {line}: {err}", path.display()))
        })
        .collect()
}

#[test]
fn the_menu_scenarios_never_count_key_presses() -> Result<(), String> {
    for name in MENU_SCENARIOS {
        for cmd in commands_of(name)? {
            if let Command::Key(args) = cmd {
                assert!(
                    !matches!(args.key.as_str(), "Down" | "Up"),
                    "{name}: `{}` counts key presses instead of naming an entry",
                    args.key
                );
            }
        }
    }
    Ok(())
}

#[test]
fn the_settings_scenario_reaches_its_tabs_with_a_longer_menu_too() -> Result<(), String> {
    let mut lines = vec![
        json!({"cmd":"start","game":"klondike","seed":7,"include_state":false}).to_string(),
        json!({"cmd":"key","key":"Esc","include_state":false}).to_string(),
    ];
    let mut ids: Vec<String> = Vec::new();
    for cmd in commands_of("settings.jsonl")? {
        if let Command::Action(args) = cmd {
            lines.push(json!({"cmd":"action","id":args.id,"include_state":true}).to_string());
            ids.push(args.id);
        }
    }
    lines.push(json!({"cmd":"quit"}).to_string());
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();

    let (code, responses) = bridge_responses(&["--dev-bridge"], &refs)?;
    assert_eq!(code, 0);
    assert!(responses.iter().all(|response| response["ok"] == true));
    assert_eq!(responses[2]["state"]["screen"], "settings");
    assert_eq!(ids[0], "settings");
    for (index, id) in ids.iter().enumerate().skip(1) {
        assert_eq!(responses[index + 2]["state"]["mode"], id.as_str());
    }
    Ok(())
}

#[test]
fn the_wins_scenario_covers_first_middle_and_last_frames_of_every_celebration() -> Result<(), String>
{
    let commands = commands_of("wins.jsonl")?;
    let mut win_ids = Vec::new();
    let mut snapshots = BTreeSet::new();
    for cmd in commands {
        match cmd {
            Command::Win(args) => win_ids.push(args.id),
            Command::Snapshot(args) => {
                if let Some(name) = args.name {
                    snapshots.insert(name);
                }
            }
            _ => {}
        }
    }
    for celebration in CelebrationId::ALL {
        let id = celebration.id();
        assert!(
            win_ids.iter().any(|seen| seen == id),
            "wins.jsonl is missing `win` command for `{id}`"
        );
        for phase in ["first", "mid", "last"] {
            let expected = format!("{id}-{phase}");
            assert!(
                snapshots.contains(&expected),
                "wins.jsonl is missing snapshot `{expected}`"
            );
        }
    }
    Ok(())
}
