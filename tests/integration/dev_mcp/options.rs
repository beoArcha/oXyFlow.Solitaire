//! The rule options of `new_game`: the schema lists them from the program, and a game starts with
//! them (P8-77).

use oxysol_core::{OptionValues, Variant};
use serde_json::{Value, json};

use super::{McpSession, call, get_state_export, structured_of};

fn initialize(mcp: &mut McpSession) -> Result<(), String> {
    mcp.request(
        1,
        "initialize",
        Some(json!({
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "oxysol-integration-test", "version": "0.1.0" }
        })),
    )?;
    mcp.send(&json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    }))
}

/// The rule options of the program, in menu order, once each: the name, its values and the first
/// game that takes it.
fn program_options() -> Vec<(&'static str, OptionValues, String)> {
    let mut options: Vec<(&'static str, OptionValues, String)> = Vec::new();
    for variant in Variant::ALL {
        for definition in variant.rules().options() {
            if options.iter().any(|(name, _, _)| *name == definition.name) {
                continue;
            }
            options.push((
                definition.name,
                definition.values,
                variant.rules().key().to_owned(),
            ));
        }
    }
    options
}

#[test]
fn dev_mcp_new_game_schema_lists_every_rule_option_of_the_program() -> Result<(), String> {
    let mut mcp = McpSession::spawn(&["--dev-mcp"])?;
    initialize(&mut mcp)?;
    let tools = mcp.request(2, "tools/list", None)?;
    let new_game = tools["result"]["tools"]
        .as_array()
        .and_then(|tools| tools.iter().find(|tool| tool["name"] == "new_game"))
        .ok_or("tools/list has no new_game tool")?;
    let options = &new_game["inputSchema"]["properties"]["options"];
    assert_eq!(options["type"], json!(["object", "null"]), "{options}");
    assert_eq!(options["additionalProperties"], false, "{options}");
    let properties = options["properties"]
        .as_object()
        .ok_or_else(|| format!("options is not an object: {options}"))?;

    let expected = program_options();
    assert!(!expected.is_empty(), "the program has rule options");
    let mut listed: Vec<&str> = properties.keys().map(String::as_str).collect();
    listed.sort_unstable();
    let mut wanted: Vec<&str> = expected.iter().map(|(name, _, _)| *name).collect();
    wanted.sort_unstable();
    assert_eq!(
        listed, wanted,
        "the schema lists exactly the options of the program"
    );

    for (name, values, game) in &expected {
        let property = &properties[*name];
        let description = property["description"].as_str().unwrap_or_default();
        assert!(
            description.contains(game.as_str()),
            "`{name}` must name the game that takes it (`{game}`): {property}"
        );
        match values {
            OptionValues::Bool => {
                assert_eq!(property["type"], "boolean", "{name}: {property}");
                assert_eq!(property["default"], false, "{name}: {property}");
                assert!(property.get("enum").is_none(), "{name}: {property}");
            }
            OptionValues::Choices(choices) => {
                assert_eq!(property["type"], "string", "{name}: {property}");
                let listed: Vec<&str> = property["enum"]
                    .as_array()
                    .map(|values| values.iter().filter_map(Value::as_str).collect())
                    .unwrap_or_default();
                assert_eq!(listed, *choices, "{name}: {property}");
                assert_eq!(property["default"], choices[0], "{name}: {property}");
            }
        }
    }
    let quit = call(&mut mcp, 3, "quit", json!({}))?;
    assert_eq!(structured_of(&quit)?["ok"], true);
    Ok(())
}

#[test]
fn dev_mcp_new_game_starts_a_game_with_options_and_no_undo() -> Result<(), String> {
    let mut mcp = McpSession::spawn(&["--dev-mcp"])?;
    initialize(&mut mcp)?;
    let started = call(
        &mut mcp,
        2,
        "new_game",
        json!({
            "game": "freecell",
            "seed": 12345,
            "options": { "freecell_cells": "two" },
            "undo": false,
        }),
    )?;
    let started = structured_of(&started)?;
    assert_eq!(started["ok"], true, "{started}");
    assert_eq!(
        started["state"]["game_stats"]["undo_allowed"], false,
        "the game takes the undo mode: {started}"
    );

    let (export_text, _) = get_state_export(&mut mcp, 3, json!({}))?;
    let export: Value =
        serde_json::from_str(&export_text).map_err(|err| format!("parse export: {err}"))?;
    assert_eq!(export["game"], "free_cell");
    assert_eq!(export["options"]["freecell_cells"], "two");

    let quit = call(&mut mcp, 4, "quit", json!({}))?;
    assert_eq!(structured_of(&quit)?["ok"], true);
    Ok(())
}

#[test]
fn dev_mcp_new_game_refuses_an_option_of_another_game_with_the_bridge_text() -> Result<(), String> {
    let mut mcp = McpSession::spawn(&["--dev-mcp"])?;
    initialize(&mut mcp)?;
    let refused = mcp.request(
        2,
        "tools/call",
        Some(json!({
            "name": "new_game",
            "arguments": { "game": "klondike", "options": { "golf_wrap": true } }
        })),
    )?;
    assert_eq!(refused["result"]["isError"], true, "{refused}");
    let refused = structured_of(&refused)?;
    assert_eq!(
        refused["error"],
        "rule option `golf_wrap` does not belong to `klondike`; its options are: klondike_passes, \
         klondike_any_empty"
    );
    let quit = call(&mut mcp, 3, "quit", json!({}))?;
    assert_eq!(structured_of(&quit)?["ok"], true);
    Ok(())
}
