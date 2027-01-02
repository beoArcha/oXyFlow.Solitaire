//! Tool parameter definitions and bridge-command conversions.
//!
//! Adding a tool that maps to one bridge command is a copy of [`NewGameArgs`] plus one
//! `#[tool(...)]` method on the server calling `call_bridge`.

use rmcp::schemars;
use serde::Deserialize;
use serde_json::{Map, Value};

/// The most actions one `step` call may batch.
pub(crate) const MAX_STEP_ACTIONS: usize = 32;

/// Parameters of the `new_game` MCP tool, mapped to the bridge `start` command.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct NewGameArgs {
    /// Terminal width in columns (default 120).
    pub cols: Option<u16>,
    /// Terminal height in rows (default 40).
    pub rows: Option<u16>,
    /// Game to start: the main menu (the default) or a variant slug. An unknown name is answered with the valid ones.
    pub game: Option<String>,
    /// Optional RNG seed for deterministic deals.
    pub seed: Option<u64>,
    /// The day the session starts on, `YYYY-MM-DD`; the virtual clock starts at its midnight (UTC) and the seasons follow it. Without a date the main menu offers no season.
    pub date: Option<String>,
    /// Rule options of the game, by their saved name and value; known names and values from the last build appear in the descriptions when available, and any name is forwarded to the game. An unknown option or one the game does not take is an error that names the ones it does.
    pub options: Option<Map<String, Value>>,
    /// Whether undo and redo are allowed in the game (default true).
    pub undo: Option<bool>,
    /// Theme to start with (a built-in default when omitted). An unknown name is answered with the valid ones.
    pub theme: Option<String>,
    /// Interface language to start with (the source locale when omitted). An unknown name is answered with the valid ones.
    pub lang: Option<String>,
    /// Draw cards with ASCII characters only.
    pub ascii: Option<bool>,
    /// Color depth of the terminal: `"truecolor"` (the default), `"256"`, `"16"` or `"auto"`.
    pub colors: Option<String>,
    /// Whether the session has a simulated sound output, so that the sound controls work; nothing is heard (default false: no sound device).
    pub sound: Option<bool>,
    /// Show animations (such as win celebrations) already finished on their final static picture (default false).
    pub reduced_motion: Option<bool>,
}

impl NewGameArgs {
    /// Builds the bridge `start` JSON command with state and text frame enabled.
    pub(crate) fn into_bridge_command(self) -> Value {
        let mut map = Map::new();
        map.insert("cmd".to_owned(), Value::String("start".to_owned()));
        map.insert("include_text".to_owned(), Value::Bool(true));
        map.insert("include_state".to_owned(), Value::Bool(true));
        insert_opt(&mut map, "cols", self.cols);
        insert_opt(&mut map, "rows", self.rows);
        insert_opt(&mut map, "game", self.game);
        insert_opt(&mut map, "seed", self.seed);
        insert_opt(&mut map, "date", self.date);
        insert_opt(&mut map, "options", self.options.map(Value::Object));
        insert_opt(&mut map, "undo", self.undo);
        insert_opt(&mut map, "theme", self.theme);
        insert_opt(&mut map, "lang", self.lang);
        insert_opt(&mut map, "ascii", self.ascii);
        insert_opt(&mut map, "colors", self.colors);
        insert_opt(&mut map, "sound", self.sound);
        insert_opt(&mut map, "reduced_motion", self.reduced_motion);
        Value::Object(map)
    }
}

/// Parameters of the `step` MCP tool: one action or a short batch, run in order.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct StepArgs {
    /// The actions to run, in order (1 to 32 actions).
    pub actions: Vec<StepAction>,
    /// Include the text frame of the last action (default `false`).
    pub include_text: Option<bool>,
}

/// One `step` action, mapped to one bridge command (`key`, `play`, `win`, `mouse`, `action`, `resize`
/// or `tick`).
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StepAction {
    /// A key event; `key` is a named key or one character.
    Key {
        /// Named keys: `Enter`, `Esc`, `Tab`, `BackTab`, `Space`, `Backspace`, `Up`, `Down`, `Left`, `Right`, `Home`, `End`, `PageUp`, `PageDown`, `Delete`, `Insert`, `F1` to `F12`, or a single character (an upper-case letter is sent with Shift).
        key: String,
        /// Key modifiers: `"shift"`, `"ctrl"`, `"alt"` (default none).
        modifiers: Option<Vec<String>>,
    },
    /// One move by its code, played as the player's own move.
    Play {
        /// A move code from the `legal_moves` of `get_state` at this position (for example `S`, `T2-T5x3` or `W-P4.2`). A code holds for the position it was listed for; ask `get_state` again after every move.
        code: String,
    },
    /// Open the real win screen for a celebration id over the running game, without winning it.
    Win {
        /// Celebration id from `list_names` with `kind: "wins"`. Opens on frame 0 (or the final static picture when `new_game` set `reduced_motion` to true). Advance with `tick`, skip while animating or close once finished with `key: "Esc"`, and capture with `capture_screenshot`. An unknown id is answered with the valid ones.
        id: String,
    },
    /// A mouse event on a named target or at cell coordinates.
    Mouse {
        /// `"move"` (a drag while a button is held by `down`), `"down"`, `"up"`, `"click"`, `"double_click"`, `"right_click"`, `"drag"` (left button from `from` or `x`,`y` to `to` or `to_x`,`to_y`, through the cells between), `"scroll_up"` or `"scroll_down"`.
        action: String,
        /// What to click, by its `id` in the `targets` of the state (for example `T3`, `KH`, `settings` or `close`), instead of `x` and `y`. The list holds for the frame it came with. Not for `drag`.
        target: Option<String>,
        /// Target where a `drag` starts, instead of `x` and `y`.
        from: Option<String>,
        /// Target where a `drag` ends, instead of `to_x` and `to_y`.
        to: Option<String>,
        /// Column of the event, 0-based from the left edge.
        x: Option<u16>,
        /// Row of the event, 0-based from the top edge.
        y: Option<u16>,
        /// Column where a `drag` ends.
        to_x: Option<u16>,
        /// Row where a `drag` ends.
        to_y: Option<u16>,
        /// `"left"` (default), `"right"` or `"middle"`; only for `down` and `up`.
        button: Option<String>,
        /// Key modifiers held during the event (default none).
        modifiers: Option<Vec<String>>,
    },
    /// A menu entry or a settings tab, opened by the keys the player presses.
    Action {
        /// The id of the entry, from the `actions` of the state the bridge returns.
        id: String,
    },
    /// Resize the terminal grid.
    Resize {
        /// New width in columns.
        cols: u16,
        /// New height in rows.
        rows: u16,
    },
    /// Advance the virtual clock.
    Tick {
        /// Milliseconds of virtual time (default 0).
        ms: Option<u64>,
    },
}

impl StepAction {
    /// Builds the bridge JSON command for this action. Only the last action of a batch
    /// carries state (and, when asked, the text frame); earlier ones carry neither.
    pub(crate) fn into_bridge_command(self, is_last: bool, include_text: bool) -> Value {
        let mut map = Map::new();
        map.insert("include_state".to_owned(), Value::Bool(is_last));
        map.insert(
            "include_text".to_owned(),
            Value::Bool(is_last && include_text),
        );
        match self {
            Self::Key { key, modifiers } => {
                map.insert("cmd".to_owned(), Value::String("key".to_owned()));
                map.insert("key".to_owned(), Value::String(key));
                insert_opt(&mut map, "modifiers", modifiers);
            }
            Self::Play { code } => {
                map.insert("cmd".to_owned(), Value::String("play".to_owned()));
                map.insert("code".to_owned(), Value::String(code));
            }
            Self::Win { id } => {
                map.insert("cmd".to_owned(), Value::String("win".to_owned()));
                map.insert("id".to_owned(), Value::String(id));
            }
            Self::Mouse {
                action,
                target,
                from,
                to,
                x,
                y,
                to_x,
                to_y,
                button,
                modifiers,
            } => {
                map.insert("cmd".to_owned(), Value::String("mouse".to_owned()));
                map.insert("action".to_owned(), Value::String(action));
                insert_opt(&mut map, "target", target);
                insert_opt(&mut map, "from", from);
                insert_opt(&mut map, "to", to);
                insert_opt(&mut map, "x", x);
                insert_opt(&mut map, "y", y);
                insert_opt(&mut map, "to_x", to_x);
                insert_opt(&mut map, "to_y", to_y);
                insert_opt(&mut map, "button", button);
                insert_opt(&mut map, "modifiers", modifiers);
            }
            Self::Action { id } => {
                map.insert("cmd".to_owned(), Value::String("action".to_owned()));
                map.insert("id".to_owned(), Value::String(id));
            }
            Self::Resize { cols, rows } => {
                map.insert("cmd".to_owned(), Value::String("resize".to_owned()));
                map.insert("cols".to_owned(), Value::from(cols));
                map.insert("rows".to_owned(), Value::from(rows));
            }
            Self::Tick { ms } => {
                map.insert("cmd".to_owned(), Value::String("tick".to_owned()));
                insert_opt(&mut map, "ms", ms);
            }
        }
        Value::Object(map)
    }
}

/// Parameters of the `capture_screenshot` MCP tool, mapped to the bridge `snapshot` command.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct CaptureScreenshotArgs {
    /// Image format; only `"png"` (the default) is supported.
    pub format: Option<String>,
    /// Draw a two-tone outline around the cell of the last mouse event without covering its glyph (default `false`). Draws no mark before any mouse event or when that cell lies outside the frame after a resize.
    pub pointer: Option<bool>,
}

impl CaptureScreenshotArgs {
    /// Builds the bridge `snapshot` JSON command writing the PNG to `png_path`, with state.
    pub(crate) fn into_bridge_command(self, png_path: String) -> Value {
        let mut map = Map::new();
        map.insert("cmd".to_owned(), Value::String("snapshot".to_owned()));
        map.insert("include_state".to_owned(), Value::Bool(true));
        map.insert("include_text".to_owned(), Value::Bool(false));
        map.insert("png_path".to_owned(), Value::String(png_path));
        insert_opt(&mut map, "pointer", self.pointer);
        Value::Object(map)
    }
}

/// Parameters of the `capture_win_strip` MCP tool, mapped to the bridge `win_strip` command.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct CaptureWinStripArgs {
    /// Celebration id from `list_names` with `kind: "wins"`. An unknown id is answered with the valid ones.
    pub id: String,
    /// Number of frames in the film strip (4, 8 or 16; default 8). Animations with fewer frames show all of them once, and reduced motion shows one. Invalid values are refused by the game with the valid ones.
    pub frames: Option<u32>,
}

impl CaptureWinStripArgs {
    /// Builds the bridge `win_strip` JSON command writing both SVG and PNG to the given paths.
    pub(crate) fn into_bridge_command(self, svg_path: String, png_path: String) -> Value {
        let mut map = Map::new();
        map.insert("cmd".to_owned(), Value::String("win_strip".to_owned()));
        map.insert("id".to_owned(), Value::String(self.id));
        insert_opt(&mut map, "frames", self.frames);
        map.insert("svg_path".to_owned(), Value::String(svg_path));
        map.insert("png_path".to_owned(), Value::String(png_path));
        Value::Object(map)
    }
}

/// Parameters of the `get_state` MCP tool, mapped to the bridge `export` command.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct GetStateArgs {
    /// Export view: `"player"` (the default, hides face-down cards, the stock order, the seed and the move history) or `"full"` (everything, only on request).
    pub view: Option<String>,
    /// Export format: `"json"` (the default) or `"toml"`.
    pub format: Option<String>,
}

impl GetStateArgs {
    /// Refuses a view or format the bridge does not take, before any bridge call.
    pub(crate) fn validate(&self) -> Result<(), String> {
        match self.view.as_deref() {
            None => {}
            Some(view)
                if view.eq_ignore_ascii_case("player") || view.eq_ignore_ascii_case("full") => {}
            Some(view) => {
                return Err(format!(
                    "get_state supports only \"player\" or \"full\" for view, got \"{view}\""
                ));
            }
        }
        match self.format.as_deref() {
            None => {}
            Some(format)
                if format.eq_ignore_ascii_case("json") || format.eq_ignore_ascii_case("toml") => {}
            Some(format) => {
                return Err(format!(
                    "get_state supports only \"json\" or \"toml\" for format, got \"{format}\""
                ));
            }
        }
        Ok(())
    }

    /// Builds the bridge `export` JSON command, naming only the values given.
    pub(crate) fn into_bridge_command(self) -> Value {
        let mut map = Map::new();
        map.insert("cmd".to_owned(), Value::String("export".to_owned()));
        insert_opt(
            &mut map,
            "view",
            self.view.map(|view| view.to_ascii_lowercase()),
        );
        insert_opt(
            &mut map,
            "format",
            self.format.map(|format| format.to_ascii_lowercase()),
        );
        Value::Object(map)
    }
}

/// Parameters of the `list_names` MCP tool, read from the host's `describe` response.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct ListNamesArgs {
    /// Return only one list: `"wins"`, `"games"`, `"themes"`, `"langs"` or `"options"`. Omit to return all five.
    pub kind: Option<String>,
}

/// Parameters of the `get_sheet` MCP tool: a piece id from the audio manifest and an optional style.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct GetSheetArgs {
    /// Piece id from `list_pieces` (for example `calm_001` or `snowman_bow`). Never a path.
    pub id: String,
    /// Effect style when `list_pieces` shows more than one entry for the same id (for example `default` or `retro`); omit for music and win pieces and for the first entry of an effect.
    pub style: Option<String>,
}

/// Parameters of the `get_win_timeline` MCP tool: a win celebration id and an optional moment in ms.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct GetWinTimelineArgs {
    /// Win celebration id from `list_names` with `kind: "wins"`.
    pub id: String,
    /// Optional moment in milliseconds to inspect for picture frame, section, bar, beat and playing parts.
    pub at_ms: Option<u64>,
}

/// Parameters of the `get_logs` MCP tool, read from the server's ring buffer of bridge responses.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct GetLogsArgs {
    /// How many of the most recent entries to return (default 50; the server keeps the most recent 200 responses).
    pub tail: Option<usize>,
    /// Keep only entries whose bridge response carried warnings (default `false`).
    pub warnings_only: Option<bool>,
}

/// Builds the bridge `snapshot` JSON command for the text frame of the current frame, with state.
pub(crate) fn screen_command() -> Value {
    serde_json::json!({
        "cmd": "snapshot",
        "include_state": true,
        "include_text": true,
    })
}

/// Builds the bridge `quit` JSON command.
pub(crate) fn quit_command() -> Value {
    serde_json::json!({ "cmd": "quit" })
}

/// Builds the bridge `describe` JSON command for the offered `new_game` schema values.
pub(crate) fn describe_command() -> Value {
    serde_json::json!({ "cmd": "describe" })
}

fn insert_opt<T: Into<Value>>(map: &mut Map<String, Value>, key: &str, value: Option<T>) {
    if let Some(val) = value {
        map.insert(key.to_owned(), val.into());
    }
}
