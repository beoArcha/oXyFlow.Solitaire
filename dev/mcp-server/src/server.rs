//! `rmcp` server implementation wired to the managed game session.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CacheScope, CallToolResult, ErrorData, Implementation, ListResourcesResult, ListToolsResult,
    PaginatedRequestParams, ProtocolVersion, ReadResourceRequestParams, ReadResourceResponse,
    ResultType, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{RoleServer, ServerHandler, tool, tool_handler, tool_router};
use serde_json::{Value, json};
use tokio::sync::Notify;

use crate::answers::{
    bridge_result, error_response, error_result, response_is_ok, response_quits, structured_result,
    text_result,
};
use crate::error::McpError;
use crate::managed::ManagedSession;
use crate::offered::{NEW_GAME_TOOL, OfferedNames, apply_offered, offered_fields};
use crate::resources;
use crate::screenshots::{PNG_FORMAT, Screenshots};
use crate::sheets::{FORMAT_RESOURCE_URI, read_format_doc, read_pieces, read_sheet};
use crate::tools::{
    CaptureScreenshotArgs, CaptureWinStripArgs, GetLogsArgs, GetSheetArgs, GetStateArgs,
    GetWinTimelineArgs, ListNamesArgs, MAX_STEP_ACTIONS, NewGameArgs, StepArgs, quit_command,
    screen_command,
};
use crate::win_timeline::{join_win_timeline, run_xtask_timeline};

const SERVER_NAME: &str = "oxysol-mcp";

/// How many bridge responses the `get_logs` ring buffer keeps.
const LOG_CAPACITY: usize = 200;

/// How many log entries `get_logs` returns when `tail` is not named.
const DEFAULT_LOG_TAIL: usize = 50;

#[derive(Clone)]
pub(crate) struct OxysolServer {
    session: Rc<ManagedSession>,
    shutdown: Rc<Notify>,
    offered: Rc<RefCell<Option<OfferedNames>>>,
    logs: Rc<RefCell<VecDeque<Value>>>,
    screenshots: Screenshots,
    repo_root: PathBuf,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl OxysolServer {
    pub(crate) fn new(
        session: Rc<ManagedSession>,
        shutdown: Rc<Notify>,
        offered: Rc<RefCell<Option<OfferedNames>>>,
        repo_root: PathBuf,
    ) -> Result<Self, McpError> {
        let tool_router = Self::tool_router();
        let route = tool_router
            .map
            .get(NEW_GAME_TOOL)
            .ok_or(McpError::MissingTool {
                tool: NEW_GAME_TOOL,
            })?;
        if let Some(initial) = offered.borrow().as_ref() {
            let mut schema = (*route.attr.input_schema).clone();
            apply_offered(&mut schema, initial)?;
        }
        Ok(Self {
            session,
            shutdown,
            offered,
            logs: Rc::new(RefCell::new(VecDeque::new())),
            screenshots: Screenshots::new(),
            repo_root,
            tool_router,
        })
    }

    pub(crate) fn shared_screenshot_folder(&self) -> Rc<RefCell<Option<tempfile::TempDir>>> {
        self.screenshots.folder()
    }

    fn decorate_tool(&self, mut tool: Tool) -> Tool {
        if tool.name == NEW_GAME_TOOL
            && let Some(offered) = self.offered.borrow().as_ref()
            && let Err(err) = apply_offered(Arc::make_mut(&mut tool.input_schema), offered)
        {
            eprintln!("oxysol-mcp: {err}");
        }
        tool
    }

    async fn call_bridge_value(&self, command: Value) -> Value {
        let response = self.session.handle(command).await;
        self.record_log(&response);
        if response_is_ok(&response) && response_quits(&response) {
            self.shutdown.notify_one();
        }
        response
    }

    async fn call_bridge(&self, command: Value) -> CallToolResult {
        bridge_result(self.call_bridge_value(command).await)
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
        name = "list_names",
        description = "List the names the game accepts, taken from the game's own describe response: wins, games, themes, langs and options. Pass kind (\"wins\", \"games\", \"themes\", \"langs\" or \"options\") to return only one list, or omit it for all five. Works before the first new_game; if the game is still building and no cached list exists yet, it says so and asks to be called again. Each win entry gives its id, family, English title, frames count and duration_ms."
    )]
    async fn list_names(&self, Parameters(args): Parameters<ListNamesArgs>) -> CallToolResult {
        let offered = match self.session.offered_names().await {
            Ok(offered) => offered,
            Err(response) => return error_result(response),
        };
        let fields = match offered_fields(&offered, args.kind.as_deref()) {
            Ok(fields) => fields,
            Err(message) => return error_result(error_response(&message)),
        };
        let mut response = serde_json::Map::new();
        response.insert("ok".to_owned(), Value::Bool(true));
        response.insert("frame_id".to_owned(), Value::Null);
        response.insert("events".to_owned(), json!([]));
        response.insert("warnings".to_owned(), json!([]));
        response.extend(fields);
        structured_result(Value::Object(response), false)
    }

    #[tool(
        name = "list_pieces",
        description = "List every entry of assets/audio/manifest.toml in manifest order: music pieces, win cues and sound effects, each with id, kind (music, win or effect), title, tags and, for effects, style. Works before new_game and reads the manifest as text, with no game build. Pass one of the ids to get_sheet."
    )]
    fn list_pieces(&self) -> CallToolResult {
        match read_pieces(&self.repo_root) {
            Ok(pieces) => structured_result(
                json!({
                    "ok": true,
                    "frame_id": Value::Null,
                    "events": [],
                    "warnings": [],
                    "pieces": pieces,
                }),
                false,
            ),
            Err(err) => error_result(error_response(&err.to_string())),
        }
    }

    #[tool(
        name = "get_sheet",
        description = "Return the .mst music sheet source text of one piece by its id from list_pieces, read from the file beside the .mid named in assets/audio/manifest.toml. Only manifest ids are accepted, never a path; an unknown id, a path, an unknown style or an entry without a sheet is answered with a clear error. Music and win pieces have one sheet; an effect has one entry per style, and style picks it (omit style for the first entry in the manifest). The sheet text is in content; the piece metadata is in structuredContent. Call get_sheet_format or read the MCP resource oxysol://docs/mst-format for the meaning of the lines."
    )]
    fn get_sheet(&self, Parameters(args): Parameters<GetSheetArgs>) -> CallToolResult {
        match read_sheet(&self.repo_root, &args.id, args.style.as_deref()) {
            Ok(source) => {
                let piece = match serde_json::to_value(&source.piece) {
                    Ok(piece) => piece,
                    Err(err) => {
                        return error_result(error_response(&format!(
                            "cannot serialize the piece metadata: {err}"
                        )));
                    }
                };
                structured_result_with_text(source.text, piece)
            }
            Err(err) => error_result(error_response(&err.to_string())),
        }
    }

    #[tool(
        name = "get_sheet_format",
        description = "Return the explanation of the .mst music sheet format as text: how to read a sheet (headers, parts, a section, a bar and a note) first, then the whole format reference. The same text is served as the MCP resource oxysol://docs/mst-format; this tool is for clients without resources. It reads docs/tech/architecture/mst.md as text and works before new_game."
    )]
    fn get_sheet_format(&self) -> CallToolResult {
        match read_format_doc(&self.repo_root) {
            Ok(text) => text_result(
                json!({
                    "ok": true,
                    "frame_id": Value::Null,
                    "events": [],
                    "warnings": [],
                    "resource": FORMAT_RESOURCE_URI,
                }),
                text,
            ),
            Err(err) => error_result(error_response(&err.to_string())),
        }
    }

    #[tool(
        name = "get_win_timeline",
        description = "Join one win celebration's animation frames (from the game's describe response) with its music sheet timeline (from cargo xtask mst timeline) on a single millisecond axis. Pass id from list_names with kind \"wins\", and optionally at_ms to ask for the picture frame, section, bar, beat and playing parts at that moment. Runs xtask asynchronously without blocking or changing a running game."
    )]
    async fn get_win_timeline(
        &self,
        Parameters(args): Parameters<GetWinTimelineArgs>,
    ) -> CallToolResult {
        let offered = match self.session.offered_names().await {
            Ok(offered) => offered,
            Err(response) => return error_result(response),
        };
        let Some(win) = offered.wins.iter().find(|entry| entry.id == args.id) else {
            let valid = offered
                .wins
                .iter()
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            return error_result(error_response(&format!(
                "unknown win `{}`; valid wins are: {valid}",
                args.id
            )));
        };
        let timeline = match run_xtask_timeline(&self.repo_root, &args.id).await {
            Ok(timeline) => timeline,
            Err(message) => return error_result(error_response(&message)),
        };
        let joined = match join_win_timeline(win, &timeline, args.at_ms) {
            Ok(joined) => joined,
            Err(message) => return error_result(error_response(&message)),
        };
        structured_result(
            json!({
                "ok": true,
                "frame_id": Value::Null,
                "events": [],
                "warnings": [],
                "win_timeline": joined,
            }),
            false,
        )
    }

    #[tool(
        name = "new_game",
        description = "Start or restart the headless oXySol session (main menu or a dealt solitaire game) and return the state (screen, focus, overlay, game stats), the text frame, frame_id, events and warnings. All arguments are optional; cols and rows default to 120x40 cells. Set reduced_motion to true to show animations such as win celebrations already finished on their final static picture."
    )]
    async fn new_game(&self, Parameters(args): Parameters<NewGameArgs>) -> CallToolResult {
        self.call_bridge(args.into_bridge_command()).await
    }

    #[tool(
        name = "step",
        description = "Run one action or a short batch of 1 to 32 actions (key, play, win, mouse, action, resize, tick) on the session, in order, and return the latest state and warnings (and, when include_text is set, the text frame of the last action). Stops at the first failed action and reports its index in failed_action_index. A mouse action takes its place as target, the id of one of the targets listed in the state (state.targets, each with its id, kind and cell; the list holds for that frame), or as x and y, 0-based terminal cells (x = column, y = row); mouse actions are move, down, up, click, double_click, right_click, drag (from and to name its two targets, in place of x,y and to_x,to_y), scroll_up and scroll_down; a button held by down (button left, right or middle) makes move drag until up or new_game; the wheel zooms the board with the ctrl modifier; resize cols/rows are cells; tick ms is milliseconds of virtual time; an action opens a menu entry or a settings tab by an id from the state's actions list, by the same keys a player presses. play takes one move code from the legal_moves of get_state and plays it exactly as the player would (counters, sounds, save, undo and the win screen included); a code holds only for the position it was listed for, so ask get_state again after a move. A refused code is an error that changes nothing. win opens the real win screen for a celebration id over the running game without winning it (list valid ids with list_names using kind \"wins\"); it starts on frame 0 (or the finished picture when new_game set reduced_motion to true), advances with tick (ms in virtual milliseconds), skips while animating or closes once finished with key \"Esc\", and can be viewed with capture_screenshot. Any win refusal from the game (such as an unknown id with valid ids, no running game, small terminal or open window) is returned unchanged."
    )]
    async fn step(&self, Parameters(args): Parameters<StepArgs>) -> CallToolResult {
        if args.actions.is_empty() {
            return error_result(error_response("step requires at least one action"));
        }
        if args.actions.len() > MAX_STEP_ACTIONS {
            return error_result(error_response(&format!(
                "step accepts at most {MAX_STEP_ACTIONS} actions, got {}",
                args.actions.len()
            )));
        }
        let include_text = args.include_text.unwrap_or(false);
        let last_index = args.actions.len() - 1;
        let commands: Vec<Value> = args
            .actions
            .into_iter()
            .enumerate()
            .map(|(index, action)| action.into_bridge_command(index == last_index, include_text))
            .collect();
        let responses = self.session.handle_step(commands).await;
        let mut latest = Value::Null;
        for (index, response) in responses.into_iter().enumerate() {
            self.record_log(&response);
            if response_is_ok(&response) && response_quits(&response) {
                self.shutdown.notify_one();
            }
            if !response_is_ok(&response) {
                let mut failed = response;
                if let Some(object) = failed.as_object_mut() {
                    object.insert("failed_action_index".to_owned(), Value::from(index));
                }
                return error_result(failed);
            }
            latest = response;
        }
        bridge_result(latest)
    }

    #[tool(
        name = "capture_screenshot",
        description = "Capture the current frame as a PNG image (format \"png\" only, the default) without advancing the frame: returns the PNG as MCP image content, the written file path and pixel size in images[0], and the current state with its warnings. When pointer is true, draws a two-tone outline around the cell of the last mouse event without changing the screen buffer or state (no mark is drawn before any mouse event or if the last cell lies outside the frame after a resize). The file is written under a private temp folder with a random name, removed when the server ends."
    )]
    async fn capture_screenshot(
        &self,
        Parameters(args): Parameters<CaptureScreenshotArgs>,
    ) -> CallToolResult {
        let format = args.format.as_deref().unwrap_or(PNG_FORMAT);
        if !format.eq_ignore_ascii_case(PNG_FORMAT) {
            return error_result(error_response(&format!(
                "capture_screenshot supports only \"{PNG_FORMAT}\", got \"{format}\""
            )));
        }
        let png_path = match self.screenshots.next_screenshot_path() {
            Ok(path) => path,
            Err(message) => {
                return error_result(error_response(&message));
            }
        };
        let png_path_text = png_path.to_string_lossy().into_owned();
        let response = self
            .call_bridge_value(args.into_bridge_command(png_path_text))
            .await;
        self.screenshots.png_image_result(response, png_path)
    }

    #[tool(
        name = "capture_win_strip",
        description = "Render a win celebration as one film-strip image (4, 8 or 16 frames, default 8) in reading order, with the first and last frame always included and each frame labelled with its number and time in milliseconds. Draws only the win screen using the session's theme, colors, ASCII mode, language and reduced_motion without changing the game state, frame_id, clock, picker or sound; works on any screen after new_game. Returns the PNG as MCP image content and both the SVG and PNG file paths and sizes in images (written under a private temp folder removed when the server ends). Any refusal from the game (such as an unknown id or invalid frames count) is returned unchanged."
    )]
    async fn capture_win_strip(
        &self,
        Parameters(args): Parameters<CaptureWinStripArgs>,
    ) -> CallToolResult {
        let (svg_path, png_path) = match self.screenshots.next_strip_paths() {
            Ok(paths) => paths,
            Err(message) => return error_result(error_response(&message)),
        };
        let svg_text = svg_path.to_string_lossy().into_owned();
        let png_text = png_path.to_string_lossy().into_owned();
        let response = self
            .call_bridge_value(args.into_bridge_command(svg_text, png_text))
            .await;
        self.screenshots.png_image_result(response, png_path)
    }

    #[tool(
        name = "get_state",
        description = "Return the export of the game being played as text content, with the state, frame_id and warnings in the structured result, without advancing the frame. view \"player\" (the default) hides face-down cards, the stock order, the seed and the move history; view \"full\" shows everything and is only sent on request. The structured state still names the seed, as in every other tool. format \"json\" (the default) or \"toml\". legal_moves lists the moves the rules allow now, as codes of piles and cards (S, T2-T5x3, W-P4.2); step with the play action and one of those codes plays it. A code holds only for the position it was listed for, so ask get_state again after a move. Clicking the cards in the text frame still works (click the source card, then the target pile; the stock turn is one step key \"s\")."
    )]
    async fn get_state(&self, Parameters(args): Parameters<GetStateArgs>) -> CallToolResult {
        if let Err(message) = args.validate() {
            return error_result(error_response(&message));
        }
        self.bridge_text_result(
            args.into_bridge_command(),
            "export",
            "bridge response to `export` carries no export text",
        )
        .await
    }

    #[tool(
        name = "get_screen",
        description = "Return the current screen as text content, with the state, frame_id and warnings in the structured result, without advancing the frame. Ask for it to read the words, focus or dialogs between steps; ask for get_state for the export of the game (every pile, the legal moves and the counters), and for capture_screenshot when the look of the screen matters, not its words."
    )]
    async fn get_screen(&self) -> CallToolResult {
        self.bridge_text_result(
            screen_command(),
            "text_frame",
            "bridge response to `snapshot` carries no text frame",
        )
        .await
    }

    async fn bridge_text_result(
        &self,
        command: Value,
        field: &str,
        missing_message: &str,
    ) -> CallToolResult {
        let response = self.call_bridge_value(command).await;
        if !response_is_ok(&response) {
            return error_result(response);
        }
        let Some(text) = response
            .get(field)
            .and_then(Value::as_str)
            .map(str::to_owned)
        else {
            return error_result(error_response(missing_message));
        };
        let mut structured = response;
        if let Some(object) = structured.as_object_mut() {
            object.remove(field);
        }
        text_result(structured, text)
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
        structured_result(
            json!({
                "ok": true,
                "frame_id": entries.last().and_then(|e| e.get("frame_id")).cloned().unwrap_or(Value::Null),
                "count": count,
                "logs": entries,
                "events": [],
                "warnings": [],
            }),
            false,
        )
    }

    #[tool(
        name = "quit",
        description = "End the oXySol session cleanly and stop the MCP server: the process exits after this call, so call new_game in a new process to play again. Returns the final state and the quit event."
    )]
    async fn quit(&self) -> CallToolResult {
        let response = self.call_bridge_value(quit_command()).await;
        if response_is_ok(&response) {
            self.shutdown.notify_one();
        }
        bridge_result(response)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for OxysolServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
        .with_server_info(Implementation::new(SERVER_NAME, env!("CARGO_PKG_VERSION")))
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        rmcp::handler::server::common::reject_cursor(request.as_ref())?;
        let supports_cache_hints = context
            .protocol_version()
            .is_some_and(|version| version >= ProtocolVersion::V_2026_07_28);
        let tools = self
            .tool_router
            .list_all()
            .into_iter()
            .map(|tool| self.decorate_tool(tool))
            .collect();
        Ok(ListToolsResult {
            result_type: Some(ResultType::COMPLETE),
            tools,
            meta: None,
            next_cursor: None,
            ttl_ms: supports_cache_hints.then_some(0),
            cache_scope: supports_cache_hints.then_some(CacheScope::Public),
        })
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.tool_router
            .get(name)
            .cloned()
            .map(|tool| self.decorate_tool(tool))
    }

    async fn list_resources(
        &self,
        request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        rmcp::handler::server::common::reject_cursor(request.as_ref())?;
        Ok(resources::list())
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        resources::read(&self.repo_root, &request.uri)
    }
}

fn structured_result_with_text(text: String, piece: Value) -> CallToolResult {
    let mut structured = json!({
        "ok": true,
        "frame_id": Value::Null,
        "events": [],
        "warnings": [],
    });
    if let Some(object) = structured.as_object_mut() {
        object.insert("piece".to_owned(), piece);
    }
    text_result(structured, text)
}
