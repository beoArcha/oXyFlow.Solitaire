//! The `describe` command of the dev bridge: what a `start` offers, before any game.

use oxysol_core::{OptionValues, Variant};
use oxysol_tui::i18n::{Locale, t_in};
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{CelebrationId, celebration_info};
use serde_json::{Value, json};

use super::support::program::{
    bridge_responses, frame_files, read_json, run_script, stderr_of, write_scenario,
};

/// The games a `start` accepts: the menu and the slug of every variant, in menu order.
fn game_names() -> Vec<String> {
    let mut names = vec!["menu".to_owned()];
    names.extend(
        Variant::ALL
            .into_iter()
            .map(|variant| variant.spec().name.to_owned()),
    );
    names
}

/// The themes a `start` accepts, by their serde names.
fn theme_names() -> Vec<String> {
    ThemeId::ALL
        .into_iter()
        .filter_map(|theme| serde_json::to_value(theme).ok())
        .filter_map(|value| value.as_str().map(str::to_owned))
        .collect()
}

/// The languages a `start` accepts.
fn lang_names() -> Vec<String> {
    Locale::offered()
        .into_iter()
        .map(|locale| locale.id().to_owned())
        .collect()
}

/// The rule options the program has, once each, in menu order: name, type, choices when it has them
/// and the games that take it.
fn option_entries() -> Vec<Value> {
    let mut names: Vec<&'static str> = Vec::new();
    let mut values: Vec<OptionValues> = Vec::new();
    let mut games: Vec<Vec<String>> = Vec::new();
    for variant in Variant::ALL {
        for definition in variant.rules().options() {
            let game = variant.rules().key().to_owned();
            match names.iter().position(|name| *name == definition.name) {
                Some(at) => games[at].push(game),
                None => {
                    names.push(definition.name);
                    values.push(definition.values);
                    games.push(vec![game]);
                }
            }
        }
    }
    names
        .iter()
        .zip(values)
        .zip(games)
        .map(|((name, values), games)| match values {
            OptionValues::Bool => json!({
                "name": name,
                "type": "bool",
                "games": games,
            }),
            OptionValues::Choices(choices) => json!({
                "name": name,
                "type": "choice",
                "choices": choices,
                "games": games,
            }),
        })
        .collect()
}

fn win_entries() -> Vec<Value> {
    CelebrationId::ALL
        .into_iter()
        .map(|id| {
            let info = celebration_info(id);
            json!({
                "id": info.id.id(),
                "family": info.family,
                "title": t_in(Locale::EnUs, info.caption_key),
                "frames": info.frames,
                "duration_ms": info.duration_ms,
            })
        })
        .collect()
}

fn offered(response: &Value) -> &Value {
    &response["offered"]
}

#[test]
fn describe_before_a_start_offers_the_names_of_the_program() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[r#"{"cmd":"describe"}"#, r#"{"cmd":"quit"}"#],
    )?;
    assert_eq!(code, 0);
    let response = &responses[0];
    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(response["frame_id"], Value::Null, "no frame is drawn");
    assert_eq!(response["events"], json!([]));
    for absent in ["state", "text_frame", "images", "json", "export"] {
        assert!(
            response.get(absent).is_none(),
            "`{absent}` is absent: {response}"
        );
    }
    let names = offered(response);
    assert_eq!(names["games"], json!(game_names()), "{names}");
    assert_eq!(names["themes"], json!(theme_names()), "{names}");
    assert_eq!(names["langs"], json!(lang_names()), "{names}");
    assert_eq!(names["options"], Value::Array(option_entries()), "{names}");
    assert_eq!(names["wins"], Value::Array(win_entries()), "{names}");
    Ok(())
}

#[test]
fn describe_creates_no_session() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"describe"}"#,
            r#"{"cmd":"key","key":"s"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(
        responses[1]["ok"], false,
        "still no session: {}",
        responses[1]
    );
    assert_eq!(
        responses[1]["error"],
        "no session started; send `start` first"
    );
    Ok(())
}

#[test]
fn describe_leaves_a_running_game_and_its_frame_as_they_were() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"describe"}"#,
            r#"{"cmd":"export"}"#,
            r#"{"cmd":"describe"}"#,
            r#"{"cmd":"export"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    let first = &responses[1];
    let second = &responses[3];
    assert_eq!(first["ok"], true);
    assert_eq!(
        first["frame_id"], responses[0]["frame_id"],
        "no frame moves"
    );
    assert_eq!(second["frame_id"], first["frame_id"]);
    assert_eq!(
        offered(second),
        offered(first),
        "the answer does not change"
    );
    assert_eq!(
        responses[4]["export"], responses[2]["export"],
        "the running game did not change"
    );
    Ok(())
}

#[test]
fn a_script_refuses_describe() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "describe.jsonl",
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345}"#,
            r#"{"cmd":"describe"}"#,
            r#"{"cmd":"snapshot","name":"after-describe"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(
        output.status.code(),
        Some(1),
        "stderr: {}",
        stderr_of(&output)
    );
    let manifest = read_json(&out.join("manifest.json"))?;
    let errors = manifest["errors"].as_array().ok_or("errors is a list")?;
    assert_eq!(errors.len(), 1, "one refusal: {manifest}");
    assert_eq!(errors[0]["cmd"], "describe");
    assert_eq!(
        errors[0]["message"],
        "`describe` is not allowed in a script: its answer would go nowhere in a run"
    );
    assert_eq!(
        frame_files(&out)?,
        [
            "0001-after-describe.json",
            "0001-after-describe.png",
            "0001-after-describe.svg"
        ],
        "the run goes on and the frame is written"
    );
    Ok(())
}
