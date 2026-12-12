//! Integration tests of the output folder of `--dev-script`: the marker of a run, the runs that
//! were killed, and the folders that are refused.

use std::fs;

use super::support::program::{
    SHORT, frame_files, read_bytes, read_json, read_text, run_script, stderr_of, write_scenario,
};

const MARKER: &str = ".oxysol-dev-out";

#[test]
fn a_folder_with_only_a_foreign_manifest_is_refused_and_the_file_stays() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(dir.path(), "short.jsonl", &SHORT)?;
    let out = dir.path().join("out");
    fs::create_dir_all(&out).map_err(|err| format!("create folder: {err}"))?;
    fs::write(out.join("manifest.json"), "{\"someone\":\"else\"}")
        .map_err(|err| format!("write manifest: {err}"))?;
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr_of(&output).contains("is not empty"),
        "{}",
        stderr_of(&output)
    );
    assert_eq!(
        read_text(&out.join("manifest.json"))?,
        "{\"someone\":\"else\"}"
    );
    assert!(!out.join(MARKER).exists() && !out.join("frames").exists());
    Ok(())
}

#[test]
fn a_killed_run_folder_is_used_again_and_leaves_no_old_frame() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(dir.path(), "short.jsonl", &SHORT)?;
    let out = dir.path().join("out");
    fs::create_dir_all(out.join("frames")).map_err(|err| format!("create folder: {err}"))?;
    fs::write(out.join(MARKER), b"").map_err(|err| format!("write marker: {err}"))?;
    fs::write(out.join("frames").join("0001-old.svg"), "<svg/>")
        .map_err(|err| format!("write frame: {err}"))?;
    fs::write(out.join("logs.jsonl"), "junk\n").map_err(|err| format!("write log: {err}"))?;
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    assert_eq!(
        frame_files(&out)?,
        [
            "0001-menu.png",
            "0001-menu.svg",
            "0002-quick.json",
            "0002-quick.png",
            "0002-quick.svg",
            "0003-frame-2.json",
            "0003-frame-2.png",
            "0003-frame-2.svg",
        ]
    );
    assert!(!read_text(&out.join("logs.jsonl"))?.contains("junk"));
    assert!(out.join(MARKER).exists());
    assert!(read_json(&out.join("manifest.json"))?["frames"].is_array());
    Ok(())
}

#[test]
fn a_frames_folder_with_a_foreign_file_is_refused_and_nothing_is_removed() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(dir.path(), "short.jsonl", &SHORT)?;
    let out = dir.path().join("out");
    fs::create_dir_all(out.join("frames")).map_err(|err| format!("create folder: {err}"))?;
    fs::write(out.join(MARKER), b"").map_err(|err| format!("write marker: {err}"))?;
    fs::write(out.join("frames").join("notes.txt"), "mine")
        .map_err(|err| format!("write notes: {err}"))?;
    fs::write(out.join("logs.jsonl"), "kept\n").map_err(|err| format!("write log: {err}"))?;
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(read_text(&out.join("frames").join("notes.txt"))?, "mine");
    assert_eq!(read_text(&out.join("logs.jsonl"))?, "kept\n");
    Ok(())
}

#[test]
fn an_output_path_that_is_a_file_is_refused_with_its_cause() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(dir.path(), "short.jsonl", &SHORT)?;
    let out = dir.path().join("out");
    fs::write(&out, "a file").map_err(|err| format!("write file: {err}"))?;
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr_of(&output).contains("cannot use output folder"),
        "{}",
        stderr_of(&output)
    );
    assert_eq!(read_bytes(&out)?, b"a file");
    Ok(())
}
