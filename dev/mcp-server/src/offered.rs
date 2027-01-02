//! The values the host offers for the `new_game` arguments, written into its input schema.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use rmcp::model::JsonObject;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use thiserror::Error;

use crate::error::McpError;

/// The tool whose `game`, `theme`, `lang` and `options` properties receive the offered values.
pub(crate) const NEW_GAME_TOOL: &str = "new_game";

/// What the `options` property of `new_game` holds.
const OPTIONS_DESCRIPTION: &str =
    "The rule options of the game, by their saved names; each game takes only some of them.";

/// The values the host offers for `new_game` and `win`: the allowed `game`, `theme` and `lang`
/// values, the rule options the games take, and the registered win celebrations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OfferedNames {
    pub games: Vec<String>,
    pub themes: Vec<String>,
    pub langs: Vec<String>,
    pub options: Vec<OfferedOption>,
    pub wins: Vec<OfferedWin>,
}

/// One win celebration offered by the host's `describe` response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OfferedWin {
    pub id: String,
    pub family: String,
    pub title: String,
    pub frames: usize,
    pub duration_ms: u64,
}

/// One rule option the host offers for the `options` argument of `new_game`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OfferedOption {
    /// The saved name of the option.
    pub name: String,
    /// The values it takes.
    pub values: OfferedValues,
    /// The stable keys of the games that take it.
    pub games: Vec<String>,
}

/// The values a rule option takes, the default first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum OfferedValues {
    /// A boolean, `false` by default.
    Bool,
    /// A closed list of snake_case texts, its first entry the default.
    Choices(Vec<String>),
}

/// Writes `offered` into the descriptions of the `game`, `theme`, `lang` and `options`
/// properties of `schema` as suggestions from the last build.
///
/// The schema never emits `enum` and allows unknown option names, so a cached list older than the
/// code never refuses a valid argument; the game validates every value and reports the valid ones.
pub(crate) fn apply_offered(
    schema: &mut JsonObject,
    offered: &OfferedNames,
) -> Result<(), McpError> {
    let fields: [(&str, &Vec<String>); 3] = [
        ("game", &offered.games),
        ("theme", &offered.themes),
        ("lang", &offered.langs),
    ];
    for (field, values) in fields {
        append_suggestions(schema, field, values)?;
    }
    insert_options(schema, &offered.options)
}

fn insert_options(schema: &mut JsonObject, options: &[OfferedOption]) -> Result<(), McpError> {
    let mut properties = JsonObject::new();
    for option in options {
        properties.insert(option.name.clone(), option_schema(option));
    }
    let mut object = JsonObject::new();
    object.insert("type".to_owned(), json!(["object", "null"]));
    object.insert("additionalProperties".to_owned(), Value::Bool(true));
    object.insert(
        "description".to_owned(),
        Value::String(OPTIONS_DESCRIPTION.to_owned()),
    );
    object.insert("properties".to_owned(), Value::Object(properties));
    insert_property(schema, "options", Value::Object(object))
}

/// The schema of one rule option: plain boolean or string with its known values, default and games
/// in the description, never an `enum`.
fn option_schema(option: &OfferedOption) -> Value {
    let games = option.games.join(", ");
    match &option.values {
        OfferedValues::Bool => json!({
            "type": "boolean",
            "description": format!("Games that take it: {games}. The default is false."),
        }),
        OfferedValues::Choices(choices) => json!({
            "type": "string",
            "description": format!(
                "Games that take it: {games}. Known from the last build: {}. The default is `{}`.",
                choices.join(", "),
                choices.first().map(String::as_str).unwrap_or_default()
            ),
        }),
    }
}

fn insert_property(schema: &mut JsonObject, field: &str, property: Value) -> Result<(), McpError> {
    let slot = schema
        .get_mut("properties")
        .and_then(Value::as_object_mut)
        .and_then(|properties| properties.get_mut(field))
        .ok_or(McpError::MissingSchemaProperty {
            tool: NEW_GAME_TOOL,
            field: field.to_owned(),
        })?;
    *slot = property;
    Ok(())
}

fn append_suggestions(
    schema: &mut JsonObject,
    field: &str,
    values: &[String],
) -> Result<(), McpError> {
    let property = schema
        .get_mut("properties")
        .and_then(Value::as_object_mut)
        .and_then(|properties| properties.get_mut(field))
        .and_then(Value::as_object_mut)
        .ok_or(McpError::MissingSchemaProperty {
            tool: NEW_GAME_TOOL,
            field: field.to_owned(),
        })?;
    if values.is_empty() {
        return Ok(());
    }
    let existing = property
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let note = format!("Known from the last build: {}.", values.join(", "));
    let combined = if existing.is_empty() {
        note
    } else {
        format!("{existing} {note}")
    };
    property.insert("description".to_owned(), Value::String(combined));
    Ok(())
}

/// Errors returned when reading, writing or decoding the cached `offered.json` payload.
#[derive(Debug, Error)]
pub(crate) enum OfferedError {
    #[error("cannot read offered names from {}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot write offered names to {}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("invalid offered names JSON")]
    Json(#[from] serde_json::Error),
    #[error("bridge `describe` failed: {message}")]
    DescribeRejected { message: String },
}

/// Wire layout matching `target/mcp/offered.json` and the `offered` field of `describe`.
#[derive(Debug, Serialize, Deserialize)]
struct WireOffered {
    games: Vec<String>,
    themes: Vec<String>,
    langs: Vec<String>,
    options: Vec<WireOption>,
    #[serde(default)]
    wins: Vec<OfferedWin>,
}

#[derive(Debug, Serialize, Deserialize)]
struct WireOption {
    name: String,
    #[serde(flatten)]
    values: WireValues,
    games: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum WireValues {
    Bool,
    Choice { choices: Vec<String> },
}

impl From<&OfferedNames> for WireOffered {
    fn from(offered: &OfferedNames) -> Self {
        Self {
            games: offered.games.clone(),
            themes: offered.themes.clone(),
            langs: offered.langs.clone(),
            options: offered
                .options
                .iter()
                .map(|option| WireOption {
                    name: option.name.clone(),
                    values: match &option.values {
                        OfferedValues::Bool => WireValues::Bool,
                        OfferedValues::Choices(choices) => WireValues::Choice {
                            choices: choices.clone(),
                        },
                    },
                    games: option.games.clone(),
                })
                .collect(),
            wins: offered.wins.clone(),
        }
    }
}

impl From<WireOffered> for OfferedNames {
    fn from(wire: WireOffered) -> Self {
        Self {
            games: wire.games,
            themes: wire.themes,
            langs: wire.langs,
            options: wire
                .options
                .into_iter()
                .map(|option| OfferedOption {
                    name: option.name,
                    values: match option.values {
                        WireValues::Bool => OfferedValues::Bool,
                        WireValues::Choice { choices } => OfferedValues::Choices(choices),
                    },
                    games: option.games,
                })
                .collect(),
            wins: wire.wins,
        }
    }
}

/// Names accepted by the `kind` argument of `list_names`.
const VALID_KINDS: &str = "wins, games, themes, langs, options";

/// Serializes all offered names, or only the requested `kind`, into the response object of
/// `list_names`.
pub(crate) fn offered_fields(
    offered: &OfferedNames,
    kind: Option<&str>,
) -> Result<serde_json::Map<String, Value>, String> {
    let wire = WireOffered::from(offered);
    let mut full = serde_json::to_value(wire)
        .map_err(|err| format!("cannot serialize offered names: {err}"))?;
    let Some(map) = full.as_object_mut() else {
        return Err("offered names did not serialize as an object".to_owned());
    };
    let Some(raw_kind) = kind else {
        return Ok(std::mem::take(map));
    };
    let normalized = raw_kind.trim().to_ascii_lowercase();
    let Some(value) = map.remove(&normalized) else {
        return Err(format!(
            "unknown kind `{raw_kind}`; valid kinds are: {VALID_KINDS}"
        ));
    };
    let mut single = serde_json::Map::new();
    single.insert(normalized, value);
    Ok(single)
}

/// Reads cached offered names from `path`, returning `Ok(None)` when the file does not exist.
pub(crate) fn read_offered(path: &Path) -> Result<Option<OfferedNames>, OfferedError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(OfferedError::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    let wire: WireOffered = serde_json::from_str(&text)?;
    Ok(Some(wire.into()))
}

/// Writes `offered` to `path` in the `offered.json` wire format.
pub(crate) fn write_offered(path: &Path, offered: &OfferedNames) -> Result<(), OfferedError> {
    let bytes = serde_json::to_vec_pretty(&WireOffered::from(offered))?;
    write_whole(path, &bytes).map_err(|source| OfferedError::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Replaces `path` through a temporary file of its own, so that two servers in one checkout never
/// leave a half-written file.
fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(folder)?;
    let mut staged = tempfile::NamedTempFile::new_in(folder)?;
    staged.write_all(bytes)?;
    staged.persist(path)?;
    Ok(())
}

/// Extracts `OfferedNames` from a bridge `describe` response.
pub(crate) fn parse_describe_response(response: &Value) -> Result<OfferedNames, OfferedError> {
    let ok = response.get("ok").and_then(Value::as_bool).unwrap_or(false);
    if !ok {
        let message = response
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("unknown describe error")
            .to_owned();
        return Err(OfferedError::DescribeRejected { message });
    }
    let Some(payload) = response.get("offered") else {
        return Err(OfferedError::DescribeRejected {
            message: "describe response carries no `offered` field".to_owned(),
        });
    };
    let wire: WireOffered = serde_json::from_value(payload.clone())?;
    Ok(wire.into())
}
