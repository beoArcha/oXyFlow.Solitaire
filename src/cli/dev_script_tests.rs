//! Tests of the `--dev-script`, `--dev-out` and `--dev-viewport` arguments.

use super::*;

fn to_args(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn dev_modes_reject_game_and_lang() {
    assert_eq!(
        parse(to_args(&["--dev-bridge", "--game", "klondike_one"])).unwrap_err(),
        CliError::Conflicts {
            flag: "--game",
            other: "--dev-bridge",
        }
    );
    assert_eq!(
        parse(to_args(&["--dev-bridge", "--lang", "pl"])).unwrap_err(),
        CliError::Conflicts {
            flag: "--lang",
            other: "--dev-bridge",
        }
    );
    assert_eq!(
        parse(to_args(&[
            "--dev-script",
            "a.jsonl",
            "--dev-out",
            "out",
            "--game",
            "golf",
        ]))
        .unwrap_err(),
        CliError::Conflicts {
            flag: "--game",
            other: "--dev-script",
        }
    );
    assert_eq!(
        parse(to_args(&[
            "--dev-script",
            "a.jsonl",
            "--dev-out",
            "out",
            "--lang",
            "pl",
        ]))
        .unwrap_err(),
        CliError::Conflicts {
            flag: "--lang",
            other: "--dev-script",
        }
    );
}

#[test]
fn dev_script_and_dev_out_parse_together_with_seed() {
    let parsed = parse(to_args(&[
        "--dev-script",
        "dev/menu.jsonl",
        "--dev-out",
        "out/menu",
        "--seed",
        "7",
    ]))
    .unwrap();
    assert_eq!(parsed.dev_script, Some(PathBuf::from("dev/menu.jsonl")));
    assert_eq!(parsed.dev_out, Some(PathBuf::from("out/menu")));
    assert_eq!(parsed.seed, Some(7));
    assert_eq!(parsed.dev_viewport, None);
}

#[test]
fn dev_script_needs_dev_out_and_dev_out_needs_dev_script() {
    assert_eq!(
        parse(to_args(&["--dev-script", "a.jsonl"])).unwrap_err(),
        CliError::Requires {
            flag: "--dev-script",
            required: "--dev-out",
        }
    );
    assert_eq!(
        parse(to_args(&["--dev-out", "out"])).unwrap_err(),
        CliError::Requires {
            flag: "--dev-out",
            required: "--dev-script",
        }
    );
}

#[test]
fn dev_script_conflicts_with_dev_bridge_and_dev_log() {
    let with_bridge = parse(to_args(&[
        "--dev-script",
        "a.jsonl",
        "--dev-out",
        "out",
        "--dev-bridge",
    ]));
    assert_eq!(
        with_bridge.unwrap_err(),
        CliError::Conflicts {
            flag: "--dev-script",
            other: "--dev-bridge",
        }
    );
    let with_log = parse(to_args(&[
        "--dev-script",
        "a.jsonl",
        "--dev-out",
        "out",
        "--dev-log",
        "trace.jsonl",
    ]));
    assert_eq!(
        with_log.unwrap_err(),
        CliError::Conflicts {
            flag: "--dev-script",
            other: "--dev-log",
        }
    );
}

#[test]
fn dev_viewport_takes_cols_x_rows_and_needs_dev_script() {
    let parsed = parse(to_args(&[
        "--dev-script",
        "a.jsonl",
        "--dev-out",
        "out",
        "--dev-viewport",
        "100x30",
    ]))
    .unwrap();
    assert_eq!(
        parsed.dev_viewport,
        Some(DevViewport {
            cols: 100,
            rows: 30,
        })
    );
    assert_eq!(
        parse(to_args(&["--dev-viewport", "100x30"])).unwrap_err(),
        CliError::Requires {
            flag: "--dev-viewport",
            required: "--dev-script",
        }
    );
}

#[test]
fn dev_viewport_rejects_zero_missing_parts_and_letters() {
    for bad in ["0x30", "100x0", "100", "100x", "x30", "axb", "100x30x2", ""] {
        let err = parse(to_args(&[
            "--dev-script",
            "a.jsonl",
            "--dev-out",
            "out",
            "--dev-viewport",
            bad,
        ]))
        .unwrap_err();
        assert_eq!(
            err,
            CliError::InvalidValue {
                flag: "--dev-viewport",
                value: bad.to_string(),
            },
            "{bad}"
        );
    }
    assert_eq!(
        parse(to_args(&["--dev-viewport"])).unwrap_err(),
        CliError::MissingValue("--dev-viewport")
    );
}

#[test]
fn dev_script_and_dev_out_reject_an_empty_value_and_a_missing_one() {
    assert_eq!(
        parse(to_args(&["--dev-script", ""])).unwrap_err(),
        CliError::InvalidValue {
            flag: "--dev-script",
            value: String::new(),
        }
    );
    assert_eq!(
        parse(to_args(&["--dev-out"])).unwrap_err(),
        CliError::MissingValue("--dev-out")
    );
}

#[test]
fn dev_strict_parses_with_dev_script_and_requires_it() {
    let parsed = parse(to_args(&[
        "--dev-script",
        "a.jsonl",
        "--dev-out",
        "out",
        "--dev-strict",
    ]))
    .unwrap();
    assert!(parsed.dev_strict);

    assert_eq!(
        parse(to_args(&["--dev-strict"])).unwrap_err(),
        CliError::Requires {
            flag: "--dev-strict",
            required: "--dev-script",
        }
    );
}
