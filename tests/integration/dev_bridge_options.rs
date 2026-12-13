//! The rule options and the undo mode of `start` (P8-77): the names, the values and the texts of
//! the errors come from the definitions the core carries.

use oxysol_core::{OptionDef, OptionValues, Variant};
use serde_json::{Value, json};

use super::support::program::{
    bridge_responses, frame_files, read_json, run_script, stderr_of, write_scenario,
};

fn slug(variant: Variant) -> String {
    variant.rules().key().to_owned()
}

/// The JSON value of the option `definition` at `index`: a boolean or the text of a choice.
fn value_of(definition: OptionDef, index: usize) -> Value {
    match definition.values {
        OptionValues::Bool => Value::Bool(index == 1),
        OptionValues::Choices(choices) => {
            Value::String(choices.get(index).copied().unwrap_or_default().to_owned())
        }
    }
}

fn values(definition: OptionDef) -> String {
    definition.values.as_strs().join(", ")
}

fn object(pairs: &[(&str, Value)]) -> Value {
    let mut map = serde_json::Map::new();
    for (name, value) in pairs {
        map.insert((*name).to_owned(), value.clone());
    }
    Value::Object(map)
}

fn lines(lines: &[String]) -> Vec<&str> {
    lines.iter().map(String::as_str).collect()
}

fn export_of(response: &Value) -> Value {
    let text = response["export"].as_str().unwrap_or_default();
    serde_json::from_str(text).unwrap_or(Value::Null)
}

#[test]
fn every_option_of_every_variant_is_dealt_with_the_value_asked_for() -> Result<(), String> {
    let mut script = Vec::new();
    let mut cases = Vec::new();
    for variant in Variant::ALL {
        for definition in variant.rules().options() {
            for index in 1..definition.values.as_strs().len() {
                let value = value_of(*definition, index);
                script.push(
                    json!({
                        "cmd": "start",
                        "game": slug(variant),
                        "seed": 12345,
                        "options": object(&[(definition.name, value.clone())]),
                    })
                    .to_string(),
                );
                script.push(r#"{"cmd":"export"}"#.to_owned());
                cases.push((slug(variant), definition.name, value));
            }
        }
    }
    assert!(!cases.is_empty(), "the games have options to play with");
    script.push(r#"{"cmd":"quit"}"#.to_owned());
    let (code, responses) = bridge_responses(&["--dev-bridge"], &lines(&script))?;
    assert_eq!(code, 0);

    for (at, (game, name, value)) in cases.iter().enumerate() {
        let started = &responses[at * 2];
        assert_eq!(started["ok"], true, "{game} with {name}: {started}");
        let export = export_of(&responses[at * 2 + 1]);
        assert_eq!(export["game"], game.as_str(), "{export}");
        assert_eq!(
            export["options"][name], *value,
            "`{game}` must be dealt with `{name}` at {value}: {export}"
        );
    }
    Ok(())
}

#[test]
fn a_start_without_options_equals_the_defaults_of_the_game_asked_for() -> Result<(), String> {
    let variant = Variant::FreeCell(oxysol_core::FreeCellRules::Classic);
    let definitions = variant.rules().options();
    let defaults = object(
        &definitions
            .iter()
            .map(|definition| (definition.name, value_of(*definition, 0)))
            .collect::<Vec<_>>(),
    );
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            &json!({"cmd":"start","game":slug(variant),"seed":12345,"include_state":true})
                .to_string(),
            r#"{"cmd":"export"}"#,
            &json!({
                "cmd": "start",
                "game": slug(variant),
                "seed": 12345,
                "options": defaults,
                "undo": true,
                "include_state": true,
            })
            .to_string(),
            r#"{"cmd":"export"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert!(responses.iter().all(|response| response["ok"] == true));
    assert_eq!(responses[0]["state"], responses[2]["state"]);
    assert_eq!(responses[1]["export"], responses[3]["export"]);
    Ok(())
}

#[test]
fn options_that_are_not_an_object_are_refused() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","options":"three"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[0]["ok"], false);
    assert_eq!(
        responses[0]["error"],
        "`options` must be an object of rule options, such as {\"freecell_cells\": \"two\"}"
    );
    Ok(())
}

#[test]
fn an_unknown_option_lists_the_options_of_every_game() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","options":{"foo":"three"}}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[0]["ok"], false);
    let expected = format!(
        "unknown rule option `foo`; the options are: {}",
        all_option_names()
    );
    assert_eq!(responses[0]["error"], expected.as_str());
    Ok(())
}

#[test]
fn an_option_of_another_game_lists_the_options_of_this_one() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            &json!({"cmd":"start","game":"klondike","options":{"golf_wrap":true}}).to_string(),
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[0]["ok"], false);
    assert_eq!(
        responses[0]["error"],
        "rule option `golf_wrap` does not belong to `klondike`; its options are: klondike_passes, \
         klondike_any_empty"
    );
    Ok(())
}

#[test]
fn a_game_without_options_refuses_every_one() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            &json!({"cmd":"start","game":"pyramid","options":{"golf_wrap":true}}).to_string(),
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[0]["ok"], false);
    assert_eq!(
        responses[0]["error"],
        "`pyramid` has no rule options, so `golf_wrap` cannot be set"
    );
    Ok(())
}

#[test]
fn an_option_value_of_the_wrong_type_is_refused() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","options":{"klondike_any_empty":"yes"}}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[0]["ok"], false);
    assert_eq!(
        responses[0]["error"],
        "rule option `klondike_any_empty` takes true or false, got `\"yes\"`"
    );
    Ok(())
}

#[test]
fn an_option_value_outside_the_choices_is_refused() -> Result<(), String> {
    let variant = Variant::Klondike(oxysol_core::DrawCount::One);
    let passes = variant
        .rules()
        .options()
        .first()
        .copied()
        .ok_or("Klondike has the passes option")?;
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            &json!({"cmd":"start","game":slug(variant),"options":{"klondike_passes":"two"}})
                .to_string(),
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[0]["ok"], false);
    let expected = format!(
        "rule option `klondike_passes` has no value `two`; the values are: {}",
        values(passes)
    );
    assert_eq!(responses[0]["error"], expected.as_str());
    Ok(())
}

#[test]
fn a_refused_start_leaves_the_running_game_as_it_was() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","seed":7,"include_state":true}"#,
            r#"{"cmd":"export"}"#,
            r#"{"cmd":"start","game":"freecell","seed":9,"options":{"nope":true}}"#,
            r#"{"cmd":"export"}"#,
            r#"{"cmd":"key","key":"s","include_state":true}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[0]["ok"], true);
    let refused = &responses[2];
    assert_eq!(refused["ok"], false, "{refused}");
    assert_eq!(
        refused["error"],
        format!(
            "unknown rule option `nope`; the options are: {}",
            all_option_names()
        )
        .as_str()
    );
    assert_eq!(
        responses[3]["export"], responses[1]["export"],
        "the running game did not change"
    );
    assert_eq!(responses[4]["state"]["game_stats"]["seed"], 7);
    assert_eq!(
        responses[4]["state"]["game_stats"]["moves"], 1,
        "the game goes on"
    );
    Ok(())
}

#[test]
fn undo_false_refuses_to_take_a_move_back_and_says_so() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345,"undo":false,"include_state":true}"#,
            r#"{"cmd":"key","key":"s","include_state":true}"#,
            r#"{"cmd":"key","key":"u","include_state":true}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[0]["state"]["game_stats"]["undo_allowed"], false);
    assert_eq!(responses[1]["state"]["game_stats"]["moves"], 1);
    let refused = &responses[2];
    assert_eq!(
        refused["state"]["game_stats"]["moves"], 1,
        "nothing was taken back"
    );
    assert!(
        refused["state"]["status_line"].is_string(),
        "the status row says why: {refused}"
    );
    Ok(())
}

#[test]
fn a_script_starts_a_game_with_options_and_undo() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
    let scenario = write_scenario(
        dir.path(),
        "options.jsonl",
        &[
            r#"{"cmd":"start","game":"klondike","seed":12345,"options":{"klondike_passes":"three"},"undo":false}"#,
            r#"{"cmd":"snapshot","name":"three-passes"}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    let out = dir.path().join("out");
    let output = run_script(&scenario, &out, &[])?;
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&output)
    );
    let frames = frame_files(&out)?;
    assert!(
        frames.contains(&"0001-three-passes.json".to_owned()),
        "{frames:?}"
    );
    let export = read_json(&out.join("frames/0001-three-passes.json"))?;
    assert_eq!(export["options"]["klondike_passes"], "three");
    let manifest = read_json(&out.join("manifest.json"))?;
    let errors = manifest["errors"].as_array().ok_or("errors is a list")?;
    assert!(errors.is_empty(), "the run failed: {manifest}");
    Ok(())
}

#[test]
fn the_first_refusal_follows_the_alphabetical_order_of_the_keys() -> Result<(), String> {
    let (code, responses) = bridge_responses(
        &["--dev-bridge"],
        &[
            r#"{"cmd":"start","game":"klondike","options":{"spider_deal_empty":"two","klondike_passes":"two"}}"#,
            r#"{"cmd":"quit"}"#,
        ],
    )?;
    assert_eq!(code, 0);
    assert_eq!(responses[0]["ok"], false);
    assert_eq!(
        responses[0]["error"],
        "rule option `klondike_passes` has no value `two`; the values are: unlimited, three, one"
    );
    Ok(())
}

/// The names of every rule option of every variant, in menu order, once each: the set the bridge
/// lists when a name is unknown.
fn all_option_names() -> String {
    let mut names: Vec<&'static str> = Vec::new();
    for variant in Variant::ALL {
        for definition in variant.rules().options() {
            if !names.contains(&definition.name) {
                names.push(definition.name);
            }
        }
    }
    names.join(", ")
}
