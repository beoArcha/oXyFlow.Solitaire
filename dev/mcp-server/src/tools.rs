//! Tool parameter definitions and bridge-command conversions.
//!
//! Adding a tool that maps to one bridge command is a copy of [`NewGameArgs`] plus one
//! `#[tool(...)]` method on the server calling `call_bridge`.

use rmcp::schemars;
use serde::Deserialize;
use serde_json::{Map, Value};

/// Parameters of the `new_game` MCP tool, mapped to the bridge `start` command.
#[derive(Debug, Clone, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub struct NewGameArgs {
    /// Terminal width in columns (default 120).
    pub cols: Option<u16>,
    /// Terminal height in rows (default 40).
    pub rows: Option<u16>,
    /// `"menu"` or a variant slug such as `"klondike"`, `"spider"`, `"freecell"`, `"pyramid"`.
    pub game: Option<String>,
    /// Optional RNG seed for deterministic deals.
    pub seed: Option<u64>,
    /// Theme name (`"dark"`, `"light"`, `"high_contrast"`, `"monokai"`, `"dracula"`).
    pub theme: Option<String>,
    /// Locale tag such as `"en-US"` or `"pl-PL"`.
    pub lang: Option<String>,
    /// Draw cards with ASCII characters only.
    pub ascii: Option<bool>,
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
        insert_opt(&mut map, "theme", self.theme);
        insert_opt(&mut map, "lang", self.lang);
        insert_opt(&mut map, "ascii", self.ascii);
        Value::Object(map)
    }
}

/// Builds the bridge `quit` JSON command.
pub(crate) fn quit_command() -> Value {
    serde_json::json!({ "cmd": "quit" })
}

fn insert_opt<T: Into<Value>>(map: &mut Map<String, Value>, key: &str, value: Option<T>) {
    if let Some(val) = value {
        map.insert(key.to_owned(), val.into());
    }
}
