//! Unit tests for background builds, waiting limits, `build` revision, and `offered.json` caching.

use std::rc::Rc;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::runtime::Builder;
use tokio::task::LocalSet;

use crate::managed::{ManagedConfig, ManagedSession};
use crate::test_support::{
    BuildStep, FakeBuilder, FakeLauncher, FakeLauncherState, McpClient, built_game, repo_root,
    standard_reply,
};
use crate::transport::{load_initial_offered, serve_managed_transport};

fn run_local<F: std::future::Future<Output = ()>>(future: F) {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let local = LocalSet::new();
    local.block_on(&runtime, future);
}

#[test]
fn initialize_ping_tools_list_and_get_logs_answer_while_initial_build_runs() {
    run_local(async {
        let dir = tempfile::tempdir().unwrap();
        let (release_tx, release_rx) = mpsc::channel();
        let builder = FakeBuilder::new(vec![BuildStep::WaitThen(
            release_rx,
            Box::new(BuildStep::Ready(built_game(1, Some(("abc1234", false))))),
        )]);
        let launcher_state = FakeLauncherState::new(Arc::new(standard_reply));
        let session = Rc::new(ManagedSession::new(
            Arc::clone(&builder) as _,
            FakeLauncher::new(Arc::clone(&launcher_state)),
            ManagedConfig {
                offered_path: dir.path().join("offered.json"),
                wait_limit: Duration::from_millis(500),
                response_timeout: Duration::from_secs(2),
            },
            None,
        ));
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task =
            tokio::task::spawn_local(serve_managed_transport(session, repo_root(), server_io));
        let mut client = McpClient::new(client_io);

        let init = client.initialize().await;
        assert_eq!(init["result"]["serverInfo"]["name"], "oxysol-mcp");

        let list = client.request("tools/list", None).await;
        let tools = list["result"]["tools"].as_array().unwrap();
        let new_game = tools.iter().find(|t| t["name"] == "new_game").unwrap();
        let props = &new_game["inputSchema"]["properties"];
        assert!(props["game"].get("enum").is_none());
        assert!(
            !props["game"]["description"]
                .as_str()
                .unwrap()
                .contains("Known from the last build")
        );

        let logs = client.call_tool("get_logs", json!({})).await;
        assert_eq!(logs["result"]["isError"], false);

        let wait_id = client.send_call_tool("new_game", json!({})).await;
        let ping_id = client.send_request("ping", None).await;
        let ping_resp = client.recv_id(ping_id).await;
        assert!(ping_resp.get("result").is_some(), "{ping_resp}");
        assert!(
            !client.has_received(wait_id),
            "ping must be answered before the wait for the build ends"
        );

        let wait_resp = client.recv_id(wait_id).await;
        assert_eq!(wait_resp["result"]["isError"], true);
        let err = wait_resp["result"]["structuredContent"]["error"]
            .as_str()
            .unwrap();
        assert!(
            err.contains("the game is being built (")
                && err.contains("s so far); call this tool again"),
            "unexpected wait error: {err}"
        );

        release_tx.send(()).unwrap();
        let quit = client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false);
        server_task.await.unwrap().unwrap();
        assert_eq!(launcher_state.live(), 0);
    });
}

#[test]
fn failed_build_reports_compiler_lines_and_next_new_game_rebuilds() {
    run_local(async {
        let dir = tempfile::tempdir().unwrap();
        let builder = FakeBuilder::new(vec![
            BuildStep::Failed("error[E0425]: cannot find value `oops`".to_owned()),
            BuildStep::Failed("error[E0425]: still broken".to_owned()),
            BuildStep::Ready(built_game(2, None)),
        ]);
        let launcher_state = FakeLauncherState::new(Arc::new(standard_reply));
        let session = Rc::new(ManagedSession::new(
            Arc::clone(&builder) as _,
            FakeLauncher::new(Arc::clone(&launcher_state)),
            ManagedConfig {
                offered_path: dir.path().join("offered.json"),
                wait_limit: Duration::from_secs(2),
                response_timeout: Duration::from_secs(2),
            },
            None,
        ));
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task =
            tokio::task::spawn_local(serve_managed_transport(session, repo_root(), server_io));
        let mut client = McpClient::new(client_io);
        client.initialize().await;

        let first = client.call_tool("new_game", json!({})).await;
        assert_eq!(first["result"]["isError"], true);
        let msg = first["result"]["structuredContent"]["error"]
            .as_str()
            .unwrap();
        assert!(msg.contains("still broken"), "{msg}");

        let second = client.call_tool("new_game", json!({})).await;
        assert_eq!(second["result"]["isError"], false, "{second}");
        assert_eq!(second["result"]["structuredContent"]["build"], Value::Null);
        assert!(builder.started_count() >= 3);

        client.call_tool("quit", json!({})).await;
        server_task.await.unwrap().unwrap();
        assert_eq!(launcher_state.live(), 0);
    });
}

#[test]
fn first_build_runs_describe_before_any_new_game_and_updates_tools_list_and_file() {
    run_local(async {
        let dir = tempfile::tempdir().unwrap();
        let offered_path = dir.path().join("offered.json");
        let builder = FakeBuilder::new(vec![BuildStep::Ready(built_game(
            1,
            Some(("1122334", true)),
        ))]);
        let launcher_state = FakeLauncherState::new(Arc::new(standard_reply));
        let session = Rc::new(ManagedSession::new(
            Arc::clone(&builder) as _,
            FakeLauncher::new(Arc::clone(&launcher_state)),
            ManagedConfig {
                offered_path: offered_path.clone(),
                wait_limit: Duration::from_secs(2),
                response_timeout: Duration::from_secs(2),
            },
            None,
        ));
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task =
            tokio::task::spawn_local(serve_managed_transport(session, repo_root(), server_io));
        let mut client = McpClient::new(client_io);
        client.initialize().await;

        let mut refreshed = false;
        for _ in 0..40 {
            let list = client.request("tools/list", None).await;
            let new_game = list["result"]["tools"]
                .as_array()
                .unwrap()
                .iter()
                .find(|t| t["name"] == "new_game")
                .unwrap();
            let desc = new_game["inputSchema"]["properties"]["game"]["description"]
                .as_str()
                .unwrap();
            if desc.contains("game-v1") {
                refreshed = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(
            refreshed,
            "tools/list on the same connection must reflect describe after the first build"
        );
        assert!(offered_path.is_file(), "offered.json must be written");
        let saved: Value =
            serde_json::from_str(&std::fs::read_to_string(&offered_path).unwrap()).unwrap();
        assert_eq!(saved["games"], json!(["game-v1"]));
        assert_eq!(saved["options"][0]["type"], "bool");

        client.call_tool("quit", json!({})).await;
        server_task.await.unwrap().unwrap();
        assert_eq!(launcher_state.live(), 0);
    });
}

#[test]
fn stored_offered_suggests_without_enum_broken_gives_plain_and_unknown_name_reaches_game() {
    run_local(async {
        let dir = tempfile::tempdir().unwrap();
        let good_path = dir.path().join("good.json");
        std::fs::write(
            &good_path,
            r#"{"games":["cached_game"],"themes":["cached_theme"],"langs":["en-US"],"options":[{"name":"cached_opt","type":"choice","choices":["a","b"],"games":["cached_game"]}]}"#,
        )
        .unwrap();
        let loaded = load_initial_offered(&good_path);
        assert!(loaded.is_some());

        let broken_path = dir.path().join("broken.json");
        std::fs::write(&broken_path, "{not valid json").unwrap();
        assert!(load_initial_offered(&broken_path).is_none());

        let (release_tx, release_rx) = mpsc::channel();
        let builder = FakeBuilder::new(vec![
            BuildStep::WaitThen(
                release_rx,
                Box::new(BuildStep::Ready(built_game(1, Some(("deadbeef", false))))),
            ),
            BuildStep::Ready(built_game(1, Some(("deadbeef", true)))),
        ]);
        let launcher_state = FakeLauncherState::new(Arc::new(standard_reply));
        let session = Rc::new(ManagedSession::new(
            Arc::clone(&builder) as _,
            FakeLauncher::new(Arc::clone(&launcher_state)),
            ManagedConfig {
                offered_path: dir.path().join("out.json"),
                wait_limit: Duration::from_secs(2),
                response_timeout: Duration::from_secs(2),
            },
            loaded,
        ));
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task =
            tokio::task::spawn_local(serve_managed_transport(session, repo_root(), server_io));
        let mut client = McpClient::new(client_io);
        client.initialize().await;

        let list = client.request("tools/list", None).await;
        let new_game = list["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == "new_game")
            .unwrap();
        let props = &new_game["inputSchema"]["properties"];
        assert!(props["game"].get("enum").is_none());
        assert!(
            props["game"]["description"]
                .as_str()
                .unwrap()
                .contains("cached_game")
        );
        assert_eq!(props["options"]["additionalProperties"], true);

        release_tx.send(()).unwrap();

        let started = client
            .call_tool(
                "new_game",
                json!({
                    "game": "brand_new_game",
                    "options": { "brand_new_option": "yes" }
                }),
            )
            .await;
        assert_eq!(started["result"]["isError"], false, "{started}");
        let start_cmd = launcher_state
            .seen_commands()
            .into_iter()
            .find(|(_, cmd)| cmd["cmd"] == "start")
            .map(|(_, cmd)| cmd)
            .unwrap();
        assert_eq!(start_cmd["game"], "brand_new_game");
        assert_eq!(start_cmd["options"]["brand_new_option"], "yes");

        client.call_tool("quit", json!({})).await;
        server_task.await.unwrap().unwrap();
    });
}

#[test]
fn panicking_builder_does_not_leave_coordinator_stuck_in_running() {
    run_local(async {
        let dir = tempfile::tempdir().unwrap();
        let builder = FakeBuilder::new(vec![
            BuildStep::Panic,
            BuildStep::Ready(built_game(1, Some(("cafebabe", false)))),
        ]);
        let launcher_state = FakeLauncherState::new(Arc::new(standard_reply));
        let session = Rc::new(ManagedSession::new(
            Arc::clone(&builder) as _,
            FakeLauncher::new(Arc::clone(&launcher_state)),
            ManagedConfig {
                offered_path: dir.path().join("offered.json"),
                wait_limit: Duration::from_secs(2),
                response_timeout: Duration::from_secs(2),
            },
            None,
        ));
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task =
            tokio::task::spawn_local(serve_managed_transport(session, repo_root(), server_io));
        let mut client = McpClient::new(client_io);
        client.initialize().await;

        let started = client.call_tool("new_game", json!({})).await;
        assert_eq!(started["result"]["isError"], false, "{started}");
        assert_eq!(
            started["result"]["structuredContent"]["build"],
            json!({ "commit": "cafebabe", "has_changes": false })
        );

        client.call_tool("quit", json!({})).await;
        server_task.await.unwrap().unwrap();
    });
}
