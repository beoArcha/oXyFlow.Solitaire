use std::ffi::OsString;
use std::path::Path;

use super::manifest::{Manifest, Viewport};
use super::script::{is_earlier_run, scenario_text, validate_name};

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
fn an_output_folder_is_reused_only_when_empty_or_from_an_earlier_run() {
    assert!(is_earlier_run(&[]));
    assert!(is_earlier_run(&names(&["manifest.json"])));
    assert!(is_earlier_run(&names(&[
        "manifest.json",
        "logs.jsonl",
        "frames",
    ])));
    assert!(!is_earlier_run(&names(&["manifest.json", "notes.txt"])));
    assert!(!is_earlier_run(&names(&["logs.jsonl", "frames"])));
    assert!(!is_earlier_run(&names(&["notes.txt"])));
}

#[test]
fn scenario_paths_use_slashes_on_every_system() {
    assert_eq!(
        scenario_text(Path::new(r"dev\scenarios\menu.jsonl")),
        "dev/scenarios/menu.jsonl"
    );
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
    };
    let text = manifest.to_json().unwrap();
    assert!(text.ends_with("}\n"));
    assert!(text.contains("\n  \"version\": \"0.6.0\""));
    assert!(text.contains("\"seed\": null"));
    assert!(text.contains("\"frames\": []"));
}
