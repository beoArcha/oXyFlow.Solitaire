use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::runtime::Builder;
use tokio::task::LocalSet;

use crate::server::serve_transport;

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
        assert_eq!(names, vec!["new_game", "quit"]);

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
