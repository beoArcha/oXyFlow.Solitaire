//! `step` with the `play` action: one move by a code of `get_state` (P8-78).

use serde_json::{Value, json};

use super::{McpSession, call, get_state_export, structured_of};
use crate::dev_bridge_play::PYRAMID_WIN;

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

fn legal_moves(export_text: &str) -> Result<Vec<String>, String> {
    let export: Value =
        serde_json::from_str(export_text).map_err(|err| format!("parse export: {err}"))?;
    export["legal_moves"]
        .as_array()
        .map(|codes| {
            codes
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .ok_or_else(|| format!("legal_moves missing: {export_text}"))
}

fn moves_of(export_text: &str) -> Result<u64, String> {
    let export: Value =
        serde_json::from_str(export_text).map_err(|err| format!("parse export: {err}"))?;
    export["counters"]["moves"]
        .as_u64()
        .ok_or_else(|| format!("no move count: {export_text}"))
}

#[test]
fn dev_mcp_plays_a_won_game_to_its_end_with_codes_from_get_state() -> Result<(), String> {
    let mut mcp = McpSession::spawn(&["--dev-mcp"])?;
    initialize(&mut mcp)?;
    let started = call(
        &mut mcp,
        2,
        "new_game",
        json!({ "cols": 120, "rows": 40, "game": "pyramid", "seed": 2 }),
    )?;
    assert_eq!(structured_of(&started)?["ok"], true);

    let mut id = 3;
    for (at, code) in PYRAMID_WIN.iter().enumerate() {
        let (export_text, view) = get_state_export(&mut mcp, id, json!({}))?;
        id += 1;
        assert_eq!(view["ok"], true, "step {at}: {view}");
        let offered = legal_moves(&export_text)?;
        assert!(
            offered.iter().any(|offered| offered == code),
            "step {at}: `{code}` is not in {offered:?}"
        );
        let played = call(
            &mut mcp,
            id,
            "step",
            json!({ "actions": [{ "kind": "play", "code": code }] }),
        )?;
        id += 1;
        let played = structured_of(&played)?;
        assert_eq!(played["ok"], true, "step {at}: {played}");
        assert_eq!(
            played["state"]["game_stats"]["moves"],
            at + 1,
            "step {at} counted one move"
        );
    }

    let (_, won) = get_state_export(&mut mcp, id, json!({}))?;
    id += 1;
    assert_eq!(won["state"]["game_stats"]["won"], true, "{won}");
    assert_eq!(won["state"]["active_overlay"], "win", "{won}");

    call(&mut mcp, id, "quit", json!({}))?;
    let (status, stderr) = mcp.wait_exit_before_eof()?;
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    Ok(())
}

#[test]
fn dev_mcp_step_stops_at_a_refused_play_and_keeps_the_moves_before_it() -> Result<(), String> {
    let mut mcp = McpSession::spawn(&["--dev-mcp"])?;
    initialize(&mut mcp)?;
    let started = call(
        &mut mcp,
        2,
        "new_game",
        json!({ "cols": 120, "rows": 40, "game": "klondike", "seed": 12345 }),
    )?;
    assert_eq!(structured_of(&started)?["ok"], true);

    let failed = mcp.request(
        3,
        "tools/call",
        Some(json!({
            "name": "step",
            "arguments": { "actions": [
                { "kind": "play", "code": "S" },
                { "kind": "key", "key": "s" },
                { "kind": "play", "code": "T2-" },
                { "kind": "play", "code": "S" }
            ] }
        })),
    )?;
    assert_eq!(failed["result"]["isError"], true, "{failed}");
    let failed = structured_of(&failed)?;
    assert_eq!(failed["ok"], false);
    assert_eq!(
        failed["failed_action_index"], 2,
        "the third action named a code Klondike cannot read: {failed}"
    );
    let error = failed["error"].as_str().unwrap_or_default();
    assert!(
        error.starts_with("the move code `T2-` cannot be read"),
        "{error}"
    );

    let (export_text, _) = get_state_export(&mut mcp, 4, json!({}))?;
    assert_eq!(
        moves_of(&export_text)?,
        2,
        "the play and the key before the refusal stayed, the one after it never ran"
    );

    call(&mut mcp, 5, "quit", json!({}))?;
    let (status, stderr) = mcp.wait_exit_before_eof()?;
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr}");
    Ok(())
}
