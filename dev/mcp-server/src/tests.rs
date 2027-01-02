//! The server's tool mapping: each tool call becomes the bridge command it names.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::runtime::Builder;
use tokio::task::LocalSet;

use crate::managed::{ManagedConfig, ManagedSession};
use crate::offered::{OfferedNames, OfferedOption, OfferedValues, OfferedWin, apply_offered};
use crate::test_support::{
    BuildStep, FakeBehavior, FakeBuilder, FakeLauncher, FakeLauncherState, FakeReply, McpClient,
    built_game, repo_root, standard_reply,
};
use crate::tools::{NewGameArgs, StepAction};
use crate::transport::serve_managed_transport;

/// The first bytes of every PNG, written by the fake `snapshot`.
const PNG_MAGIC: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

fn offered() -> OfferedNames {
    OfferedNames {
        games: vec!["made-up-game".to_owned()],
        themes: vec!["made-up-theme".to_owned()],
        langs: vec!["xx-XX".to_owned()],
        options: vec![
            OfferedOption {
                name: "made_up_switch".to_owned(),
                values: OfferedValues::Bool,
                games: vec!["made-up-game".to_owned()],
            },
            OfferedOption {
                name: "made_up_choice".to_owned(),
                values: OfferedValues::Choices(vec!["one".to_owned(), "two".to_owned()]),
                games: vec!["made-up-game".to_owned()],
            },
        ],
        wins: vec![OfferedWin {
            id: "made_up_win".to_owned(),
            family: "made_up_family".to_owned(),
            title: "Made up win".to_owned(),
            frames: 5,
            duration_ms: 800,
        }],
    }
}

/// The `describe` answer of [`offered`], so the background build's describe cannot change the
/// schema a test reads.
fn describe_reply() -> FakeReply {
    FakeReply::Json(json!({
        "frame_id": Value::Null,
        "ok": true,
        "offered": {
            "games": ["made-up-game"],
            "themes": ["made-up-theme"],
            "langs": ["xx-XX"],
            "options": [
                { "name": "made_up_switch", "type": "bool", "games": ["made-up-game"] },
                { "name": "made_up_choice", "type": "choice", "choices": ["one", "two"],
                  "games": ["made-up-game"] }
            ],
            "wins": [
                {
                    "id": "made_up_win",
                    "family": "made_up_family",
                    "title": "Made up win",
                    "frames": 5,
                    "duration_ms": 800
                }
            ]
        },
        "events": [],
        "warnings": [],
    }))
}

fn run_local<F: std::future::Future<Output = ()>>(future: F) {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let local = LocalSet::new();
    local.block_on(&runtime, future);
}

struct Harness {
    _dir: tempfile::TempDir,
    launcher: Arc<FakeLauncherState>,
    client: McpClient,
    server: tokio::task::JoinHandle<Result<(), crate::McpError>>,
}

async fn harness(behavior: FakeBehavior, initial: Option<OfferedNames>) -> Harness {
    let dir = tempfile::tempdir().unwrap();
    let builder = FakeBuilder::new(vec![
        BuildStep::Ready(built_game(1, None)),
        BuildStep::Ready(built_game(1, None)),
    ]);
    let launcher = FakeLauncherState::new(behavior);
    let session = Rc::new(ManagedSession::new(
        Arc::clone(&builder) as _,
        FakeLauncher::new(Arc::clone(&launcher)),
        ManagedConfig {
            offered_path: dir.path().join("offered.json"),
            wait_limit: Duration::from_secs(2),
            response_timeout: Duration::from_secs(2),
        },
        initial,
    ));
    let (client_io, server_io) = tokio::io::duplex(64 * 1024);
    let server = tokio::task::spawn_local(serve_managed_transport(session, repo_root(), server_io));
    let client = McpClient::new(client_io);
    Harness {
        _dir: dir,
        launcher,
        client,
        server,
    }
}

fn commands_of(launcher: &FakeLauncherState, name: &str) -> Vec<Value> {
    launcher
        .seen_commands()
        .into_iter()
        .filter(|(_, cmd)| cmd["cmd"] == name)
        .map(|(_, cmd)| cmd)
        .collect()
}

#[test]
fn server_lists_tools_starts_a_game_and_quits() {
    run_local(async {
        let behavior = Arc::new(|id: usize, cmd: &Value| {
            if cmd["cmd"] == "describe" {
                describe_reply()
            } else {
                standard_reply(id, cmd)
            }
        });
        let mut harness = harness(behavior, Some(offered())).await;

        let init = harness.client.initialize().await;
        assert_eq!(init["result"]["serverInfo"]["name"], "oxysol-mcp");

        let list = harness.client.request("tools/list", None).await;
        let tools = list["result"]["tools"].as_array().unwrap();
        let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
        assert_eq!(
            names,
            vec![
                "capture_screenshot",
                "capture_win_strip",
                "get_logs",
                "get_screen",
                "get_sheet",
                "get_sheet_format",
                "get_state",
                "get_win_timeline",
                "list_names",
                "list_pieces",
                "new_game",
                "quit",
                "step"
            ]
        );
        let new_game = tools
            .iter()
            .find(|tool| tool["name"] == "new_game")
            .unwrap();
        let properties = &new_game["inputSchema"]["properties"];
        for (field, expected) in [
            ("game", "made-up-game"),
            ("theme", "made-up-theme"),
            ("lang", "xx-XX"),
        ] {
            assert!(
                properties[field].get("enum").is_none(),
                "{field} must not emit an enum: {new_game}"
            );
            assert_eq!(properties[field]["type"], json!(["string", "null"]));
            let description = properties[field]["description"]
                .as_str()
                .unwrap_or_default();
            assert!(
                description.contains(expected),
                "{field} description must suggest `{expected}`: {new_game}"
            );
        }
        assert_eq!(properties["options"]["additionalProperties"], true);
        let choice = &properties["options"]["properties"]["made_up_choice"];
        assert!(choice.get("enum").is_none(), "{choice}");
        assert!(
            choice["description"]
                .as_str()
                .unwrap_or_default()
                .contains("one, two"),
            "{choice}"
        );

        let started = harness
            .client
            .call_tool("new_game", json!({ "game": "klondike", "seed": 12345 }))
            .await;
        assert_eq!(started["result"]["isError"], false);
        assert_eq!(
            started["result"]["structuredContent"]["state"]["screen"],
            "board"
        );
        let started_text = started["result"]["content"][0]["text"].as_str().unwrap();
        assert!(!started_text.starts_with('{'), "{started_text}");
        assert!(started_text.contains("screen: board"), "{started_text}");
        assert!(started_text.contains("get_screen"), "{started_text}");

        let quit = harness.client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false);
        let quit_text = quit["result"]["content"][0]["text"].as_str().unwrap();
        assert!(!quit_text.starts_with('{'), "{quit_text}");
        assert!(quit_text.contains("screen: board"), "{quit_text}");
        assert!(quit_text.contains("events: quit"), "{quit_text}");
        assert!(!quit_text.contains("targets:"), "{quit_text}");
        harness.server.await.unwrap().unwrap();

        let starts = commands_of(&harness.launcher, "start");
        assert_eq!(starts.len(), 1);
        assert_eq!(starts[0]["game"], "klondike");
        assert_eq!(starts[0]["seed"], 12345);
        assert_eq!(starts[0]["include_text"], true);
        assert_eq!(starts[0]["include_state"], true);
        assert_eq!(commands_of(&harness.launcher, "quit").len(), 1);
    });
}

#[test]
fn server_maps_a_bridge_error_and_exits_on_end_of_input() {
    run_local(async {
        let behavior = Arc::new(|_id: usize, cmd: &Value| {
            if cmd["cmd"] == "describe" {
                return describe_reply();
            }
            FakeReply::Json(json!({
                "frame_id": Value::Null,
                "ok": false,
                "error": "unknown game `nope`",
                "events": [],
                "warnings": []
            }))
        });
        let mut harness = harness(behavior, None).await;
        harness.client.initialize().await;

        let bad_game = harness
            .client
            .call_tool("new_game", json!({ "game": "nope" }))
            .await;
        assert_eq!(bad_game["result"]["isError"], true);
        assert_eq!(
            bad_game["result"]["structuredContent"]["error"],
            "unknown game `nope`"
        );
        assert_eq!(
            bad_game["result"]["content"][0]["text"],
            "error: unknown game `nope`"
        );

        harness.client.close().await;
        harness.server.await.unwrap().unwrap();
    });
}

#[test]
fn server_steps_captures_a_screenshot_and_reads_the_logs() {
    run_local(async {
        let behavior = Arc::new(|_id: usize, cmd: &Value| match cmd["cmd"].as_str() {
            Some("describe") => describe_reply(),
            Some("snapshot") => {
                let path = cmd["png_path"].as_str().unwrap().to_owned();
                std::fs::write(&path, PNG_MAGIC).unwrap();
                FakeReply::Json(json!({
                    "frame_id": 3, "ok": true,
                    "state": { "screen": "board" },
                    "events": [],
                    "images": [{ "path": path, "format": "png", "width": 9, "height": 9 }],
                    "warnings": []
                }))
            }
            Some("key") => FakeReply::Json(json!({
                "frame_id": 1, "ok": true,
                "state": { "screen": "board" }, "events": [],
                "warnings": [{ "code": "RECT_CLIP_OR_OVERFLOW" }]
            })),
            Some("quit") => FakeReply::Json(json!({
                "frame_id": 4, "ok": true,
                "events": [{ "kind": "quit" }], "warnings": []
            })),
            Some("start") => FakeReply::Json(json!({
                "frame_id": 0, "ok": true,
                "state": { "screen": "board" }, "text_frame": "board",
                "events": [], "warnings": []
            })),
            _ => FakeReply::Json(json!({
                "frame_id": 2, "ok": true, "events": [], "warnings": []
            })),
        });
        let mut harness = harness(behavior, None).await;
        harness.client.initialize().await;
        let started = harness
            .client
            .call_tool("new_game", json!({ "game": "klondike", "seed": 12345 }))
            .await;
        assert_eq!(started["result"]["isError"], false, "{started}");

        let stepped = harness
            .client
            .call_tool(
                "step",
                json!({ "actions": [
                    { "kind": "key", "key": "s" },
                    { "kind": "tick", "ms": 100 }
                ], "include_text": true }),
            )
            .await;
        assert_eq!(stepped["result"]["isError"], false);
        assert_eq!(stepped["result"]["structuredContent"]["frame_id"], 2);
        assert_eq!(stepped["result"]["content"][0]["text"], "frame: 2");

        let empty = harness
            .client
            .call_tool("step", json!({ "actions": [] }))
            .await;
        assert_eq!(empty["result"]["isError"], true);
        assert_eq!(
            empty["result"]["structuredContent"]["error"],
            "step requires at least one action"
        );
        assert_eq!(
            empty["result"]["content"][0]["text"],
            "error: step requires at least one action"
        );

        let shot = harness
            .client
            .call_tool("capture_screenshot", json!({ "format": "png" }))
            .await;
        assert_eq!(shot["result"]["isError"], false);
        let content = shot["result"]["content"].as_array().unwrap();
        let shot_text = content[0]["text"].as_str().unwrap();
        assert!(!shot_text.starts_with('{'), "{shot_text}");
        assert!(shot_text.contains("images:"), "{shot_text}");
        let image = content.iter().find(|b| b["type"] == "image").unwrap();
        assert_eq!(image["mimeType"], "image/png");
        assert_eq!(
            &decode_base64(image["data"].as_str().unwrap())[..8],
            &PNG_MAGIC
        );
        let png_path = shot["result"]["structuredContent"]["images"][0]["path"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(png_path.ends_with(".png"));

        let logs = harness
            .client
            .call_tool("get_logs", json!({ "tail": 1, "warnings_only": true }))
            .await;
        let logs_text = logs["result"]["content"][0]["text"].as_str().unwrap();
        assert_eq!(
            logs_text,
            "frame: 1\nlogs: 1\nframe 1: warning: RECT_CLIP_OR_OVERFLOW"
        );
        let logs = logs["result"]["structuredContent"]["logs"]
            .as_array()
            .unwrap();
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0]["frame_id"], 1);
        assert!(!logs[0]["warnings"].as_array().unwrap().is_empty());

        let shot_folder = std::path::PathBuf::from(&png_path)
            .parent()
            .unwrap()
            .to_path_buf();
        assert!(
            shot_folder.exists(),
            "screenshot folder must exist while running"
        );

        let quit = harness.client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false);
        harness.server.await.unwrap().unwrap();
        assert!(
            !shot_folder.exists(),
            "screenshot folder must be removed after quit"
        );

        let keys = commands_of(&harness.launcher, "key");
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0]["key"], "s");
        assert_eq!(keys[0]["include_state"], false);
        assert_eq!(keys[0]["include_text"], false);
        let ticks = commands_of(&harness.launcher, "tick");
        assert_eq!(ticks.len(), 1);
        assert_eq!(ticks[0]["ms"], 100);
        assert_eq!(ticks[0]["include_state"], true);
        assert_eq!(ticks[0]["include_text"], true);
        assert_eq!(commands_of(&harness.launcher, "snapshot").len(), 1);
    });
}

#[test]
fn server_get_state_validates_and_returns_the_export_as_text() {
    run_local(async {
        let behavior = Arc::new(|_id: usize, cmd: &Value| match cmd["cmd"].as_str() {
            Some("describe") => describe_reply(),
            Some("export") => FakeReply::Json(json!({
                "frame_id": 7, "ok": true,
                "state": { "screen": "board" },
                "export": "EXPORT-TEXT",
                "events": [],
                "warnings": [{ "code": "RECT_CLIP_OR_OVERFLOW" }]
            })),
            Some("quit") => FakeReply::Json(json!({
                "frame_id": 7, "ok": true,
                "events": [{ "kind": "quit" }], "warnings": []
            })),
            Some("start") => FakeReply::Json(json!({
                "frame_id": 0, "ok": true,
                "state": { "screen": "board" }, "text_frame": "board",
                "events": [], "warnings": []
            })),
            _ => {
                FakeReply::Json(json!({ "frame_id": 7, "ok": true, "events": [], "warnings": [] }))
            }
        });
        let mut harness = harness(behavior, None).await;
        harness.client.initialize().await;
        let started = harness
            .client
            .call_tool("new_game", json!({ "game": "klondike", "seed": 12345 }))
            .await;
        assert_eq!(started["result"]["isError"], false, "{started}");

        for (arguments, expected_ok) in [
            (json!({ "view": "FULL", "format": "TOML" }), true),
            (json!({ "view": "bogus" }), false),
            (json!({ "format": "yaml" }), false),
            (json!({}), true),
        ] {
            let resp = harness.client.call_tool("get_state", arguments).await;
            if expected_ok {
                assert_eq!(resp["result"]["isError"], false, "{resp}");
                let content = resp["result"]["content"].as_array().unwrap();
                assert_eq!(content.len(), 1, "{resp}");
                assert_eq!(content[0]["type"], "text");
                assert_eq!(content[0]["text"], "EXPORT-TEXT");
                let structured = &resp["result"]["structuredContent"];
                assert_eq!(structured["frame_id"], 7);
                assert_eq!(structured["state"]["screen"], "board");
                assert_eq!(structured["warnings"].as_array().unwrap().len(), 1);
                assert!(structured.get("export").is_none(), "{structured}");
            } else {
                assert_eq!(resp["result"]["isError"], true, "{resp}");
            }
        }

        let quit = harness.client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false);
        harness.server.await.unwrap().unwrap();

        let exports = commands_of(&harness.launcher, "export");
        assert_eq!(
            exports.len(),
            2,
            "refused calls never reach the bridge: {exports:?}"
        );
        assert_eq!(exports[0]["view"], "full");
        assert_eq!(exports[0]["format"], "toml");
        assert!(exports[1].get("view").is_none(), "{}", exports[1]);
        assert!(exports[1].get("format").is_none(), "{}", exports[1]);
    });
}

#[test]
fn server_get_screen_returns_the_text_only_as_content() {
    run_local(async {
        let behavior = Arc::new(|_id: usize, cmd: &Value| match cmd["cmd"].as_str() {
            Some("describe") => describe_reply(),
            Some("snapshot") => FakeReply::Json(json!({
                "frame_id": 7,
                "ok": true,
                "state": { "screen": "board" },
                "text_frame": "SCREEN-TEXT",
                "events": [],
                "warnings": [{ "code": "RECT_CLIP_OR_OVERFLOW" }]
            })),
            Some("quit") => FakeReply::Json(json!({
                "frame_id": 7, "ok": true,
                "events": [{ "kind": "quit" }], "warnings": []
            })),
            Some("start") => FakeReply::Json(json!({
                "frame_id": 0, "ok": true,
                "state": { "screen": "board" }, "text_frame": "board",
                "events": [], "warnings": []
            })),
            _ => {
                FakeReply::Json(json!({ "frame_id": 7, "ok": true, "events": [], "warnings": [] }))
            }
        });
        let mut harness = harness(behavior, None).await;
        harness.client.initialize().await;
        let started = harness
            .client
            .call_tool("new_game", json!({ "game": "klondike", "seed": 12345 }))
            .await;
        assert_eq!(started["result"]["isError"], false, "{started}");

        let resp = harness.client.call_tool("get_screen", json!({})).await;
        assert_eq!(resp["result"]["isError"], false, "{resp}");
        let content = resp["result"]["content"].as_array().unwrap();
        assert_eq!(content.len(), 1, "{resp}");
        assert_eq!(content[0]["type"], "text");
        assert_eq!(content[0]["text"], "SCREEN-TEXT");
        let structured = &resp["result"]["structuredContent"];
        assert_eq!(structured["frame_id"], 7);
        assert_eq!(structured["state"]["screen"], "board");
        assert_eq!(structured["warnings"].as_array().unwrap().len(), 1);
        assert!(
            structured.get("text_frame").is_none(),
            "the text frame must not be in the structured result twice: {structured}"
        );

        let quit = harness.client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false);
        harness.server.await.unwrap().unwrap();

        let snapshots = commands_of(&harness.launcher, "snapshot");
        assert_eq!(snapshots.len(), 1, "{snapshots:?}");
        assert_eq!(snapshots[0]["include_text"], true);
        assert_eq!(snapshots[0]["include_state"], true);
        assert!(snapshots[0].get("png_path").is_none(), "{}", snapshots[0]);
        assert!(snapshots[0].get("json_path").is_none(), "{}", snapshots[0]);
    });
}

#[test]
fn server_step_stops_at_the_first_failed_action() {
    run_local(async {
        let behavior = Arc::new(|_id: usize, cmd: &Value| match cmd["cmd"].as_str() {
            Some("describe") => describe_reply(),
            Some("start") => FakeReply::Json(json!({
                "frame_id": 0, "ok": true,
                "state": { "screen": "board" }, "text_frame": "board",
                "events": [], "warnings": []
            })),
            Some("key") if cmd["key"] == "b" => FakeReply::Json(json!({
                "frame_id": 1,
                "ok": false,
                "error": "the move code `T2-` cannot be read",
                "events": [],
                "warnings": []
            })),
            Some("quit") => FakeReply::Json(json!({
                "frame_id": 2, "ok": true,
                "events": [{ "kind": "quit" }], "warnings": []
            })),
            _ => FakeReply::Json(json!({
                "frame_id": 1, "ok": true, "events": [], "warnings": []
            })),
        });
        let mut harness = harness(behavior, None).await;
        harness.client.initialize().await;
        harness
            .client
            .call_tool("new_game", json!({ "game": "klondike", "seed": 12345 }))
            .await;

        let failed = harness
            .client
            .call_tool(
                "step",
                json!({ "actions": [
                    { "kind": "key", "key": "a" },
                    { "kind": "key", "key": "b" },
                    { "kind": "key", "key": "c" }
                ] }),
            )
            .await;
        assert_eq!(failed["result"]["isError"], true, "{failed}");
        assert_eq!(
            failed["result"]["content"][0]["text"],
            "error: the move code `T2-` cannot be read\nfailed action index: 1\nframe: 1"
        );
        let failed = &failed["result"]["structuredContent"];
        assert_eq!(failed["ok"], false);
        assert_eq!(
            failed["failed_action_index"], 1,
            "the second action failed: {failed}"
        );
        assert_eq!(failed["error"], "the move code `T2-` cannot be read");

        let quit = harness.client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false);
        harness.server.await.unwrap().unwrap();
        let keys = commands_of(&harness.launcher, "key");
        assert_eq!(
            keys.len(),
            2,
            "the action after the refusal never ran: {keys:?}"
        );
    });
}

#[test]
fn tool_descriptions_state_the_limits_of_the_tools() {
    run_local(async {
        let behavior = Arc::new(|_id: usize, _cmd: &Value| describe_reply());
        let mut harness = harness(behavior, None).await;
        harness.client.initialize().await;

        let list = harness.client.request("tools/list", None).await;
        let tools = list["result"]["tools"].as_array().unwrap();
        let description_of = |name: &str| {
            tools
                .iter()
                .find(|tool| tool["name"] == name)
                .and_then(|tool| tool["description"].as_str())
                .unwrap_or_default()
                .to_owned()
        };
        assert!(description_of("step").contains("32"));
        assert!(description_of("get_logs").contains("200"));
        let get_state = description_of("get_state");
        assert!(get_state.contains("player") && get_state.contains("default"));
        assert!(get_state.contains("legal_moves") && get_state.contains("play action"));
        let step = description_of("step");
        assert!(step.contains("play") && step.contains("legal_moves"));
        assert!(step.contains("position it was listed for"));
        assert!(
            ["target", "from", "to", "state.targets"]
                .iter()
                .all(|word| step.contains(word))
        );
        assert!(description_of("capture_screenshot").contains("without advancing"));
        assert!(description_of("quit").contains("exits"));

        let quit = harness.client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false);
        harness.server.await.unwrap().unwrap();
    });
}

#[test]
fn serve_outcome_maps_join_error_to_a_task_error_and_clean_endings_to_ok() {
    use rmcp::service::QuitReason;

    use crate::transport::serve_outcome;

    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let local = LocalSet::new();

    local.block_on(&runtime, async move {
        let failed = tokio::task::spawn_local(async move { panic!("server task boom") })
            .await
            .unwrap_err();
        assert!(
            matches!(
                serve_outcome(Ok(QuitReason::JoinError(failed))),
                Err(crate::McpError::Task(_))
            ),
            "a JoinError quit reason must surface as McpError::Task"
        );
        assert!(serve_outcome(Ok(QuitReason::Closed)).is_ok());
        assert!(serve_outcome(Ok(QuitReason::Cancelled)).is_ok());
    });
}

#[test]
fn apply_offered_refuses_a_schema_without_the_property() {
    let mut schema = serde_json::Map::new();
    schema.insert(
        "properties".to_owned(),
        json!({ "game": { "type": ["string", "null"] } }),
    );
    let result = apply_offered(&mut schema, &offered());
    assert!(
        matches!(
            result,
            Err(crate::McpError::MissingSchemaProperty { ref field, .. }) if field == "theme"
        ),
        "a schema without a theme property must refuse: {result:?}"
    );
}

fn decode_base64(text: &str) -> Vec<u8> {
    fn value(byte: u8) -> u32 {
        match byte {
            b'A'..=b'Z' => u32::from(byte - b'A'),
            b'a'..=b'z' => u32::from(byte - b'a' + 26),
            b'0'..=b'9' => u32::from(byte - b'0' + 52),
            b'+' => 62,
            b'/' => 63,
            _ => 0,
        }
    }
    let mut out = Vec::new();
    let bytes: Vec<u8> = text.bytes().filter(|b| *b != b'=').collect();
    for chunk in bytes.chunks(4) {
        let mut acc: u32 = 0;
        for (index, byte) in chunk.iter().enumerate() {
            acc |= value(*byte) << (18 - 6 * index);
        }
        out.push((acc >> 16) as u8);
        if chunk.len() > 2 {
            out.push((acc >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(acc as u8);
        }
    }
    out
}

#[test]
fn new_game_forwards_date_sound_and_colors_only_when_set() {
    let plain: NewGameArgs = serde_json::from_value(json!({})).unwrap();
    let dated: NewGameArgs = serde_json::from_value(json!({
        "date": "no-such-day", "sound": true, "colors": "no-such-colors",
    }))
    .unwrap();

    let commands = [plain, dated].map(NewGameArgs::into_bridge_command);

    assert_eq!(
        commands,
        [
            json!({ "cmd": "start", "include_text": true, "include_state": true }),
            json!({
                "cmd": "start", "include_text": true, "include_state": true,
                "date": "no-such-day", "sound": true, "colors": "no-such-colors",
            }),
        ]
    );
}

#[test]
fn a_mouse_step_forwards_the_drag_end_and_the_button_to_the_bridge() {
    let action: StepAction = serde_json::from_value(json!({
        "kind": "mouse", "action": "drag", "x": 1, "y": 2, "to_x": 3, "to_y": 4,
    }))
    .unwrap();
    assert_eq!(
        action.into_bridge_command(false, false),
        json!({
            "cmd": "mouse", "action": "drag", "x": 1, "y": 2, "to_x": 3, "to_y": 4,
            "include_state": false, "include_text": false,
        })
    );
    let action: StepAction = serde_json::from_value(json!({
        "kind": "mouse", "action": "down", "x": 1, "y": 2, "button": "right",
    }))
    .unwrap();
    assert_eq!(action.into_bridge_command(false, false)["button"], "right");
}

#[test]
fn a_mouse_step_forwards_the_names_of_its_targets_to_the_bridge() {
    let clicked: StepAction = serde_json::from_value(json!({
        "kind": "mouse", "action": "click", "target": "T3",
    }))
    .unwrap();
    let dragged: StepAction = serde_json::from_value(json!({
        "kind": "mouse", "action": "drag", "from": "KH", "to": "T7",
    }))
    .unwrap();

    let commands = [clicked, dragged].map(|action| action.into_bridge_command(false, false));

    assert_eq!(
        commands,
        [
            json!({
                "cmd": "mouse", "action": "click", "target": "T3",
                "include_state": false, "include_text": false,
            }),
            json!({
                "cmd": "mouse", "action": "drag", "from": "KH", "to": "T7",
                "include_state": false, "include_text": false,
            }),
        ]
    );
}

#[test]
fn capture_screenshot_forwards_pointer_only_when_set() {
    let default_args: crate::tools::CaptureScreenshotArgs =
        serde_json::from_value(json!({})).unwrap();
    let marked_args: crate::tools::CaptureScreenshotArgs =
        serde_json::from_value(json!({ "pointer": true })).unwrap();

    let unmarked = default_args.into_bridge_command("a.png".to_owned());
    let marked = marked_args.into_bridge_command("b.png".to_owned());

    assert!(unmarked.get("pointer").is_none());
    assert_eq!(marked["pointer"], true);
}

#[test]
fn new_game_and_step_forward_reduced_motion_and_win_actions() {
    let args: NewGameArgs = serde_json::from_value(json!({ "reduced_motion": true })).unwrap();
    let start_cmd = args.into_bridge_command();
    assert_eq!(start_cmd["reduced_motion"], true);

    let default_args: NewGameArgs = serde_json::from_value(json!({})).unwrap();
    assert!(
        default_args
            .into_bridge_command()
            .get("reduced_motion")
            .is_none()
    );

    let win_action: StepAction =
        serde_json::from_value(json!({ "kind": "win", "id": "made_up_win" })).unwrap();
    assert_eq!(
        win_action.into_bridge_command(true, false),
        json!({
            "cmd": "win",
            "id": "made_up_win",
            "include_state": true,
            "include_text": false,
        })
    );
}

#[test]
fn list_names_works_before_new_game_filters_by_kind_and_refuses_unknown_kind() {
    run_local(async {
        let behavior = Arc::new(|id: usize, cmd: &Value| {
            if cmd["cmd"] == "describe" {
                describe_reply()
            } else {
                standard_reply(id, cmd)
            }
        });
        let mut harness = harness(behavior, Some(offered())).await;
        harness.client.initialize().await;

        let all = harness.client.call_tool("list_names", json!({})).await;
        assert_eq!(all["result"]["isError"], false, "{all}");
        let sc = &all["result"]["structuredContent"];
        assert_eq!(sc["games"], json!(["made-up-game"]));
        assert_eq!(sc["themes"], json!(["made-up-theme"]));
        assert_eq!(sc["langs"], json!(["xx-XX"]));
        assert_eq!(sc["wins"][0]["id"], "made_up_win");
        assert!(commands_of(&harness.launcher, "start").is_empty());

        let only_wins = harness
            .client
            .call_tool("list_names", json!({ "kind": "wins" }))
            .await;
        assert_eq!(only_wins["result"]["isError"], false, "{only_wins}");
        let wins_sc = &only_wins["result"]["structuredContent"];
        assert_eq!(wins_sc["wins"][0]["id"], "made_up_win");
        assert!(wins_sc.get("games").is_none());
        let wins_text = only_wins["result"]["content"][0]["text"].as_str().unwrap();
        assert!(wins_text.contains("made_up_win"), "{wins_text}");

        let bad_kind = harness
            .client
            .call_tool("list_names", json!({ "kind": "colors" }))
            .await;
        assert_eq!(bad_kind["result"]["isError"], true, "{bad_kind}");
        let err = bad_kind["result"]["structuredContent"]["error"]
            .as_str()
            .unwrap();
        assert!(
            err.contains("unknown kind `colors`") && err.contains("wins"),
            "{err}"
        );

        harness.client.call_tool("quit", json!({})).await;
        harness.server.await.unwrap().unwrap();
    });
}

#[test]
fn list_names_reports_while_building_without_cached_offered() {
    run_local(async {
        let dir = tempfile::tempdir().unwrap();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let builder = FakeBuilder::new(vec![BuildStep::WaitThen(
            release_rx,
            Box::new(BuildStep::Ready(built_game(1, None))),
        )]);
        let launcher = FakeLauncherState::new(Arc::new(standard_reply));
        let session = Rc::new(ManagedSession::new(
            Arc::clone(&builder) as _,
            FakeLauncher::new(Arc::clone(&launcher)),
            ManagedConfig {
                offered_path: dir.path().join("offered.json"),
                wait_limit: Duration::from_secs(2),
                response_timeout: Duration::from_secs(2),
            },
            None,
        ));
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server =
            tokio::task::spawn_local(serve_managed_transport(session, repo_root(), server_io));
        let mut client = McpClient::new(client_io);
        client.initialize().await;

        let waiting = client.call_tool("list_names", json!({})).await;
        assert_eq!(waiting["result"]["isError"], true, "{waiting}");
        let err = waiting["result"]["structuredContent"]["error"]
            .as_str()
            .unwrap();
        assert!(
            err.contains("the game is being built"),
            "unexpected message: {err}"
        );

        release_tx.send(()).unwrap();
        client.call_tool("quit", json!({})).await;
        server.await.unwrap().unwrap();
    });
}

#[test]
fn old_offered_json_without_wins_still_loads_with_empty_wins() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("offered.json");
    std::fs::write(
        &path,
        r#"{
            "games": ["menu", "klondike_one"],
            "themes": ["dark"],
            "langs": ["en-US"],
            "options": [{ "name": "golf_wrap", "type": "bool", "games": ["golf"] }]
        }"#,
    )
    .unwrap();
    let loaded = crate::offered::read_offered(&path)
        .unwrap()
        .expect("old offered.json loads");
    assert_eq!(loaded.games, vec!["menu", "klondike_one"]);
    assert!(loaded.wins.is_empty());
}

#[test]
fn step_win_passes_unknown_id_refusal_unchanged() {
    run_local(async {
        let behavior = Arc::new(|id: usize, cmd: &Value| {
            if cmd["cmd"] == "describe" {
                describe_reply()
            } else if cmd["cmd"] == "win" {
                FakeReply::Json(json!({
                    "frame_id": 0,
                    "ok": false,
                    "error": "unknown win `nope`; valid wins are: made_up_win",
                    "events": [],
                    "warnings": [],
                }))
            } else {
                standard_reply(id, cmd)
            }
        });
        let mut harness = harness(behavior, Some(offered())).await;
        harness.client.initialize().await;
        harness.client.call_tool("new_game", json!({})).await;

        let refused = harness
            .client
            .call_tool(
                "step",
                json!({ "actions": [{ "kind": "win", "id": "nope" }] }),
            )
            .await;
        assert_eq!(refused["result"]["isError"], true, "{refused}");
        assert_eq!(
            refused["result"]["structuredContent"]["error"],
            "unknown win `nope`; valid wins are: made_up_win"
        );
        assert_eq!(
            refused["result"]["structuredContent"]["failed_action_index"],
            0
        );

        harness.client.call_tool("quit", json!({})).await;
        harness.server.await.unwrap().unwrap();
    });
}

#[test]
fn capture_win_strip_forwards_command_and_refusals_unchanged() {
    let args: crate::tools::CaptureWinStripArgs =
        serde_json::from_value(json!({ "id": "made_up_win", "frames": 4 })).unwrap();
    assert_eq!(
        args.into_bridge_command("s.svg".to_owned(), "s.png".to_owned()),
        json!({
            "cmd": "win_strip",
            "id": "made_up_win",
            "frames": 4,
            "svg_path": "s.svg",
            "png_path": "s.png",
        })
    );

    run_local(async {
        let behavior = Arc::new(|id: usize, cmd: &Value| {
            if cmd["cmd"] == "describe" {
                describe_reply()
            } else if cmd["cmd"] == "win_strip" {
                FakeReply::Json(json!({
                    "frame_id": 0,
                    "ok": false,
                    "error": "invalid frame count `3`; valid counts are: 4, 8, 16",
                    "events": [],
                    "warnings": [],
                }))
            } else {
                standard_reply(id, cmd)
            }
        });
        let mut harness = harness(behavior, Some(offered())).await;
        harness.client.initialize().await;
        harness.client.call_tool("new_game", json!({})).await;

        let refused = harness
            .client
            .call_tool(
                "capture_win_strip",
                json!({ "id": "made_up_win", "frames": 3 }),
            )
            .await;
        assert_eq!(refused["result"]["isError"], true, "{refused}");
        assert_eq!(
            refused["result"]["structuredContent"]["error"],
            "invalid frame count `3`; valid counts are: 4, 8, 16"
        );

        harness.client.call_tool("quit", json!({})).await;
        harness.server.await.unwrap().unwrap();
    });
}
