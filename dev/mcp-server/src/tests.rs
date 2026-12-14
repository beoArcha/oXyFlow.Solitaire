use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::runtime::Builder;
use tokio::task::LocalSet;

use crate::offered::{OfferedNames, OfferedOption, OfferedValues, apply_offered};
use crate::transport::serve_transport;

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
    }
}

#[test]
fn server_handles_initialize_list_new_game_and_quit_via_injected_handler() {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let local = LocalSet::new();
    let seen = Rc::new(RefCell::new(Vec::<Value>::new()));
    let seen_clone = Rc::clone(&seen);

    local.block_on(&runtime, async move {
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task = tokio::task::spawn_local(async move {
            serve_transport(
                move |cmd: Value| {
                    seen_clone.borrow_mut().push(cmd.clone());
                    let is_quit = cmd.get("cmd").and_then(Value::as_str) == Some("quit");
                    if is_quit {
                        json!({
                            "frame_id": 0,
                            "ok": true,
                            "events": [{ "kind": "quit" }],
                            "warnings": []
                        })
                    } else {
                        json!({
                            "frame_id": 0,
                            "ok": true,
                            "state": { "screen": "board" },
                            "text_frame": "board text",
                            "events": [],
                            "warnings": []
                        })
                    }
                },
                offered(),
                server_io,
            )
            .await
        });

        let (read_half, mut write_half) = tokio::io::split(client_io);
        let mut reader = BufReader::new(read_half);

        let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"test","version":"0.1"}}}"#;
        write_half.write_all(init.as_bytes()).await.unwrap();
        write_half.write_all(b"\n").await.unwrap();
        write_half.flush().await.unwrap();

        let mut line = String::new();
        reader.read_line(&mut line).await.unwrap();
        let init_resp: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(init_resp["result"]["serverInfo"]["name"], "oxysol-mcp");

        let initialized = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        write_half.write_all(initialized.as_bytes()).await.unwrap();
        write_half.write_all(b"\n").await.unwrap();

        let list = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
        write_half.write_all(list.as_bytes()).await.unwrap();
        write_half.write_all(b"\n").await.unwrap();
        write_half.flush().await.unwrap();

        line.clear();
        reader.read_line(&mut line).await.unwrap();
        let list_resp: Value = serde_json::from_str(&line).unwrap();
        let tools = list_resp["result"]["tools"].as_array().unwrap();
        let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
        assert_eq!(
            names,
            vec![
                "capture_screenshot",
                "get_logs",
                "get_screen",
                "get_state",
                "new_game",
                "quit",
                "step"
            ]
        );
        let new_game_tool = tools
            .iter()
            .find(|tool| tool["name"] == "new_game")
            .unwrap();
        let properties = &new_game_tool["inputSchema"]["properties"];
        for (field, expected) in [
            ("game", "made-up-game"),
            ("theme", "made-up-theme"),
            ("lang", "xx-XX"),
        ] {
            assert!(
                properties[field].get("enum").is_none(),
                "{field} must not emit an enum: {new_game_tool}"
            );
            assert_eq!(properties[field]["type"], json!(["string", "null"]));
            let description = properties[field]["description"]
                .as_str()
                .unwrap_or_default();
            assert!(
                description.contains(expected),
                "{field} description must suggest `{expected}`: {new_game_tool}"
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

        let new_game = r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"new_game","arguments":{"game":"klondike","seed":12345}}}"#;
        write_half.write_all(new_game.as_bytes()).await.unwrap();
        write_half.write_all(b"\n").await.unwrap();
        write_half.flush().await.unwrap();

        line.clear();
        reader.read_line(&mut line).await.unwrap();
        let game_resp: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(game_resp["result"]["isError"], false);
        assert_eq!(
            game_resp["result"]["structuredContent"]["state"]["screen"],
            "board"
        );

        let quit = r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"quit","arguments":{}}}"#;
        write_half.write_all(quit.as_bytes()).await.unwrap();
        write_half.write_all(b"\n").await.unwrap();
        write_half.flush().await.unwrap();

        line.clear();
        reader.read_line(&mut line).await.unwrap();
        let quit_resp: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(quit_resp["result"]["isError"], false);

        server_task.await.unwrap().unwrap();
    });

    let commands = seen.borrow();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0]["cmd"], "start");
    assert_eq!(commands[0]["game"], "klondike");
    assert_eq!(commands[0]["seed"], 12345);
    assert_eq!(commands[0]["include_text"], true);
    assert_eq!(commands[0]["include_state"], true);
    assert_eq!(commands[1]["cmd"], "quit");
}

#[test]
fn server_maps_bridge_error_to_is_error_and_exits_on_eof() {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let local = LocalSet::new();

    local.block_on(&runtime, async move {
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task = tokio::task::spawn_local(async move {
            serve_transport(
                move |_cmd: Value| {
                    json!({
                        "frame_id": null,
                        "ok": false,
                        "error": "unknown game `nope`",
                        "events": [],
                        "warnings": []
                    })
                },
                offered(),
                server_io,
            )
            .await
        });

        let (read_half, mut write_half) = tokio::io::split(client_io);
        let mut reader = BufReader::new(read_half);

        let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"test","version":"0.1"}}}"#;
        write_half.write_all(init.as_bytes()).await.unwrap();
        write_half.write_all(b"\n").await.unwrap();
        write_half.flush().await.unwrap();

        let mut line = String::new();
        reader.read_line(&mut line).await.unwrap();

        let initialized = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        write_half.write_all(initialized.as_bytes()).await.unwrap();
        write_half.write_all(b"\n").await.unwrap();

        let bad_game = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"new_game","arguments":{"game":"nope"}}}"#;
        write_half.write_all(bad_game.as_bytes()).await.unwrap();
        write_half.write_all(b"\n").await.unwrap();
        write_half.flush().await.unwrap();

        line.clear();
        reader.read_line(&mut line).await.unwrap();
        let resp: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(resp["result"]["isError"], true);
        assert_eq!(
            resp["result"]["structuredContent"]["error"],
            "unknown game `nope`"
        );

        write_half.shutdown().await.unwrap();
        drop(reader);
        server_task.await.unwrap().unwrap();
    });
}

#[test]
fn server_step_capture_and_get_logs_via_injected_handler() {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let local = LocalSet::new();
    let seen = Rc::new(RefCell::new(Vec::<Value>::new()));
    let seen_clone = Rc::clone(&seen);
    let png_magic: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

    local.block_on(&runtime, async move {
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task = tokio::task::spawn_local(async move {
            serve_transport(
                move |cmd: Value| {
                    seen_clone.borrow_mut().push(cmd.clone());
                    match cmd.get("cmd").and_then(Value::as_str) {
                        Some("snapshot") => {
                            let path = cmd["png_path"].as_str().unwrap().to_owned();
                            std::fs::write(&path, png_magic).unwrap();
                            json!({
                                "frame_id": 3, "ok": true,
                                "state": { "screen": "board" },
                                "events": [],
                                "images": [{ "path": path, "format": "png", "width": 9, "height": 9 }],
                                "warnings": []
                            })
                        }
                        Some("key") => json!({
                            "frame_id": 1, "ok": true,
                            "state": { "screen": "board" }, "events": [],
                            "warnings": [{ "code": "RECT_CLIP_OR_OVERFLOW" }]
                        }),
                        Some("quit") => json!({
                            "frame_id": 4, "ok": true,
                            "events": [{ "kind": "quit" }], "warnings": []
                        }),
                        _ => json!({
                            "frame_id": 2, "ok": true, "events": [], "warnings": []
                        }),
                    }
                },
                offered(),
                server_io,
            )
            .await
        });

        let (read_half, mut write_half) = tokio::io::split(client_io);
        let mut reader = BufReader::new(read_half);
        let mut line = String::new();
        write_half
            .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-03-26\",\"capabilities\":{},\"clientInfo\":{\"name\":\"test\",\"version\":\"0.1\"}}}\n")
            .await
            .unwrap();
        reader.read_line(&mut line).await.unwrap();
        write_half
            .write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n")
            .await
            .unwrap();

        write_half
            .write_all(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"step","arguments":{"actions":[{"kind":"key","key":"s"},{"kind":"tick","ms":100}],"include_text":true}}}"#.as_bytes())
            .await
            .unwrap();
        write_half.write_all(b"\n").await.unwrap();
        write_half.flush().await.unwrap();
        line.clear();
        reader.read_line(&mut line).await.unwrap();
        let step_resp: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(step_resp["result"]["isError"], false);
        assert_eq!(step_resp["result"]["structuredContent"]["frame_id"], 2);

        write_half
            .write_all(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"step","arguments":{"actions":[]}}}"#.as_bytes())
            .await
            .unwrap();
        write_half.write_all(b"\n").await.unwrap();
        write_half.flush().await.unwrap();
        line.clear();
        reader.read_line(&mut line).await.unwrap();
        let empty_resp: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(empty_resp["result"]["isError"], true);

        write_half
            .write_all(r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"capture_screenshot","arguments":{"format":"png"}}}"#.as_bytes())
            .await
            .unwrap();
        write_half.write_all(b"\n").await.unwrap();
        write_half.flush().await.unwrap();
        line.clear();
        reader.read_line(&mut line).await.unwrap();
        let shot_resp: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(shot_resp["result"]["isError"], false);
        let content = shot_resp["result"]["content"].as_array().unwrap();
        let image = content.iter().find(|b| b["type"] == "image").unwrap();
        assert_eq!(image["mimeType"], "image/png");
        let decoded = decode_base64(image["data"].as_str().unwrap());
        assert_eq!(&decoded[..8], &png_magic);
        assert!(
            shot_resp["result"]["structuredContent"]["images"][0]["path"]
                .as_str()
                .is_some_and(|p| p.ends_with(".png"))
        );

        write_half
            .write_all(r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"get_logs","arguments":{"tail":1,"warnings_only":true}}}"#.as_bytes())
            .await
            .unwrap();
        write_half.write_all(b"\n").await.unwrap();
        write_half.flush().await.unwrap();
        line.clear();
        reader.read_line(&mut line).await.unwrap();
        let logs_resp: Value = serde_json::from_str(&line).unwrap();
        let logs = logs_resp["result"]["structuredContent"]["logs"].as_array().unwrap();
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0]["frame_id"], 1);
        assert!(!logs[0]["warnings"].as_array().unwrap().is_empty());

        let shot_folder = std::path::PathBuf::from(
            shot_resp["result"]["structuredContent"]["images"][0]["path"]
                .as_str()
                .unwrap(),
        )
        .parent()
        .unwrap()
        .to_path_buf();
        assert!(shot_folder.exists(), "screenshot folder must exist while running");

        write_half
            .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":6,\"method\":\"tools/call\",\"params\":{\"name\":\"quit\",\"arguments\":{}}}\n")
            .await
            .unwrap();
        write_half.flush().await.unwrap();
        line.clear();
        reader.read_line(&mut line).await.unwrap();
        server_task.await.unwrap().unwrap();
        assert!(
            !shot_folder.exists(),
            "screenshot folder must be removed after quit"
        );
    });

    let commands = seen.borrow();
    assert_eq!(commands.len(), 4);
    assert_eq!(commands[0]["cmd"], "key");
    assert_eq!(commands[0]["key"], "s");
    assert_eq!(commands[0]["include_state"], false);
    assert_eq!(commands[0]["include_text"], false);
    assert_eq!(commands[1]["cmd"], "tick");
    assert_eq!(commands[1]["ms"], 100);
    assert_eq!(commands[1]["include_state"], true);
    assert_eq!(commands[1]["include_text"], true);
    assert_eq!(commands[2]["cmd"], "snapshot");
    assert_eq!(commands[3]["cmd"], "quit");
}

#[test]
fn server_get_state_maps_validates_and_returns_the_export_as_text() {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let local = LocalSet::new();
    let seen = Rc::new(RefCell::new(Vec::<Value>::new()));
    let seen_clone = Rc::clone(&seen);

    local.block_on(&runtime, async move {
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task = tokio::task::spawn_local(async move {
            serve_transport(
                move |cmd: Value| {
                    seen_clone.borrow_mut().push(cmd.clone());
                    match cmd.get("cmd").and_then(Value::as_str) {
                        Some("export") => json!({
                            "frame_id": 7, "ok": true,
                            "state": { "screen": "board" },
                            "export": "EXPORT-TEXT",
                            "events": [],
                            "warnings": [{ "code": "RECT_CLIP_OR_OVERFLOW" }]
                        }),
                        Some("quit") => json!({
                            "frame_id": 7, "ok": true,
                            "events": [{ "kind": "quit" }], "warnings": []
                        }),
                        _ => json!({ "frame_id": 7, "ok": true, "events": [], "warnings": [] }),
                    }
                },
                offered(),
                server_io,
            )
            .await
        });

        let (read_half, mut write_half) = tokio::io::split(client_io);
        let mut reader = BufReader::new(read_half);
        let mut line = String::new();
        write_half
            .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-03-26\",\"capabilities\":{},\"clientInfo\":{\"name\":\"test\",\"version\":\"0.1\"}}}\n")
            .await
            .unwrap();
        reader.read_line(&mut line).await.unwrap();
        write_half
            .write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n")
            .await
            .unwrap();

        let call = |id: u64, arguments: &str| {
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"tools/call\",\"params\":{{\"name\":\"get_state\",\"arguments\":{arguments}}}}}"
            )
        };
        for (id, arguments) in [
            (2_u64, r#"{"view":"FULL","format":"TOML"}"#),
            (3, r#"{"view":"bogus"}"#),
            (4, r#"{"format":"yaml"}"#),
            (5, "{}"),
        ] {
            write_half
                .write_all(call(id, arguments).as_bytes())
                .await
                .unwrap();
            write_half.write_all(b"\n").await.unwrap();
            write_half.flush().await.unwrap();
            line.clear();
            reader.read_line(&mut line).await.unwrap();
            let resp: Value = serde_json::from_str(&line).unwrap();
            match id {
                2 | 5 => {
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
                }
                3 => {
                    assert_eq!(resp["result"]["isError"], true, "{resp}");
                    let error = resp["result"]["structuredContent"]["error"]
                        .as_str()
                        .unwrap_or_default();
                    assert!(error.contains("\"bogus\""), "{error}");
                }
                _ => {
                    assert_eq!(resp["result"]["isError"], true, "{resp}");
                    let error = resp["result"]["structuredContent"]["error"]
                        .as_str()
                        .unwrap_or_default();
                    assert!(error.contains("\"yaml\""), "{error}");
                }
            }
        }

        write_half
            .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":6,\"method\":\"tools/call\",\"params\":{\"name\":\"quit\",\"arguments\":{}}}\n")
            .await
            .unwrap();
        write_half.flush().await.unwrap();
        line.clear();
        reader.read_line(&mut line).await.unwrap();
        server_task.await.unwrap().unwrap();
    });

    let commands = seen.borrow();
    assert_eq!(
        commands.len(),
        3,
        "refused calls never reach the bridge: {commands:?}"
    );
    assert_eq!(commands[0]["cmd"], "export");
    assert_eq!(commands[0]["view"], "full");
    assert_eq!(commands[0]["format"], "toml");
    assert_eq!(commands[1]["cmd"], "export");
    assert!(commands[1].get("view").is_none(), "{}", commands[1]);
    assert!(commands[1].get("format").is_none(), "{}", commands[1]);
    assert_eq!(commands[2]["cmd"], "quit");
}

#[test]
fn server_get_screen_sends_snapshot_and_returns_the_text_only_as_content() {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let local = LocalSet::new();
    let seen = Rc::new(RefCell::new(Vec::<Value>::new()));
    let seen_clone = Rc::clone(&seen);

    local.block_on(&runtime, async move {
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task = tokio::task::spawn_local(async move {
            serve_transport(
                move |cmd: Value| {
                    seen_clone.borrow_mut().push(cmd.clone());
                    match cmd.get("cmd").and_then(Value::as_str) {
                        Some("snapshot") => json!({
                            "frame_id": 7,
                            "ok": true,
                            "state": { "screen": "board" },
                            "text_frame": "SCREEN-TEXT",
                            "events": [],
                            "warnings": [{ "code": "RECT_CLIP_OR_OVERFLOW" }]
                        }),
                        Some("quit") => json!({
                            "frame_id": 7, "ok": true,
                            "events": [{ "kind": "quit" }], "warnings": []
                        }),
                        _ => json!({ "frame_id": 7, "ok": true, "events": [], "warnings": [] }),
                    }
                },
                offered(),
                server_io,
            )
            .await
        });

        let (read_half, mut write_half) = tokio::io::split(client_io);
        let mut reader = BufReader::new(read_half);
        let mut line = String::new();
        write_half
            .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-03-26\",\"capabilities\":{},\"clientInfo\":{\"name\":\"test\",\"version\":\"0.1\"}}}\n")
            .await
            .unwrap();
        write_half.flush().await.unwrap();
        reader.read_line(&mut line).await.unwrap();
        write_half
            .write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n")
            .await
            .unwrap();
        write_half
            .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"get_screen\",\"arguments\":{}}}\n")
            .await
            .unwrap();
        write_half.flush().await.unwrap();
        line.clear();
        reader.read_line(&mut line).await.unwrap();
        let resp: Value = serde_json::from_str(&line).unwrap();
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

        write_half
            .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{\"name\":\"quit\",\"arguments\":{}}}\n")
            .await
            .unwrap();
        write_half.flush().await.unwrap();
        line.clear();
        reader.read_line(&mut line).await.unwrap();
        server_task.await.unwrap().unwrap();
    });

    let commands = seen.borrow();
    assert_eq!(commands.len(), 2, "{commands:?}");
    assert_eq!(commands[0]["cmd"], "snapshot");
    assert_eq!(commands[0]["include_text"], true);
    assert_eq!(commands[0]["include_state"], true);
    assert!(commands[0].get("png_path").is_none(), "{}", commands[0]);
    assert!(commands[0].get("json_path").is_none(), "{}", commands[0]);
    assert_eq!(commands[1]["cmd"], "quit");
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
