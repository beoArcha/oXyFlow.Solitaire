//! The `get_win_timeline` tool over the MCP transport, joining bridge metadata with `xtask`.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::runtime::Builder;
use tokio::task::LocalSet;

use crate::managed::{ManagedConfig, ManagedSession};
use crate::offered::{OfferedNames, OfferedWin};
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

async fn harness() -> (
    tempfile::TempDir,
    McpClient,
    tokio::task::JoinHandle<Result<(), crate::McpError>>,
) {
    let dir = tempfile::tempdir().unwrap();
    let builder = FakeBuilder::new(vec![
        BuildStep::Ready(built_game(1, None)),
        BuildStep::Ready(built_game(1, None)),
    ]);
    let behavior = Arc::new(|id: usize, cmd: &Value| {
        if cmd["cmd"] == "describe" {
            FakeReply::Json(json!({
                "frame_id": Value::Null,
                "ok": true,
                "offered": {
                    "games": [],
                    "themes": [],
                    "langs": [],
                    "options": [],
                    "wins": [
                        {
                            "id": "paper_lanterns",
                            "family": "carnival",
                            "title": "Lanterns light up over still water",
                            "frames": 20,
                            "duration_ms": 3800
                        },
                        {
                            "id": "trumpets_1",
                            "family": "trumpets",
                            "title": "Royal trumpet salute",
                            "frames": 21,
                            "duration_ms": 4000
                        }
                    ]
                },
                "events": [],
                "warnings": [],
            }))
        } else {
            standard_reply(id, cmd)
        }
    });
    let launcher = FakeLauncherState::new(behavior);
    let initial_offered = OfferedNames {
        games: Vec::new(),
        themes: Vec::new(),
        langs: Vec::new(),
        options: Vec::new(),
        wins: vec![
            OfferedWin {
                id: "paper_lanterns".to_owned(),
                family: "carnival".to_owned(),
                title: "Lanterns light up over still water".to_owned(),
                frames: 20,
                duration_ms: 3800,
            },
            OfferedWin {
                id: "trumpets_1".to_owned(),
                family: "trumpets".to_owned(),
                title: "Royal trumpet salute".to_owned(),
                frames: 21,
                duration_ms: 4000,
            },
        ],
    };
    let session = Rc::new(ManagedSession::new(
        Arc::clone(&builder) as _,
        FakeLauncher::new(Arc::clone(&launcher)),
        ManagedConfig {
            offered_path: dir.path().join("offered.json"),
            wait_limit: Duration::from_secs(2),
            response_timeout: Duration::from_secs(2),
        },
        Some(initial_offered),
    ));
    let (client_io, server_io) = tokio::io::duplex(64 * 1024);
    let server = tokio::task::spawn_local(serve_managed_transport(session, repo_root(), server_io));
    let client = McpClient::new(client_io);
    (dir, client, server)
}

#[test]
fn server_joins_win_timeline_via_xtask_and_refuses_unknown_ids() {
    run_local(async {
        let (_dir, mut client, server) = harness().await;
        client.initialize().await;

        let unknown = client
            .call_tool("get_win_timeline", json!({ "id": "nope" }))
            .await;
        assert_eq!(unknown["result"]["isError"], true, "{unknown}");
        let err = unknown["result"]["structuredContent"]["error"]
            .as_str()
            .unwrap();
        assert!(err.contains("unknown win `nope`"), "{err}");
        assert!(err.contains("paper_lanterns"), "{err}");

        let lanterns = client
            .call_tool(
                "get_win_timeline",
                json!({ "id": "paper_lanterns", "at_ms": 2600 }),
            )
            .await;
        assert_eq!(lanterns["result"]["isError"], false, "{lanterns}");
        let tl = &lanterns["result"]["structuredContent"]["win_timeline"];
        assert_eq!(tl["music_length_ms"], 14_400);
        assert_eq!(tl["last_frame"]["frame"], 19);
        assert_eq!(tl["last_frame"]["start_ms"], 3_800);
        assert_eq!(tl["last_frame"]["section"], "main_1");
        assert_eq!(tl["last_frame"]["bar"], 4);
        assert_eq!(tl["last_frame"]["beat"], 2);
        assert_eq!(tl["at"]["frame"], 13);
        assert_eq!(tl["at"]["section"], "intro");
        assert_eq!(tl["at"]["bar"], 3);
        assert_eq!(tl["at"]["beat"], 2);
        assert_eq!(tl["at"]["parts"], json!(["brass"]));

        let trumpets = client
            .call_tool("get_win_timeline", json!({ "id": "trumpets_1" }))
            .await;
        assert_eq!(trumpets["result"]["isError"], false, "{trumpets}");
        let tr = &trumpets["result"]["structuredContent"]["win_timeline"];
        assert_eq!(tr["music_length_ms"], 13_696);
        assert_eq!(tr["last_frame"]["frame"], 20);
        assert_eq!(tr["last_frame"]["start_ms"], 4_000);
        assert_eq!(tr["last_frame"]["section"], "main_1");
        assert_eq!(tr["last_frame"]["bar"], 3);
        assert_eq!(tr["last_frame"]["beat"], 1);

        client.call_tool("quit", json!({})).await;
        server.await.unwrap().unwrap();
    });
}
