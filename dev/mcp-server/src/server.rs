//! `rmcp` server implementation wired to an injected [`BridgeHandler`].

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig};
use rmcp::service::QuitReason;
use rmcp::transport::{IntoTransport, stdio};
use rmcp::{ServerHandler, serve_server, tool, tool_handler, tool_router};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::runtime::Builder;
use tokio::sync::Notify;
use tokio::task::LocalSet;

use crate::BridgeHandler;
use crate::error::McpError;
use crate::offered::{NEW_GAME_TOOL, OfferedNames, apply_offered};
use crate::tools::{
    CaptureScreenshotArgs, GetLogsArgs, GetStateArgs, MAX_STEP_ACTIONS, NewGameArgs, StepArgs,
    quit_command, screen_command,
};

const SERVER_NAME: &str = "oxysol-mcp";

/// Prefix of the random screenshot folder name created by `tempfile`.
const SCREENSHOT_FOLDER_PREFIX: &str = "oxysol-mcp-";

/// How many bridge responses the `get_logs` ring buffer keeps.
const LOG_CAPACITY: usize = 200;

/// How many log entries `get_logs` returns when `tail` is not named.
const DEFAULT_LOG_TAIL: usize = 50;

/// The MIME type of a captured PNG.
const PNG_MIME_TYPE: &str = "image/png";

/// The only screenshot format the tool supports.
const PNG_FORMAT: &str = "png";

#[derive(Clone)]
pub(crate) struct OxysolServer {
    handler: Rc<RefCell<dyn BridgeHandler>>,
    shutdown: Rc<Notify>,
    logs: Rc<RefCell<VecDeque<Value>>>,
    screenshots: Rc<Cell<usize>>,
    screenshot_folder: Rc<RefCell<Option<TempDir>>>,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl OxysolServer {
    pub(crate) fn new(
        handler: Rc<RefCell<dyn BridgeHandler>>,
        shutdown: Rc<Notify>,
        offered: &OfferedNames,
    ) -> Result<Self, McpError> {
        let mut tool_router = Self::tool_router();
        apply_offered_to_router(&mut tool_router, offered)?;
        Ok(Self {
            handler,
            shutdown,
            logs: Rc::new(RefCell::new(VecDeque::new())),
            screenshots: Rc::new(Cell::new(0)),
            screenshot_folder: Rc::new(RefCell::new(None)),
            tool_router,
        })
    }

    pub(crate) fn shared_screenshot_folder(&self) -> Rc<RefCell<Option<TempDir>>> {
        Rc::clone(&self.screenshot_folder)
    }

    fn call_bridge_value(&self, command: Value) -> Value {
        let response = self.handler.borrow_mut().handle(command);
        self.record_log(&response);
        if response_is_ok(&response) && response_quits(&response) {
            self.shutdown.notify_one();
        }
        response
    }

    fn call_bridge(&self, command: Value) -> CallToolResult {
        bridge_result(self.call_bridge_value(command))
    }

    fn record_log(&self, response: &Value) {
        let entry = json!({
            "frame_id": response.get("frame_id").cloned().unwrap_or(Value::Null),
            "error": response.get("error").cloned().unwrap_or(Value::Null),
            "events": response.get("events").cloned().unwrap_or_else(|| json!([])),
            "warnings": response.get("warnings").cloned().unwrap_or_else(|| json!([])),
        });
        let mut logs = self.logs.borrow_mut();
        logs.push_back(entry);
        while logs.len() > LOG_CAPACITY {
            logs.pop_front();
        }
    }

    #[tool(
        name = "new_game",
        description = "Start or restart the headless oXySol session (main menu or a dealt solitaire game) and return the state (screen, focus, overlay, game stats), the text frame, frame_id, events and warnings. All arguments are optional; cols and rows default to 120x40 cells."
    )]
    fn new_game(&self, Parameters(args): Parameters<NewGameArgs>) -> CallToolResult {
        self.call_bridge(args.into_bridge_command())
    }

    #[tool(
        name = "step",
        description = "Run one action or a short batch of 1 to 32 actions (key, play, mouse, action, resize, tick) on the session, in order, and return the latest state and warnings (and, when include_text is set, the text frame of the last action). Stops at the first failed action and reports its index in failed_action_index. Mouse x and y are 0-based terminal cells (x = column, y = row); resize cols/rows are cells; tick ms is milliseconds of virtual time; an action opens a menu entry or a settings tab by an id from the state's actions list, by the same keys a player presses. play takes one move code from the legal_moves of get_state and plays it exactly as the player would (counters, sounds, save, undo and the win screen included); a code holds only for the position it was listed for, so ask get_state again after a move. A refused code is an error that changes nothing."
    )]
    fn step(&self, Parameters(args): Parameters<StepArgs>) -> CallToolResult {
        if args.actions.is_empty() {
            return CallToolResult::structured_error(error_response(
                "step requires at least one action",
            ));
        }
        if args.actions.len() > MAX_STEP_ACTIONS {
            return CallToolResult::structured_error(error_response(&format!(
                "step accepts at most {MAX_STEP_ACTIONS} actions, got {}",
                args.actions.len()
            )));
        }
        let include_text = args.include_text.unwrap_or(false);
        let last_index = args.actions.len() - 1;
        let mut latest = Value::Null;
        for (index, action) in args.actions.into_iter().enumerate() {
            let is_last = index == last_index;
            let response =
                self.call_bridge_value(action.into_bridge_command(is_last, include_text));
            if !response_is_ok(&response) {
                let mut failed = response;
                if let Some(object) = failed.as_object_mut() {
                    object.insert("failed_action_index".to_owned(), Value::from(index));
                }
                return CallToolResult::structured_error(failed);
            }
            latest = response;
        }
        bridge_result(latest)
    }

    #[tool(
        name = "capture_screenshot",
        description = "Capture the current frame as a PNG image (format \"png\" only, the default) without advancing the frame: returns the PNG as MCP image content, the written file path and pixel size in images[0], and the current state with its warnings. The file is written under a private temp folder with a random name, removed when the server ends."
    )]
    fn capture_screenshot(
        &self,
        Parameters(args): Parameters<CaptureScreenshotArgs>,
    ) -> CallToolResult {
        let format = args.format.as_deref().unwrap_or(PNG_FORMAT);
        if !format.eq_ignore_ascii_case(PNG_FORMAT) {
            return CallToolResult::structured_error(error_response(&format!(
                "capture_screenshot supports only \"{PNG_FORMAT}\", got \"{format}\""
            )));
        }
        let png_path = match self.next_screenshot_path() {
            Ok(path) => path,
            Err(message) => {
                return CallToolResult::structured_error(error_response(&message));
            }
        };
        let png_path_text = png_path.to_string_lossy().into_owned();
        let response = self.call_bridge_value(args.into_bridge_command(png_path_text));
        if !response_is_ok(&response) {
            return CallToolResult::structured_error(response);
        }
        let written = response
            .get("images")
            .and_then(Value::as_array)
            .and_then(|images| images.first())
            .and_then(|image| image.get("path"))
            .and_then(Value::as_str)
            .map(PathBuf::from)
            .unwrap_or(png_path);
        let png_bytes = match std::fs::read(&written) {
            Ok(bytes) => bytes,
            Err(err) => {
                return CallToolResult::structured_error(error_response(&format!(
                    "cannot read the captured PNG at {}: {err}",
                    written.display()
                )));
            }
        };
        let mut result = CallToolResult::structured(response);
        result.content.push(ContentBlock::image(
            BASE64_STANDARD.encode(png_bytes),
            PNG_MIME_TYPE,
        ));
        result
    }

    #[tool(
        name = "get_state",
        description = "Return the export of the game being played as text content, with the state, frame_id and warnings in the structured result, without advancing the frame. view \"player\" (the default) hides face-down cards, the stock order, the seed and the move history; view \"full\" shows everything and is only sent on request. The structured state still names the seed, as in every other tool. format \"json\" (the default) or \"toml\". legal_moves lists the moves the rules allow now, as codes of piles and cards (S, T2-T5x3, W-P4.2); step with the play action and one of those codes plays it. A code holds only for the position it was listed for, so ask get_state again after a move. Clicking the cards in the text frame still works (click the source card, then the target pile; the stock turn is one step key \"s\")."
    )]
    fn get_state(&self, Parameters(args): Parameters<GetStateArgs>) -> CallToolResult {
        if let Err(message) = args.validate() {
            return CallToolResult::structured_error(error_response(&message));
        }
        self.bridge_text_result(
            args.into_bridge_command(),
            "export",
            "bridge response to `export` carries no export text",
        )
    }

    #[tool(
        name = "get_screen",
        description = "Return the current screen as text content, with the state, frame_id and warnings in the structured result, without advancing the frame. Ask for it to read the words, focus or dialogs between steps; ask for get_state for the export of the game (every pile, the legal moves and the counters), and for capture_screenshot when the look of the screen matters, not its words."
    )]
    fn get_screen(&self) -> CallToolResult {
        self.bridge_text_result(
            screen_command(),
            "text_frame",
            "bridge response to `snapshot` carries no text frame",
        )
    }

    fn bridge_text_result(
        &self,
        command: Value,
        field: &str,
        missing_message: &str,
    ) -> CallToolResult {
        let response = self.call_bridge_value(command);
        if !response_is_ok(&response) {
            return CallToolResult::structured_error(response);
        }
        let Some(text) = response
            .get(field)
            .and_then(Value::as_str)
            .map(str::to_owned)
        else {
            return CallToolResult::structured_error(error_response(missing_message));
        };
        let mut structured = response;
        if let Some(object) = structured.as_object_mut() {
            object.remove(field);
        }
        let mut result = CallToolResult::structured(structured);
        result.content = vec![ContentBlock::text(text)];
        result
    }

    #[tool(
        name = "get_logs",
        description = "Return the last tail bridge responses recorded by this server (the server keeps the most recent 200 responses; each entry has frame_id, events, warnings, error); with warnings_only, only responses that carried warnings. These are bridge responses, not --dev-log file lines."
    )]
    fn get_logs(&self, Parameters(args): Parameters<GetLogsArgs>) -> CallToolResult {
        let warnings_only = args.warnings_only.unwrap_or(false);
        let logs = self.logs.borrow();
        let mut entries: Vec<Value> = logs
            .iter()
            .filter(|entry| {
                !warnings_only
                    || entry
                        .get("warnings")
                        .and_then(Value::as_array)
                        .is_some_and(|warnings| !warnings.is_empty())
            })
            .cloned()
            .collect();
        let tail = args.tail.unwrap_or(DEFAULT_LOG_TAIL);
        let skip = entries.len().saturating_sub(tail);
        entries.drain(..skip);
        let count = entries.len();
        CallToolResult::structured(json!({
            "ok": true,
            "frame_id": entries.last().and_then(|e| e.get("frame_id")).cloned().unwrap_or(Value::Null),
            "count": count,
            "logs": entries,
            "events": [],
            "warnings": [],
        }))
    }

    #[tool(
        name = "quit",
        description = "End the oXySol session cleanly and stop the MCP server: the process exits after this call, so call new_game in a new process to play again. Returns the final state and the quit event."
    )]
    fn quit(&self) -> CallToolResult {
        let response = self.call_bridge_value(quit_command());
        if response_is_ok(&response) {
            self.shutdown.notify_one();
        }
        bridge_result(response)
    }

    fn next_screenshot_path(&self) -> Result<PathBuf, String> {
        let folder = self.ensure_screenshot_folder()?;
        let number = self.screenshots.get() + 1;
        self.screenshots.set(number);
        Ok(folder.join(format!("screenshot-{number}.png")))
    }

    fn ensure_screenshot_folder(&self) -> Result<PathBuf, String> {
        let mut slot = self.screenshot_folder.borrow_mut();
        if slot.is_none() {
            let created = tempfile::Builder::new()
                .prefix(SCREENSHOT_FOLDER_PREFIX)
                .tempdir()
                .map_err(|err| format!("cannot create a screenshot folder: {err}"))?;
            *slot = Some(created);
        }
        match slot.as_ref() {
            Some(dir) => Ok(dir.path().to_path_buf()),
            None => Err("cannot create a screenshot folder in the temp directory".to_owned()),
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for OxysolServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(SERVER_NAME, env!("CARGO_PKG_VERSION")))
    }
}

fn bridge_result(response: Value) -> CallToolResult {
    if response_is_ok(&response) {
        CallToolResult::structured(response)
    } else {
        CallToolResult::structured_error(response)
    }
}

fn response_is_ok(response: &Value) -> bool {
    response.get("ok").and_then(Value::as_bool).unwrap_or(false)
}

fn response_quits(response: &Value) -> bool {
    let Some(events) = response.get("events").and_then(Value::as_array) else {
        return false;
    };
    events
        .iter()
        .any(|event| event.get("kind").and_then(Value::as_str) == Some("quit"))
}

fn remove_screenshot_folder(slot: &Rc<RefCell<Option<TempDir>>>) -> Result<(), McpError> {
    let folder = slot.borrow_mut().take();
    match folder {
        None => Ok(()),
        Some(dir) => dir.close().map_err(McpError::ScreenshotCleanup),
    }
}

fn error_response(message: &str) -> Value {
    json!({
        "frame_id": Value::Null,
        "ok": false,
        "error": message,
        "events": [],
        "warnings": [],
    })
}

fn apply_offered_to_router(
    router: &mut ToolRouter<OxysolServer>,
    offered: &OfferedNames,
) -> Result<(), McpError> {
    let route = router
        .map
        .get_mut(NEW_GAME_TOOL)
        .ok_or(McpError::MissingTool {
            tool: NEW_GAME_TOOL,
        })?;
    apply_offered(
        std::sync::Arc::make_mut(&mut route.attr.input_schema),
        offered,
    )
}

/// Maps how `running.waiting()` ended to the server outcome: a clean close or cancellation is
/// success; a failed server task is a typed error.
pub(crate) fn serve_outcome(
    reason: Result<QuitReason, tokio::task::JoinError>,
) -> Result<(), McpError> {
    match reason {
        Ok(QuitReason::JoinError(err)) => Err(McpError::Task(err)),
        Ok(_) => Ok(()),
        Err(err) => Err(McpError::Task(err)),
    }
}

/// Runs the MCP server over `stdin` and `stdout` until `quit` or end of input, offering
/// `offered` as the allowed `new_game` values in its input schema.
pub fn serve_stdio<H>(handler: H, offered: OfferedNames) -> Result<(), McpError>
where
    H: BridgeHandler + 'static,
{
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(McpError::Runtime)?;
    let local = LocalSet::new();
    let result = local.block_on(&runtime, serve_transport(handler, offered, stdio()));
    runtime.shutdown_background();
    result
}

pub(crate) async fn serve_transport<H, T, E, A>(
    handler: H,
    offered: OfferedNames,
    transport: T,
) -> Result<(), McpError>
where
    H: BridgeHandler + 'static,
    T: IntoTransport<rmcp::RoleServer, E, A>,
    E: std::error::Error + Send + Sync + 'static,
{
    let shutdown = Rc::new(Notify::new());
    let server = OxysolServer::new(
        Rc::new(RefCell::new(handler)),
        Rc::clone(&shutdown),
        &offered,
    )?;
    let folder = server.shared_screenshot_folder();
    let running = serve_server(server, transport)
        .await
        .map_err(|err| McpError::Initialize(Box::new(err)))?;
    let cancel = running.cancellation_token();
    tokio::task::spawn_local(async move {
        shutdown.notified().await;
        cancel.cancel();
    });
    let outcome = serve_outcome(running.waiting().await);
    outcome.and(remove_screenshot_folder(&folder))
}
