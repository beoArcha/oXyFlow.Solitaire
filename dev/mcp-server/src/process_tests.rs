//! Unit tests for game lifecycle: replacement, failed builds, refused start, hangs, deaths, EOF.

use std::rc::Rc;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::runtime::Builder;
use tokio::task::LocalSet;

use crate::managed::{ManagedConfig, ManagedSession};
use crate::test_support::{
    BuildStep, FakeBuilder, FakeLauncher, FakeLauncherState, FakeReply, McpClient, built_game,
    repo_root, standard_reply,
};
use crate::transport::serve_managed_transport;

fn run_local<F: std::future::Future<Output = ()>>(future: F) {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let local = LocalSet::new();
    local.block_on(&runtime, future);
}

#[test]
fn unchanged_program_reuses_game_with_fresh_build_revision_and_changed_program_replaces_it() {
    run_local(async {
        let dir = tempfile::tempdir().unwrap();
        let (init_tx, init_rx) = mpsc::channel();
        init_tx.send(()).unwrap();
        let builder = FakeBuilder::new(vec![
            BuildStep::WaitThen(
                init_rx,
                Box::new(BuildStep::Ready(built_game(1, Some(("aaaa111", false))))),
            ),
            BuildStep::Ready(built_game(1, Some(("aaaa111", false)))),
            BuildStep::Ready(built_game(1, Some(("bbbb222", true)))),
            BuildStep::Ready(built_game(2, Some(("cccc333", false)))),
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
        assert_eq!(first["result"]["isError"], false, "{first}");
        let first_instance = first["result"]["structuredContent"]["state"]["instance"]
            .as_u64()
            .unwrap();
        let launches_after_first = launcher_state.launched();

        let second = client.call_tool("new_game", json!({})).await;
        assert_eq!(second["result"]["isError"], false, "{second}");
        assert_eq!(
            second["result"]["structuredContent"]["state"]["instance"], first_instance,
            "unchanged binary must reuse the running game process"
        );
        assert_eq!(launcher_state.launched(), launches_after_first);
        assert_eq!(
            second["result"]["structuredContent"]["build"],
            json!({ "commit": "bbbb222", "has_changes": true }),
            "reused process must still report the revision of the build new_game just ran"
        );

        let third = client.call_tool("new_game", json!({})).await;
        assert_eq!(third["result"]["isError"], false, "{third}");
        let third_instance = third["result"]["structuredContent"]["state"]["instance"]
            .as_u64()
            .unwrap();
        assert_ne!(
            third_instance, first_instance,
            "changed binary must replace the running game process"
        );
        assert_eq!(launcher_state.live(), 1);

        let quit = client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false);
        assert_eq!(
            quit["result"]["structuredContent"]["state"]["instance"], third_instance,
            "quit must forward to the live game and return its final state"
        );
        server_task.await.unwrap().unwrap();
        assert_eq!(launcher_state.live(), 0);
    });
}

#[test]
fn refused_start_on_changed_program_and_failed_rebuild_both_keep_the_old_game_live() {
    run_local(async {
        let dir = tempfile::tempdir().unwrap();
        let builder = FakeBuilder::new(vec![
            BuildStep::Ready(built_game(1, Some(("1111111", false)))),
            BuildStep::Ready(built_game(1, Some(("1111111", false)))),
            BuildStep::Ready(built_game(2, Some(("2222222", true)))),
            BuildStep::Failed("error[E0308]: mismatched types".to_owned()),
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
        assert_eq!(first["result"]["isError"], false);
        let old_instance = first["result"]["structuredContent"]["state"]["instance"]
            .as_u64()
            .unwrap();

        launcher_state.set_behavior(Arc::new(move |id, cmd| {
            if id as u64 != old_instance && cmd["cmd"] == "start" {
                return FakeReply::Json(json!({
                    "frame_id": Value::Null,
                    "ok": false,
                    "error": "unknown game `nope`",
                    "events": [],
                    "warnings": [],
                }));
            }
            standard_reply(id, cmd)
        }));

        let refused = client
            .call_tool("new_game", json!({ "game": "nope" }))
            .await;
        assert_eq!(refused["result"]["isError"], true);
        assert_eq!(
            launcher_state.live(),
            1,
            "refused new process must be stopped"
        );

        let state_after_refuse = client.call_tool("get_state", json!({})).await;
        assert_eq!(state_after_refuse["result"]["isError"], false);
        assert_eq!(
            state_after_refuse["result"]["structuredContent"]["state"]["instance"],
            old_instance
        );

        let failed_build = client.call_tool("new_game", json!({})).await;
        assert_eq!(failed_build["result"]["isError"], true);
        let err = failed_build["result"]["structuredContent"]["error"]
            .as_str()
            .unwrap();
        assert!(err.contains("running game was kept"), "{err}");
        assert!(err.contains("mismatched types"), "{err}");

        let state_after_fail = client.call_tool("get_state", json!({})).await;
        assert_eq!(state_after_fail["result"]["isError"], false);
        assert_eq!(
            state_after_fail["result"]["structuredContent"]["state"]["instance"],
            old_instance
        );

        client.close().await;
        server_task.await.unwrap().unwrap();
        assert_eq!(launcher_state.live(), 0, "EOF must stop the running game");
    });
}

#[test]
fn hanging_game_answers_ping_times_out_as_dead_and_new_game_replaces_it() {
    run_local(async {
        let dir = tempfile::tempdir().unwrap();
        let builder = FakeBuilder::new(vec![
            BuildStep::Ready(built_game(1, Some(("aaaa000", false)))),
            BuildStep::Ready(built_game(1, Some(("aaaa000", false)))),
            BuildStep::Ready(built_game(1, Some(("aaaa000", false)))),
        ]);
        let launcher_state = FakeLauncherState::new(Arc::new(standard_reply));
        let session = Rc::new(ManagedSession::new(
            Arc::clone(&builder) as _,
            FakeLauncher::new(Arc::clone(&launcher_state)),
            ManagedConfig {
                offered_path: dir.path().join("offered.json"),
                wait_limit: Duration::from_secs(2),
                response_timeout: Duration::from_millis(500),
            },
            None,
        ));
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task =
            tokio::task::spawn_local(serve_managed_transport(session, repo_root(), server_io));
        let mut client = McpClient::new(client_io);
        client.initialize().await;

        let first = client.call_tool("new_game", json!({})).await;
        assert_eq!(first["result"]["isError"], false);
        let first_instance = first["result"]["structuredContent"]["state"]["instance"]
            .as_u64()
            .unwrap();

        launcher_state.set_behavior(Arc::new(move |id, cmd| {
            if id as u64 == first_instance && cmd["cmd"] == "export" {
                return FakeReply::Hang;
            }
            standard_reply(id, cmd)
        }));

        let hang_id = client.send_call_tool("get_state", json!({})).await;
        let ping_id = client.send_request("ping", None).await;
        let ping_resp = client.recv_id(ping_id).await;
        assert!(
            ping_resp.get("result").is_some(),
            "ping must be answered while the game hangs: {ping_resp}"
        );
        assert!(
            !client.has_received(hang_id),
            "ping must be answered before the hung call times out"
        );

        let hang_resp = client.recv_id(hang_id).await;
        assert_eq!(hang_resp["result"]["isError"], true);
        let err = hang_resp["result"]["structuredContent"]["error"]
            .as_str()
            .unwrap();
        assert!(err.contains("did not answer"), "{err}");
        assert_eq!(launcher_state.live(), 0, "hung game must be stopped");

        let replaced = client.call_tool("new_game", json!({})).await;
        assert_eq!(replaced["result"]["isError"], false, "{replaced}");
        let next_instance = replaced["result"]["structuredContent"]["state"]["instance"]
            .as_u64()
            .unwrap();
        assert_ne!(next_instance, first_instance);

        client.call_tool("quit", json!({})).await;
        server_task.await.unwrap().unwrap();
        assert_eq!(launcher_state.live(), 0);
    });
}

#[test]
fn dead_game_is_reported_and_replaced_and_step_batch_is_not_interleaved() {
    run_local(async {
        let dir = tempfile::tempdir().unwrap();
        let builder = FakeBuilder::new(vec![
            BuildStep::Ready(built_game(1, Some(("dddd111", false)))),
            BuildStep::Ready(built_game(1, Some(("dddd111", false)))),
            BuildStep::Ready(built_game(1, Some(("dddd111", false)))),
        ]);
        let launcher_state = FakeLauncherState::new(Arc::new(move |id, cmd| {
            if cmd["cmd"] == "key" && cmd["key"] == "a" {
                return FakeReply::Delay(
                    Duration::from_millis(30),
                    json!({ "frame_id": 2, "ok": true, "events": [], "warnings": [] }),
                );
            }
            standard_reply(id, cmd)
        }));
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
        assert_eq!(started["result"]["isError"], false);
        let first_instance = started["result"]["structuredContent"]["state"]["instance"]
            .as_u64()
            .unwrap();

        let step_id = client
            .send_call_tool(
                "step",
                json!({ "actions": [{ "kind": "key", "key": "a" }, { "kind": "key", "key": "b" }] }),
            )
            .await;
        let state_id = client.send_call_tool("get_state", json!({})).await;
        let step_resp = client.recv_id(step_id).await;
        let state_resp = client.recv_id(state_id).await;
        assert_eq!(step_resp["result"]["isError"], false);
        assert_eq!(state_resp["result"]["isError"], false);

        let cmds: Vec<String> = launcher_state
            .seen_commands()
            .into_iter()
            .filter_map(|(_, c)| c.get("cmd").and_then(Value::as_str).map(str::to_owned))
            .collect();
        let first_key = cmds.iter().position(|c| c == "key").unwrap();
        assert_eq!(
            cmds[first_key..first_key + 2],
            ["key", "key"],
            "no other call may interleave between actions of a step batch: {cmds:?}"
        );

        launcher_state.set_behavior(Arc::new(move |id, cmd| {
            if id as u64 == first_instance && cmd["cmd"] == "snapshot" {
                return FakeReply::Exit("process crashed");
            }
            standard_reply(id, cmd)
        }));
        let crashed = client.call_tool("get_screen", json!({})).await;
        assert_eq!(crashed["result"]["isError"], true);
        assert!(
            crashed["result"]["structuredContent"]["error"]
                .as_str()
                .unwrap()
                .contains("process crashed")
        );

        let revived = client.call_tool("new_game", json!({})).await;
        assert_eq!(revived["result"]["isError"], false);
        assert_ne!(
            revived["result"]["structuredContent"]["state"]["instance"],
            first_instance
        );

        client.call_tool("quit", json!({})).await;
        server_task.await.unwrap().unwrap();
        assert_eq!(launcher_state.live(), 0);
    });
}

#[test]
fn get_state_and_quit_work_while_new_game_waits_for_a_slow_rebuild() {
    run_local(async {
        let dir = tempfile::tempdir().unwrap();
        let (release_tx, release_rx) = mpsc::channel();
        let builder = FakeBuilder::new(vec![
            BuildStep::Ready(built_game(1, Some(("1111aaa", false)))),
            BuildStep::Ready(built_game(1, Some(("1111aaa", false)))),
            BuildStep::WaitThen(
                release_rx,
                Box::new(BuildStep::Ready(built_game(2, Some(("2222bbb", true))))),
            ),
        ]);
        let launcher_state = FakeLauncherState::new(Arc::new(standard_reply));
        let session = Rc::new(ManagedSession::new(
            Arc::clone(&builder) as _,
            FakeLauncher::new(Arc::clone(&launcher_state)),
            ManagedConfig {
                offered_path: dir.path().join("offered.json"),
                wait_limit: Duration::from_secs(5),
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
        assert_eq!(first["result"]["isError"], false);
        let old_instance = first["result"]["structuredContent"]["state"]["instance"]
            .as_u64()
            .unwrap();

        let _slow_new_game = client.send_call_tool("new_game", json!({})).await;
        let state_id = client.send_call_tool("get_state", json!({})).await;
        let state_resp = client.recv_id(state_id).await;
        assert_eq!(state_resp["result"]["isError"], false);
        assert_eq!(
            state_resp["result"]["structuredContent"]["state"]["instance"],
            old_instance
        );

        let quit_id = client.send_call_tool("quit", json!({})).await;
        let quit_resp = client.recv_id(quit_id).await;
        assert_eq!(quit_resp["result"]["isError"], false);
        release_tx.send(()).unwrap();
        server_task.await.unwrap().unwrap();
        assert_eq!(launcher_state.live(), 0);
    });
}
