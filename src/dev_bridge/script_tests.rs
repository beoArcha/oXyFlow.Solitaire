use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use super::ProtocolError;
use super::images::ImageError;
use super::manifest::{ExitReason, FrameEntry, Manifest, Viewport};
use super::script::{
    MARKER_FILE, error_message, frame_failure_message, is_frame_file, is_ours, scenario_text,
    validate_name,
};

fn names(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

#[test]
fn frame_names_take_letters_digits_dash_and_underscore_up_to_64() {
    for ok in ["menu", "klondike-quick_2", "0", &"a".repeat(64)] {
        assert!(validate_name(ok).is_ok(), "{ok}");
    }
    for bad in ["", "Menu", "a b", "a/b", "é", "a.png", &"a".repeat(65)] {
        assert!(validate_name(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_folder_is_ours_only_with_the_marker_and_the_run_files() {
    assert!(is_ours(&names(&[MARKER_FILE])));
    assert!(is_ours(&names(&[
        MARKER_FILE,
        "frames",
        "logs.jsonl",
        "manifest.json",
    ])));
    assert!(
        !is_ours(&names(&["manifest.json"])),
        "a foreign manifest is not ours"
    );
    assert!(!is_ours(&names(&["logs.jsonl", "frames"])), "no marker");
    assert!(!is_ours(&names(&[MARKER_FILE, "notes.txt"])));
}

#[test]
fn frames_are_cleared_only_when_every_entry_is_a_frame_file() {
    assert!(is_frame_file("0001-menu.svg"));
    assert!(is_frame_file("12345-frame-7.png"));
    assert!(is_frame_file("0001-menu.json"));
    assert!(!is_frame_file("notes.txt"));
    assert!(!is_frame_file("001-menu.svg"));
    assert!(!is_frame_file("0001-menu.txt"));
    assert!(!is_frame_file("0001-My notes.json"));
    assert!(!is_frame_file("0001-menu.backup.json"));
    assert!(!is_frame_file("0001-.json"));
}

#[test]
fn a_frame_that_cannot_be_written_is_named_relative_with_the_os_cause() {
    let path = PathBuf::from("C:/work/out/frames/0001-menu.png");
    let err = ProtocolError::Image(ImageError::Write {
        path,
        source: io::Error::other("Access is denied"),
    });
    let message = frame_failure_message(&err);
    assert_eq!(
        message,
        "cannot write `frames/0001-menu.png`: Access is denied"
    );
    assert!(!message.contains("C:"));
}

#[test]
fn a_missing_frame_folder_is_named_relative() {
    let err = ProtocolError::Image(ImageError::MissingFolder {
        path: PathBuf::from("out/frames/0002-x.svg"),
    });
    assert_eq!(
        frame_failure_message(&err),
        "the folder of `frames/0002-x.svg` does not exist"
    );
}

#[test]
fn scenario_paths_use_slashes_on_every_system() {
    assert_eq!(
        scenario_text(Path::new(r"dev\scenarios\menu.jsonl")),
        "dev/scenarios/menu.jsonl"
    );
}

#[test]
fn a_frame_without_a_game_leaves_the_json_field_out_of_the_manifest() {
    let entry = |json: Option<String>| FrameEntry {
        name: "menu".to_owned(),
        svg: "frames/0001-menu.svg".to_owned(),
        png: "frames/0001-menu.png".to_owned(),
        json,
        frame_id: 0,
        cols: 120,
        rows: 40,
        width: 1080,
        height: 760,
    };
    let mut manifest = minimal_manifest();
    manifest.frames = vec![entry(None)];
    let text = manifest.to_json().unwrap();
    assert!(
        !text.contains("\"json\""),
        "no json field without a game:\n{text}"
    );

    manifest.frames = vec![entry(Some("frames/0001-menu.json".to_owned()))];
    let text = manifest.to_json().unwrap();
    assert!(
        text.contains("\"json\": \"frames/0001-menu.json\""),
        "json field with a game:\n{text}"
    );
}

fn minimal_manifest() -> Manifest {
    Manifest {
        version: "0.6.0",
        scenario: "dev/menu.jsonl".to_owned(),
        seed: None,
        viewports: Vec::new(),
        elapsed_ms: 0,
        frames: Vec::new(),
        errors: Vec::new(),
        warnings: Vec::new(),
        exit_reason: ExitReason::Ok,
    }
}

#[test]
fn manifest_json_is_pretty_and_ends_with_a_line_break() {
    let manifest = Manifest {
        version: "0.6.0",
        scenario: "dev/menu.jsonl".to_owned(),
        seed: None,
        viewports: vec![Viewport {
            cols: 100,
            rows: 30,
        }],
        elapsed_ms: 0,
        frames: Vec::new(),
        errors: Vec::new(),
        warnings: Vec::new(),
        exit_reason: ExitReason::Ok,
    };
    let text = manifest.to_json().unwrap();
    assert!(text.ends_with("}\n"));
    assert!(text.contains("\n  \"version\": \"0.6.0\""));
    assert!(text.contains("\"seed\": null"));
    assert!(text.contains("\"frames\": []"));
    assert!(text.contains("\"exit_reason\": \"ok\""));
}

#[test]
fn a_failed_bridge_response_never_uses_an_empty_error_message() {
    assert_eq!(error_message(None), "command failed without message");
    assert_eq!(
        error_message(Some(String::new())),
        "command failed without message"
    );
    assert_eq!(
        error_message(Some("   ".to_owned())),
        "command failed without message"
    );
    assert_eq!(
        error_message(Some("bad argument".to_owned())),
        "bad argument"
    );
}
