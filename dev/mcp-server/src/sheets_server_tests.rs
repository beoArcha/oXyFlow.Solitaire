//! The sheet tools and the format resource over the MCP transport.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::runtime::Builder;
use tokio::task::LocalSet;

use crate::managed::{ManagedConfig, ManagedSession};
use crate::sheets::{FORMAT_DOC_REL, FORMAT_RESOURCE_URI, read_pieces};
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

struct Harness {
    _dir: tempfile::TempDir,
    client: McpClient,
    server: tokio::task::JoinHandle<Result<(), crate::McpError>>,
}

async fn harness() -> Harness {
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
                "offered": { "games": [], "themes": [], "langs": [], "options": [], "wins": [] },
                "events": [],
                "warnings": [],
            }))
        } else {
            standard_reply(id, cmd)
        }
    });
    let launcher = FakeLauncherState::new(behavior);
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
    let server = tokio::task::spawn_local(serve_managed_transport(session, repo_root(), server_io));
    let client = McpClient::new(client_io);
    Harness {
        _dir: dir,
        client,
        server,
    }
}

#[test]
fn server_lists_pieces_returns_sheets_and_refuses_bad_ids() {
    run_local(async {
        let mut harness = harness().await;
        harness.client.initialize().await;

        let listed = harness.client.call_tool("list_pieces", json!({})).await;
        assert_eq!(listed["result"]["isError"], false, "{listed}");
        let pieces = listed["result"]["structuredContent"]["pieces"]
            .as_array()
            .unwrap();
        let expected_count = read_pieces(&repo_root()).unwrap().len();
        assert_eq!(pieces.len(), expected_count, "{listed}");
        assert_eq!(pieces[0]["id"], "calm_001");
        let listed_text = listed["result"]["content"][0]["text"].as_str().unwrap();
        assert!(listed_text.contains("pieces:"), "{listed_text}");
        assert!(listed_text.contains("calm_001"), "{listed_text}");

        let sheet = harness
            .client
            .call_tool("get_sheet", json!({ "id": "calm_001" }))
            .await;
        assert_eq!(sheet["result"]["isError"], false, "{sheet}");
        let expected = std::fs::read_to_string(
            repo_root()
                .join("assets")
                .join("audio")
                .join("music")
                .join("calm_001.mst"),
        )
        .unwrap();
        assert_eq!(
            sheet["result"]["content"][0]["text"].as_str().unwrap(),
            expected
        );
        let structured = &sheet["result"]["structuredContent"];
        assert_eq!(structured["piece"]["id"], "calm_001");
        assert_eq!(structured["piece"]["kind"], "music");
        assert!(structured.get("sheet").is_none(), "{structured}");

        let retro = harness
            .client
            .call_tool("get_sheet", json!({ "id": "card_flip", "style": "retro" }))
            .await;
        assert_eq!(retro["result"]["isError"], false, "{retro}");
        assert_eq!(
            retro["result"]["structuredContent"]["piece"]["style"],
            "retro"
        );

        for (arguments, needle) in [
            (json!({ "id": "no_such_piece" }), "unknown piece"),
            (json!({ "id": "../x" }), "is a path"),
            (json!({ "id": "/etc/passwd" }), "is a path"),
            (
                json!({ "id": "card_flip", "style": "nope" }),
                "unknown style",
            ),
        ] {
            let refused = harness.client.call_tool("get_sheet", arguments).await;
            assert_eq!(refused["result"]["isError"], true, "{refused}");
            let error = refused["result"]["structuredContent"]["error"]
                .as_str()
                .unwrap();
            assert!(error.contains(needle), "{error}");
        }

        harness.client.call_tool("quit", json!({})).await;
        harness.server.await.unwrap().unwrap();
    });
}

#[test]
fn server_serves_the_format_explanation_as_a_resource_and_a_tool() {
    run_local(async {
        let mut harness = harness().await;
        let init = harness.client.initialize().await;
        assert!(
            init["result"]["capabilities"]["resources"].is_object(),
            "{init}"
        );

        let list = harness.client.request("resources/list", None).await;
        let resources = list["result"]["resources"].as_array().unwrap();
        assert_eq!(resources.len(), 1, "{list}");
        assert_eq!(resources[0]["uri"], FORMAT_RESOURCE_URI);
        assert_eq!(resources[0]["name"], "mst-format");
        assert_eq!(resources[0]["mimeType"], "text/markdown");

        let expected = std::fs::read_to_string(repo_root().join(FORMAT_DOC_REL)).unwrap();
        let read = harness
            .client
            .request(
                "resources/read",
                Some(json!({ "uri": FORMAT_RESOURCE_URI })),
            )
            .await;
        assert_eq!(
            read["result"]["contents"][0]["text"].as_str().unwrap(),
            expected
        );
        assert_eq!(read["result"]["contents"][0]["mimeType"], "text/markdown");

        let missing = harness
            .client
            .request("resources/read", Some(json!({ "uri": "oxysol://nope" })))
            .await;
        assert!(missing.get("error").is_some(), "{missing}");
        let message = missing["error"]["message"].as_str().unwrap();
        assert!(message.contains("unknown resource"), "{message}");

        let tool = harness
            .client
            .call_tool("get_sheet_format", json!({}))
            .await;
        assert_eq!(tool["result"]["isError"], false, "{tool}");
        assert_eq!(
            tool["result"]["content"][0]["text"].as_str().unwrap(),
            expected
        );
        assert_eq!(
            tool["result"]["structuredContent"]["resource"],
            FORMAT_RESOURCE_URI
        );

        harness.client.call_tool("quit", json!({})).await;
        harness.server.await.unwrap().unwrap();
    });
}
