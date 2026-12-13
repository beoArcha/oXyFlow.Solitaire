//! `get_state` returns the export of the game, and a move of it can be played by clicking its cards.

use serde_json::{Value, json};

use crate::support::program::{bridge_values, path_arg};

use super::{McpSession, call, get_state_export, structured_of};

fn find_cell(text: &str, needle: &str) -> Option<(u16, u16)> {
    text.lines().enumerate().find_map(|(row, line)| {
        let byte = line.find(needle)?;
        let col = line[..byte].chars().count();
        Some((u16::try_from(col).ok()?, u16::try_from(row).ok()?))
    })
}

fn card_needle(code: &str) -> String {
    let rank = if code.starts_with('T') {
        "10"
    } else {
        &code[..1]
    };
    let suit = match code.chars().nth(1) {
        Some('S') => "\u{2660}",
        Some('H') => "\u{2665}",
        Some('D') => "\u{2666}",
        _ => "\u{2663}",
    };
    format!("{rank}{suit}")
}

fn pile_cards(export: &Value, code: &str) -> Vec<String> {
    export["piles"]
        .as_array()
        .and_then(|piles| piles.iter().find(|pile| pile["code"] == code))
        .and_then(|pile| pile["cards"].as_array())
        .map(|cards| {
            cards
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn dev_mcp_get_state_plays_a_transfer_move_by_clicking_its_cards() -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| format!("temporary folder: {err}"))?;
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

    let started = call(
        &mut mcp,
        2,
        "new_game",
        json!({ "cols": 120, "rows": 40, "game": "klondike", "seed": 12345, "theme": "dark", "lang": "en-US", "ascii": false }),
    )?;
    let started = structured_of(&started)?;
    let text_frame = started["text_frame"]
        .as_str()
        .ok_or("text frame missing")?
        .to_owned();

    let ticked = call(
        &mut mcp,
        3,
        "step",
        json!({ "actions": [{ "kind": "tick", "ms": 2000 }] }),
    )?;
    let ticked = structured_of(&ticked)?;
    assert_eq!(ticked["frame_id"], 1);

    let (export_text, state_view) = get_state_export(&mut mcp, 4, json!({}))?;
    assert_eq!(state_view["frame_id"], 1, "get_state advances no frame");
    assert_eq!(state_view["ok"], true);
    assert!(state_view["state"].is_object());
    assert!(state_view["warnings"].is_array());
    assert!(
        state_view.get("export").is_none(),
        "export is text content only: {state_view}"
    );
    let export: Value =
        serde_json::from_str(&export_text).map_err(|err| format!("parse: {err}"))?;
    assert_eq!(
        export["view"], "player",
        "the player view is the default: {export_text}"
    );
    assert!(
        export.get("seed").is_none(),
        "no seed in the player view: {export_text}"
    );
    assert!(
        export_text.contains("XX"),
        "hidden cards stay hidden: {export_text}"
    );
    assert_eq!(export["counters"]["elapsed_seconds"], 2);
    assert_eq!(export["counters"]["moves"], 0);
    let legal: Vec<String> = export["legal_moves"]
        .as_array()
        .ok_or("legal_moves missing")?
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    let chosen = legal
        .iter()
        .find(|mv| {
            let Some((from, to)) = mv.split_once('-') else {
                return false;
            };
            !mv.contains('x')
                && pile_cards(&export, from).last().is_some()
                && pile_cards(&export, to).last().is_some()
        })
        .ok_or("no transfer between two shown piles")?
        .clone();
    assert_eq!(chosen, "T3-T7", "the one transfer of this deal: {legal:?}");
    let (from, to) = chosen.split_once('-').ok_or("move code shape")?;
    let source_card = pile_cards(&export, from)
        .last()
        .ok_or("source empty")?
        .clone();
    let target_card = pile_cards(&export, to)
        .last()
        .ok_or("target empty")?
        .clone();
    let (sx, sy) = find_cell(&text_frame, &card_needle(&source_card))
        .ok_or("source card not in text frame")?;
    let (tx, ty) = find_cell(&text_frame, &card_needle(&target_card))
        .ok_or("target card not in text frame")?;

    let played = call(
        &mut mcp,
        5,
        "step",
        json!({ "actions": [
            { "kind": "mouse", "action": "click", "x": sx, "y": sy },
            { "kind": "mouse", "action": "click", "x": tx, "y": ty }
        ] }),
    )?;
    let played = structured_of(&played)?;
    assert_eq!(
        played["state"]["game_stats"]["moves"], 1,
        "the transfer was played: {played}"
    );

    let (after_text, after_view) = get_state_export(&mut mcp, 6, json!({}))?;
    let after: Value = serde_json::from_str(&after_text).map_err(|err| format!("parse: {err}"))?;
    assert_eq!(after["counters"]["moves"], 1);
    assert_eq!(after["counters"]["elapsed_seconds"], 2);
    assert!(
        !pile_cards(&after, from).contains(&source_card),
        "{chosen} left {from}"
    );
    assert_eq!(
        pile_cards(&after, to).last(),
        Some(&source_card),
        "{chosen} landed on {to}"
    );
    assert!(
        after["legal_moves"]
            .as_array()
            .is_some_and(|ms| !ms.iter().any(|m| m == &chosen))
    );

    let bridge_json = dir.path().join("expected.json");
    let (code, _) = bridge_values(
        &["--dev-bridge"],
        &[
            json!({"cmd": "start", "cols": 120, "rows": 40, "game": "klondike", "seed": 12345, "theme": "dark", "lang": "en-US", "ascii": false, "include_state": false}),
            json!({"cmd": "tick", "ms": 2000, "include_state": false}),
            json!({"cmd": "snapshot", "include_state": false, "include_text": false, "json_path": path_arg(&bridge_json), "view": "player"}),
        ],
    )?;
    assert_eq!(code, 0);
    let expected = std::fs::read_to_string(&bridge_json)
        .map_err(|err| format!("read bridge export: {err}"))?;
    assert_eq!(
        export_text, expected,
        "get_state gives the P8-37 bytes of the same session"
    );

    let (toml_text, toml_view) =
        get_state_export(&mut mcp, 7, json!({"view": "full", "format": "toml"}))?;
    assert_eq!(
        toml_view["frame_id"], after_view["frame_id"],
        "full view also advances no frame"
    );
    assert!(toml_text.contains("view = \"full\""), "{toml_text}");
    assert!(
        toml_text.contains("seed = \"12345\""),
        "full view only on request: {toml_text}"
    );

    let refused = mcp.request(
        8,
        "tools/call",
        Some(json!({ "name": "get_state", "arguments": { "view": "bogus" } })),
    )?;
    assert_eq!(refused["result"]["isError"], true, "{refused}");

    let quit = call(&mut mcp, 9, "quit", json!({}))?;
    assert_eq!(structured_of(&quit)?["ok"], true);
    let (status, stderr) = mcp.wait_exit_before_eof()?;
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    Ok(())
}
