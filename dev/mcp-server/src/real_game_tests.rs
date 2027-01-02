//! The tools against the real game: the fake builder returns the program named by `OXYSOL_GAME`,
//! the real `ChildGameLauncher` starts it, so the tools and the bridge must agree.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::runtime::Builder;
use tokio::task::LocalSet;

use crate::build::{BinaryStamp, BuiltGame};
use crate::managed::{ManagedConfig, ManagedSession};
use crate::process::ChildGameLauncher;
use crate::test_support::{BuildStep, FakeBuilder, McpClient, repo_root};
use crate::transport::serve_managed_transport;

/// Environment variable with the path to a built `oxysol` program.
const GAME_VARIABLE: &str = "OXYSOL_GAME";

/// How long one real `--dev-bridge` answer may take before the server calls the game dead.
const GAME_TIMEOUT: Duration = Duration::from_secs(60);

/// How long `tools/list` may wait for the background build's `describe`.
const DESCRIBE_TIMEOUT: Duration = Duration::from_secs(60);

const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// The answer the main menu offers only while it asks about a season that begins.
const SEASON_QUESTION: &str = "y: Turn on";

fn game_program() -> PathBuf {
    let Ok(path) = std::env::var(GAME_VARIABLE) else {
        panic!(
            "set `{GAME_VARIABLE}` to a built oxysol program; `cargo xtask check` sets it for these tests"
        );
    };
    PathBuf::from(path)
}

fn built(program: &Path) -> BuiltGame {
    BuiltGame {
        binary: program.to_path_buf(),
        stamp: BinaryStamp {
            len: 1,
            modified_nanos: None,
        },
        revision: None,
    }
}

async fn start(
    dir: &tempfile::TempDir,
    steps: Vec<BuildStep>,
) -> (
    McpClient,
    tokio::task::JoinHandle<Result<(), crate::McpError>>,
) {
    let builder = FakeBuilder::new(steps);
    let session = Rc::new(ManagedSession::new(
        Arc::clone(&builder) as _,
        Box::new(ChildGameLauncher::with_copies_in(dir.path().to_path_buf())),
        ManagedConfig {
            offered_path: dir.path().join("offered.json"),
            wait_limit: GAME_TIMEOUT,
            response_timeout: GAME_TIMEOUT,
        },
        None,
    ));
    let (client_io, server_io) = tokio::io::duplex(64 * 1024);
    let server = tokio::task::spawn_local(serve_managed_transport(session, repo_root(), server_io));
    let mut client = McpClient::new(client_io);
    client.initialize().await;
    (client, server)
}

fn program_folders(parent: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(parent)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect()
}

fn run_local<F: std::future::Future<Output = ()>>(future: F) {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    let local = LocalSet::new();
    local.block_on(&runtime, future);
}

#[test]
#[ignore = "needs the built game; cargo xtask check runs them"]
fn one_session_starts_plays_reads_the_screen_and_quits() {
    let program = game_program();
    run_local(async move {
        let dir = tempfile::tempdir().unwrap();
        let (mut client, server) = start(
            &dir,
            vec![
                BuildStep::Ready(built(&program)),
                BuildStep::Ready(built(&program)),
            ],
        )
        .await;

        let started = client
            .call_tool(
                "new_game",
                json!({
                    "cols": 120,
                    "rows": 40,
                    "game": "freecell",
                    "seed": 7,
                    "options": { "freecell_cells": "two" }
                }),
            )
            .await;
        assert_eq!(started["result"]["isError"], false, "{started}");
        let state = &started["result"]["structuredContent"];
        assert_eq!(state["state"]["screen"], "board", "{started}");
        assert_eq!(state["state"]["game_stats"]["seed"], 7, "{started}");
        let started_text = started["result"]["content"][0]["text"].as_str().unwrap();
        assert!(!started_text.starts_with('{'), "{started_text}");
        assert!(started_text.contains("screen: board"), "{started_text}");
        assert!(started_text.contains("targets:"), "{started_text}");
        assert!(started_text.contains("get_screen"), "{started_text}");
        assert!(started_text.contains("get_state"), "{started_text}");

        let export = client.call_tool("get_state", json!({})).await;
        assert_eq!(export["result"]["isError"], false, "{export}");
        let export_text = export["result"]["content"][0]["text"]
            .as_str()
            .ok_or("get_state must return the export as text")
            .unwrap();
        let export: Value = serde_json::from_str(export_text).unwrap();
        assert_eq!(export["game"], "free_cell");
        assert_eq!(export["options"]["freecell_cells"], "two");
        let code = export["legal_moves"]
            .as_array()
            .and_then(|moves| moves.first())
            .and_then(Value::as_str)
            .ok_or("a dealt freecell game must offer a legal move")
            .unwrap()
            .to_owned();

        let played = client
            .call_tool(
                "step",
                json!({ "actions": [{ "kind": "play", "code": code }] }),
            )
            .await;
        assert_eq!(played["result"]["isError"], false, "{played}");
        assert_eq!(
            played["result"]["structuredContent"]["state"]["game_stats"]["moves"], 1,
            "the play counts one move: {played}"
        );
        let played_text = played["result"]["content"][0]["text"].as_str().unwrap();
        assert!(!played_text.starts_with('{'), "{played_text}");
        assert!(played_text.contains("targets:"), "{played_text}");
        assert!(played_text.contains("get_screen"), "{played_text}");
        assert!(played_text.contains("get_state"), "{played_text}");

        let screen = client.call_tool("get_screen", json!({})).await;
        assert_eq!(screen["result"]["isError"], false, "{screen}");
        assert!(
            screen["result"]["content"][0]["text"]
                .as_str()
                .is_some_and(|text| !text.is_empty()),
            "get_screen must return the text frame: {screen}"
        );

        let shot = client
            .call_tool("capture_screenshot", json!({ "format": "png" }))
            .await;
        assert_eq!(shot["result"]["isError"], false, "{shot}");
        let shot_text = shot["result"]["content"][0]["text"].as_str().unwrap();
        assert!(!shot_text.starts_with('{'), "{shot_text}");
        assert!(shot_text.contains("images:"), "{shot_text}");
        let image = shot["result"]["content"]
            .as_array()
            .and_then(|content| content.iter().find(|block| block["type"] == "image"))
            .ok_or("capture_screenshot must return an image block")
            .unwrap();
        assert_eq!(image["mimeType"], "image/png");
        let png_path = shot["result"]["structuredContent"]["images"][0]["path"]
            .as_str()
            .unwrap()
            .to_owned();
        let png = std::fs::read(&png_path).unwrap();
        assert_eq!(&png[..8], &[137, 80, 78, 71, 13, 10, 26, 10], "PNG header");

        let quit = client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false, "{quit}");
        assert_eq!(
            quit["result"]["structuredContent"]["state"]["screen"], "board",
            "quit returns the final state: {quit}"
        );
        let quit_text = quit["result"]["content"][0]["text"].as_str().unwrap();
        assert!(!quit_text.starts_with('{'), "{quit_text}");
        assert!(quit_text.contains("events: quit"), "{quit_text}");
        assert!(!quit_text.contains("targets:"), "{quit_text}");
        server.await.unwrap().unwrap();
    });
}

async fn new_game(client: &mut McpClient, arguments: Value) -> Value {
    let answer = client.call_tool("new_game", arguments).await;
    answer["result"]["structuredContent"].clone()
}

/// The text frame after `actions`, all of which must succeed.
async fn text_after(client: &mut McpClient, actions: Value) -> String {
    let arguments = json!({ "actions": actions, "include_text": true });
    let answer = client.call_tool("step", arguments).await;
    assert_eq!(answer["result"]["isError"], false, "{answer}");
    answer["result"]["structuredContent"]["text_frame"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The main menu on `date`, after the low-vision question that comes before one about a season.
async fn menu_after_the_first_question(client: &mut McpClient, date: &str) -> String {
    let started = new_game(client, json!({ "date": date })).await;
    assert_eq!(started["ok"], true, "{started}");
    let not_now = json!([{ "kind": "mouse", "action": "click", "target": "banner.not_now" }]);
    text_after(client, not_now).await
}

async fn screenshot(client: &mut McpClient) -> String {
    let shot = client.call_tool("capture_screenshot", json!({})).await;
    shot["result"]["content"]
        .as_array()
        .and_then(|content| content.iter().find(|block| block["type"] == "image"))
        .and_then(|image| image["data"].as_str())
        .unwrap()
        .to_owned()
}

#[test]
#[ignore = "needs the built game; cargo xtask check runs them"]
fn new_game_passes_date_sound_and_colors_to_the_real_game() {
    /// Each call builds the game once more, after the first build at the start of the server.
    const NEW_GAME_CALLS: usize = 8;
    let program = game_program();
    run_local(async move {
        let dir = tempfile::tempdir().unwrap();
        let steps = (0..=NEW_GAME_CALLS)
            .map(|_| BuildStep::Ready(built(&program)))
            .collect();
        let (mut client, server) = start(&dir, steps).await;

        let day_before = menu_after_the_first_question(&mut client, "2027-01-27").await;
        let first_day = menu_after_the_first_question(&mut client, "2027-01-28").await;
        assert!(!day_before.contains(SEASON_QUESTION), "{day_before}");
        assert!(first_day.contains(SEASON_QUESTION), "{first_day}");

        let mut pictures = Vec::new();
        for colors in ["truecolor", "16"] {
            let started = new_game(&mut client, json!({ "colors": colors })).await;
            assert_eq!(started["ok"], true, "{started}");
            pictures.push(screenshot(&mut client).await);
        }
        assert_ne!(pictures[0], pictures[1], "16 colors must look different");

        let mut sound_settings = Vec::new();
        for sound in [false, true] {
            let started = new_game(&mut client, json!({ "sound": sound })).await;
            assert_eq!(started["ok"], true, "{started}");
            let opened = [
                json!({ "kind": "action", "id": "settings" }),
                json!({ "kind": "action", "id": "sound" }),
            ];
            sound_settings.push(text_after(&mut client, json!(opened)).await);
        }
        assert_ne!(
            sound_settings[0], sound_settings[1],
            "the sound settings must tell a session with sound from one without"
        );

        let bad_date = new_game(&mut client, json!({ "date": "2027-02-30" })).await;
        assert_eq!(
            bad_date["error"],
            "`2027-02-30` is no date; write it as YYYY-MM-DD"
        );
        let bad_colors = new_game(&mut client, json!({ "colors": "17" })).await;
        assert_eq!(bad_colors["error"], "unknown color mode `17`");

        let quit = client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false, "{quit}");
        server.await.unwrap().unwrap();
    });
}

#[test]
#[ignore = "needs the built game; cargo xtask check runs them"]
fn tools_list_names_the_games_the_real_describe_gave() {
    let program = game_program();
    run_local(async move {
        let dir = tempfile::tempdir().unwrap();
        let (mut client, server) = start(&dir, vec![BuildStep::Ready(built(&program))]).await;

        let deadline = Instant::now() + DESCRIBE_TIMEOUT;
        let mut description = String::new();
        while Instant::now() < deadline {
            let list = client.request("tools/list", None).await;
            description = list["result"]["tools"]
                .as_array()
                .and_then(|tools| tools.iter().find(|tool| tool["name"] == "new_game"))
                .and_then(|tool| tool["inputSchema"]["properties"]["game"]["description"].as_str())
                .unwrap_or_default()
                .to_owned();
            if description.contains("klondike_one") {
                break;
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
        assert!(
            description.contains("menu") && description.contains("klondike_one"),
            "the schema must name the games the real describe gave: {description}"
        );

        let quit = client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false, "{quit}");
        server.await.unwrap().unwrap();
    });
}

#[test]
#[ignore = "needs the built game; cargo xtask check runs them"]
fn end_of_input_stops_the_server_and_removes_the_private_program_folder() {
    let program = game_program();
    run_local(async move {
        let dir = tempfile::tempdir().unwrap();
        let steps = vec![
            BuildStep::Failed(
                "the first build fails, so only new_game launches the game".to_owned(),
            ),
            BuildStep::Ready(built(&program)),
        ];
        let (mut client, server) = start(&dir, steps).await;

        let started = client
            .call_tool("new_game", json!({ "game": "klondike", "seed": 12345 }))
            .await;
        assert_eq!(started["result"]["isError"], false, "{started}");
        assert_eq!(
            program_folders(dir.path()).len(),
            1,
            "the game must run from a private copy folder"
        );

        client.close().await;
        server.await.unwrap().unwrap();
        let left = program_folders(dir.path());
        assert!(
            left.is_empty(),
            "the copied program folder must be gone after end of input: {left:?}"
        );
    });
}

#[test]
#[ignore = "needs the built game; cargo xtask check runs them"]
fn list_names_and_win_actions_work_against_the_real_game() {
    let program = game_program();
    run_local(async move {
        let dir = tempfile::tempdir().unwrap();
        let steps = vec![
            BuildStep::Ready(built(&program)),
            BuildStep::Ready(built(&program)),
            BuildStep::Ready(built(&program)),
        ];
        let (mut client, server) = start(&dir, steps).await;

        let deadline = Instant::now() + DESCRIBE_TIMEOUT;
        let mut wins_answer = Value::Null;
        while Instant::now() < deadline {
            wins_answer = client
                .call_tool("list_names", json!({ "kind": "wins" }))
                .await;
            if wins_answer["result"]["isError"] == false {
                break;
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
        assert_eq!(wins_answer["result"]["isError"], false, "{wins_answer}");
        let wins = wins_answer["result"]["structuredContent"]["wins"]
            .as_array()
            .expect("wins list");
        assert!(
            wins.iter().any(|w| w["id"] == "snowman_bow"),
            "{wins_answer}"
        );

        let started = client
            .call_tool("new_game", json!({ "game": "klondike", "seed": 12345 }))
            .await;
        assert_eq!(started["result"]["isError"], false, "{started}");

        let opened = client
            .call_tool(
                "step",
                json!({ "actions": [{ "kind": "win", "id": "snowman_bow" }] }),
            )
            .await;
        assert_eq!(opened["result"]["isError"], false, "{opened}");
        assert_eq!(
            opened["result"]["structuredContent"]["state"]["win"]["frame"],
            0
        );
        let opened_text = opened["result"]["content"][0]["text"].as_str().unwrap();
        assert!(
            opened_text.contains("win: snowman_bow (frame 0/"),
            "{opened_text}"
        );

        let stepped = client
            .call_tool(
                "step",
                json!({
                    "actions": [
                        { "kind": "tick", "ms": 2600 },
                        { "kind": "key", "key": "Esc" }
                    ]
                }),
            )
            .await;
        assert_eq!(stepped["result"]["isError"], false, "{stepped}");
        assert_eq!(
            stepped["result"]["structuredContent"]["state"]["win"]["done"],
            true
        );

        let shot = client.call_tool("capture_screenshot", json!({})).await;
        assert_eq!(shot["result"]["isError"], false, "{shot}");

        let bad = client
            .call_tool(
                "step",
                json!({ "actions": [{ "kind": "win", "id": "missing_win" }] }),
            )
            .await;
        assert_eq!(bad["result"]["isError"], true, "{bad}");
        let bad_err = bad["result"]["structuredContent"]["error"]
            .as_str()
            .unwrap();
        assert!(bad_err.contains("snowman_bow"), "{bad_err}");

        let reduced = client
            .call_tool(
                "new_game",
                json!({ "game": "klondike", "seed": 12345, "reduced_motion": true }),
            )
            .await;
        assert_eq!(reduced["result"]["isError"], false, "{reduced}");
        let done_win = client
            .call_tool(
                "step",
                json!({ "actions": [{ "kind": "win", "id": "paper_lanterns" }] }),
            )
            .await;
        assert_eq!(done_win["result"]["isError"], false, "{done_win}");
        assert_eq!(
            done_win["result"]["structuredContent"]["state"]["win"]["done"],
            true
        );

        let strip = client
            .call_tool(
                "capture_win_strip",
                json!({ "id": "snowman_bow", "frames": 4 }),
            )
            .await;
        assert_eq!(strip["result"]["isError"], false, "{strip}");
        let images = strip["result"]["structuredContent"]["images"]
            .as_array()
            .expect("images list");
        assert_eq!(images.len(), 2, "both svg and png returned: {strip}");
        assert_eq!(images[0]["format"], "svg");
        assert_eq!(images[1]["format"], "png");
        let has_image = strip["result"]["content"]
            .as_array()
            .is_some_and(|blocks| blocks.iter().any(|b| b["type"] == "image"));
        assert!(has_image, "png returned as image block");

        let bad_strip = client
            .call_tool(
                "capture_win_strip",
                json!({ "id": "snowman_bow", "frames": 5 }),
            )
            .await;
        assert_eq!(bad_strip["result"]["isError"], true, "{bad_strip}");
        assert_eq!(
            bad_strip["result"]["structuredContent"]["error"],
            "invalid frame count `5`; valid counts are: 4, 8, 16"
        );

        let quit = client.call_tool("quit", json!({})).await;
        assert_eq!(quit["result"]["isError"], false, "{quit}");
        server.await.unwrap().unwrap();
    });
}
