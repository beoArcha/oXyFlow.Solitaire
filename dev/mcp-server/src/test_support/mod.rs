//! Shared fakes and JSON-RPC test harness for `build_tests` and `process_tests`.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, ReadHalf, WriteHalf};
use tokio::sync::Notify;

use crate::build::{BinaryStamp, BuildError, BuildRevision, BuiltGame, GameBuilder};
use crate::process::{BoxLocalFuture, GameLauncher, ProcessError, RunningGame};

/// The repository root of this checkout, found from the package's compile-time path.
pub(crate) fn repo_root() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .to_path_buf()
}

pub(crate) enum BuildStep {
    Ready(BuiltGame),
    Failed(String),
    Panic,
    WaitThen(mpsc::Receiver<()>, Box<BuildStep>),
}

pub(crate) struct FakeBuilder {
    steps: Mutex<VecDeque<BuildStep>>,
    started: AtomicUsize,
}

impl FakeBuilder {
    pub(crate) fn new(steps: Vec<BuildStep>) -> Arc<Self> {
        Arc::new(Self {
            steps: Mutex::new(steps.into()),
            started: AtomicUsize::new(0),
        })
    }

    pub(crate) fn started_count(&self) -> usize {
        self.started.load(Ordering::SeqCst)
    }

    fn run_step(step: BuildStep) -> Result<BuiltGame, BuildError> {
        match step {
            BuildStep::Ready(built) => Ok(built),
            BuildStep::Failed(stderr_tail) => Err(BuildError::Failed { stderr_tail }),
            BuildStep::Panic => panic!("injected build panic"),
            BuildStep::WaitThen(rx, next) => {
                let _ = rx.recv().ok();
                Self::run_step(*next)
            }
        }
    }
}

impl GameBuilder for FakeBuilder {
    fn build(&self) -> Result<BuiltGame, BuildError> {
        self.started.fetch_add(1, Ordering::SeqCst);
        let step = self
            .steps
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| BuildStep::Failed("no fake build step left".to_owned()));
        Self::run_step(step)
    }
}

pub(crate) fn built_game(tag: u64, revision: Option<(&str, bool)>) -> BuiltGame {
    BuiltGame {
        binary: PathBuf::from(format!("fake-game-{tag}")),
        stamp: BinaryStamp {
            len: 1000 + tag,
            modified_nanos: Some(u128::from(tag) * 1_000_000),
        },
        revision: revision.map(|(commit, has_changes)| BuildRevision {
            commit: commit.to_owned(),
            has_changes,
        }),
    }
}

pub(crate) type FakeBehavior = Arc<dyn Fn(usize, &Value) -> FakeReply + Send + Sync>;

pub(crate) enum FakeReply {
    Json(Value),
    Exit(&'static str),
    Hang,
    Delay(Duration, Value),
}

pub(crate) struct FakeLauncherState {
    pub launched: AtomicUsize,
    pub live: AtomicUsize,
    pub seen: Mutex<Vec<(usize, Value)>>,
    pub behavior: Mutex<FakeBehavior>,
}

impl FakeLauncherState {
    pub(crate) fn new(behavior: FakeBehavior) -> Arc<Self> {
        Arc::new(Self {
            launched: AtomicUsize::new(0),
            live: AtomicUsize::new(0),
            seen: Mutex::new(Vec::new()),
            behavior: Mutex::new(behavior),
        })
    }

    pub(crate) fn set_behavior(&self, behavior: FakeBehavior) {
        *self.behavior.lock().unwrap() = behavior;
    }

    pub(crate) fn launched(&self) -> usize {
        self.launched.load(Ordering::SeqCst)
    }

    pub(crate) fn live(&self) -> usize {
        self.live.load(Ordering::SeqCst)
    }

    pub(crate) fn seen_commands(&self) -> Vec<(usize, Value)> {
        self.seen.lock().unwrap().clone()
    }
}

pub(crate) struct FakeLauncher {
    state: Arc<FakeLauncherState>,
}

impl FakeLauncher {
    pub(crate) fn new(state: Arc<FakeLauncherState>) -> Box<Self> {
        Box::new(Self { state })
    }
}

impl GameLauncher for FakeLauncher {
    fn launch(
        &self,
        _binary: PathBuf,
    ) -> BoxLocalFuture<'_, Result<Box<dyn RunningGame>, ProcessError>> {
        let state = Arc::clone(&self.state);
        Box::pin(async move {
            let id = state.launched.fetch_add(1, Ordering::SeqCst) + 1;
            state.live.fetch_add(1, Ordering::SeqCst);
            Ok(Box::new(FakeGame {
                id,
                state,
                alive: true,
                released: false,
            }) as Box<dyn RunningGame>)
        })
    }
}

struct FakeGame {
    id: usize,
    state: Arc<FakeLauncherState>,
    alive: bool,
    released: bool,
}

impl FakeGame {
    fn release(&mut self) {
        if !self.released {
            self.released = true;
            self.alive = false;
            self.state.live.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

impl RunningGame for FakeGame {
    fn is_alive(&self) -> bool {
        self.alive
    }

    fn request(
        &mut self,
        command: Value,
        timeout: Duration,
    ) -> BoxLocalFuture<'_, Result<Value, ProcessError>> {
        Box::pin(async move {
            if !self.alive {
                return Err(ProcessError::Exited {
                    detail: "fake game already dead".to_owned(),
                });
            }
            self.state
                .seen
                .lock()
                .unwrap()
                .push((self.id, command.clone()));
            let behavior = Arc::clone(&self.state.behavior.lock().unwrap());
            match behavior(self.id, &command) {
                FakeReply::Json(value) => Ok(value),
                FakeReply::Exit(detail) => {
                    self.release();
                    Err(ProcessError::Exited {
                        detail: detail.to_owned(),
                    })
                }
                FakeReply::Hang => {
                    let wait = Notify::new();
                    drop(tokio::time::timeout(timeout, wait.notified()).await);
                    self.release();
                    Err(ProcessError::TimedOut { limit: timeout })
                }
                FakeReply::Delay(delay, value) => {
                    if tokio::time::timeout(timeout, tokio::time::sleep(delay))
                        .await
                        .is_err()
                    {
                        self.release();
                        return Err(ProcessError::TimedOut { limit: timeout });
                    }
                    Ok(value)
                }
            }
        })
    }

    fn shutdown(&mut self) -> BoxLocalFuture<'_, ()> {
        Box::pin(async move {
            self.release();
        })
    }
}

impl Drop for FakeGame {
    fn drop(&mut self) {
        self.release();
    }
}

pub(crate) fn standard_reply(id: usize, cmd: &Value) -> FakeReply {
    match cmd.get("cmd").and_then(Value::as_str) {
        Some("describe") => FakeReply::Json(json!({
            "frame_id": Value::Null,
            "ok": true,
            "offered": {
                "games": [format!("game-v{id}")],
                "themes": ["dark"],
                "langs": ["en-US"],
                "options": [
                    { "name": "opt_flag", "type": "bool", "games": [format!("game-v{id}")] }
                ]
            },
            "events": [],
            "warnings": [],
        })),
        Some("start") => FakeReply::Json(json!({
            "frame_id": 1,
            "ok": true,
            "state": { "screen": "board", "instance": id },
            "text_frame": format!("board-v{id}"),
            "events": [],
            "warnings": [],
        })),
        Some("export") => FakeReply::Json(json!({
            "frame_id": 2,
            "ok": true,
            "state": { "screen": "board", "instance": id },
            "export": format!("export-v{id}"),
            "events": [],
            "warnings": [],
        })),
        Some("quit") => FakeReply::Json(json!({
            "frame_id": 9,
            "ok": true,
            "state": { "screen": "board", "instance": id },
            "events": [{ "kind": "quit" }],
            "warnings": [],
        })),
        _ => FakeReply::Json(json!({
            "frame_id": 3,
            "ok": true,
            "state": { "screen": "board", "instance": id },
            "text_frame": format!("screen-v{id}"),
            "events": [],
            "warnings": [],
        })),
    }
}

pub(crate) struct McpClient {
    reader: BufReader<ReadHalf<DuplexStream>>,
    writer: WriteHalf<DuplexStream>,
    buffered: HashMap<u64, Value>,
    next_id: u64,
}

impl McpClient {
    pub(crate) fn new(stream: DuplexStream) -> Self {
        let (read_half, write_half) = tokio::io::split(stream);
        Self {
            reader: BufReader::new(read_half),
            writer: write_half,
            buffered: HashMap::new(),
            next_id: 1,
        }
    }

    pub(crate) async fn initialize(&mut self) -> Value {
        let resp = self
            .request(
                "initialize",
                Some(json!({
                    "protocolVersion": "2025-03-26",
                    "capabilities": {},
                    "clientInfo": { "name": "test", "version": "0.1" }
                })),
            )
            .await;
        self.send_raw(&json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }))
        .await;
        resp
    }

    pub(crate) async fn send_request(&mut self, method: &str, params: Option<Value>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let mut msg = json!({ "jsonrpc": "2.0", "id": id, "method": method });
        if let Some(params) = params {
            msg["params"] = params;
        }
        self.send_raw(&msg).await;
        id
    }

    pub(crate) async fn request(&mut self, method: &str, params: Option<Value>) -> Value {
        let id = self.send_request(method, params).await;
        self.recv_id(id).await
    }

    pub(crate) async fn call_tool(&mut self, name: &str, arguments: Value) -> Value {
        self.request(
            "tools/call",
            Some(json!({ "name": name, "arguments": arguments })),
        )
        .await
    }

    pub(crate) async fn send_call_tool(&mut self, name: &str, arguments: Value) -> u64 {
        self.send_request(
            "tools/call",
            Some(json!({ "name": name, "arguments": arguments })),
        )
        .await
    }

    pub(crate) async fn recv_id(&mut self, id: u64) -> Value {
        if let Some(found) = self.buffered.remove(&id) {
            return found;
        }
        loop {
            let mut line = String::new();
            let bytes = self.reader.read_line(&mut line).await.unwrap();
            assert!(bytes > 0, "MCP server closed before answering id {id}");
            let msg: Value = serde_json::from_str(&line).unwrap();
            let msg_id = msg.get("id").and_then(Value::as_u64);
            if msg_id == Some(id) {
                return msg;
            }
            if let Some(other_id) = msg_id {
                self.buffered.insert(other_id, msg);
            }
        }
    }

    /// Whether the answer to `id` already came while another one was awaited.
    pub(crate) fn has_received(&self, id: u64) -> bool {
        self.buffered.contains_key(&id)
    }

    pub(crate) async fn close(mut self) {
        self.writer.shutdown().await.unwrap();
    }

    async fn send_raw(&mut self, message: &Value) {
        let encoded = serde_json::to_string(message).unwrap();
        self.writer.write_all(encoded.as_bytes()).await.unwrap();
        self.writer.write_all(b"\n").await.unwrap();
        self.writer.flush().await.unwrap();
    }
}
