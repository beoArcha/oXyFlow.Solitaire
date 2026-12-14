//! The `new_game` input schema names the games, themes and languages the program offers, and each one starts.

use oxysol_core::Variant;
use oxysol_tui::i18n::Locale;
use oxysol_tui::theme::ThemeId;
use serde_json::{Value, json};

use super::{McpSession, call, structured_of};

fn expected_game_values() -> Vec<String> {
    let mut games = vec!["menu".to_owned()];
    games.extend(
        Variant::ALL
            .into_iter()
            .map(|variant| variant.spec().name.to_owned()),
    );
    games
}

fn expected_theme_values() -> Result<Vec<String>, String> {
    ThemeId::ALL
        .into_iter()
        .map(|theme| {
            serde_json::to_value(theme)
                .map_err(|err| format!("theme name: {err}"))?
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| "theme name is not a string".to_owned())
        })
        .collect()
}

fn expected_lang_values() -> Vec<String> {
    Locale::offered()
        .into_iter()
        .map(|locale| locale.id().to_owned())
        .collect()
}

#[test]
fn dev_mcp_new_game_schema_lists_the_offered_names_and_each_one_starts() -> Result<(), String> {
    let games = expected_game_values();
    let themes = expected_theme_values()?;
    assert_eq!(themes.len(), ThemeId::ALL.len());
    let langs = expected_lang_values();
    let first_game = games[1].clone();

    let mut mcp = McpSession::spawn(&["--dev-mcp"])?;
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
    }))?;

    let tools_resp = mcp.request(2, "tools/list", None)?;
    let new_game_tool = tools_resp["result"]["tools"]
        .as_array()
        .ok_or("tools/list did not return tools array")?
        .iter()
        .find(|tool| tool["name"] == "new_game")
        .ok_or("tools/list has no new_game tool")?
        .clone();
    let properties = &new_game_tool["inputSchema"]["properties"];
    for (field, expected) in [("game", &games), ("theme", &themes), ("lang", &langs)] {
        assert!(
            properties[field].get("enum").is_none(),
            "the {field} property must not emit an enum: {new_game_tool}"
        );
        assert_eq!(properties[field]["type"], json!(["string", "null"]));
        let description = properties[field]["description"]
            .as_str()
            .unwrap_or_default();
        for name in expected {
            assert!(
                description.contains(name.as_str()),
                "the {field} description must suggest `{name}`: {new_game_tool}"
            );
        }
    }

    let mut next_id = 3_u64;
    let mut start = |mcp: &mut McpSession, arguments: Value| -> Result<Value, String> {
        let id = next_id;
        next_id += 1;
        let resp = call(mcp, id, "new_game", arguments)?;
        structured_of(&resp)
    };
    for game in &games {
        let started = start(&mut mcp, json!({ "game": game, "seed": 12345 }))?;
        assert_eq!(
            started["ok"], true,
            "offered game {game} must start: {started}"
        );
    }
    for theme in &themes {
        let started = start(
            &mut mcp,
            json!({ "game": first_game, "theme": theme, "seed": 12345 }),
        )?;
        assert_eq!(
            started["ok"], true,
            "offered theme {theme} must start: {started}"
        );
    }
    for lang in &langs {
        let started = start(
            &mut mcp,
            json!({ "game": first_game, "lang": lang, "seed": 12345 }),
        )?;
        assert_eq!(
            started["ok"], true,
            "offered language {lang} must start: {started}"
        );
    }

    for (arguments, expected_error) in [
        (
            json!({ "game": "nope-game" }),
            format!(
                "unknown game `nope-game`; valid games are: {}",
                games.join(", ")
            ),
        ),
        (
            json!({ "theme": "nope-theme" }),
            format!(
                "unknown theme `nope-theme`; valid themes are: {}",
                themes.join(", ")
            ),
        ),
        (
            json!({ "lang": "nope-lang" }),
            format!(
                "unknown language `nope-lang`; valid languages are: {}",
                langs.join(", ")
            ),
        ),
    ] {
        let id = next_id;
        next_id += 1;
        let resp = mcp.request(
            id,
            "tools/call",
            Some(json!({ "name": "new_game", "arguments": arguments })),
        )?;
        assert_eq!(resp["result"]["isError"], true, "{resp}");
        assert_eq!(
            structured_of(&resp)?["error"],
            Value::String(expected_error)
        );
    }

    let quit_id = next_id;
    let quit = call(&mut mcp, quit_id, "quit", json!({}))?;
    assert_eq!(structured_of(&quit)?["ok"], true);
    let (status, stderr) = mcp.wait_exit_before_eof()?;
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    Ok(())
}
