//! The values the host offers for the `new_game` arguments, written into its input schema.

use rmcp::model::JsonObject;
use serde_json::{Value, json};

use crate::error::McpError;

/// The tool whose `game`, `theme`, `lang` and `options` properties receive the offered values.
pub(crate) const NEW_GAME_TOOL: &str = "new_game";

/// What the `options` property of `new_game` holds.
const OPTIONS_DESCRIPTION: &str =
    "The rule options of the game, by their saved names; each game takes only some of them.";

/// The values the host offers for `new_game`: the allowed `game`, `theme` and `lang` values, and the
/// rule options the games take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferedNames {
    pub games: Vec<String>,
    pub themes: Vec<String>,
    pub langs: Vec<String>,
    pub options: Vec<OfferedOption>,
}

/// One rule option the host offers for the `options` argument of `new_game`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferedOption {
    /// The saved name of the option.
    pub name: String,
    /// The values it takes.
    pub values: OfferedValues,
    /// The stable keys of the games that take it.
    pub games: Vec<String>,
}

/// The values a rule option takes, the default first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfferedValues {
    /// A boolean, `false` by default.
    Bool,
    /// A closed list of snake_case texts, its first entry the default.
    Choices(Vec<String>),
}

/// Writes `offered` as the `enum` of the `game`, `theme` and `lang` properties of `schema` and as
/// the object of its `options` property.
///
/// The properties stay optional and keep their `null` type: `null` joins each enum, so a
/// client that sends explicit nulls for omitted arguments stays valid.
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
        insert_enum(schema, field, values)?;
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
    object.insert("additionalProperties".to_owned(), Value::Bool(false));
    object.insert(
        "description".to_owned(),
        Value::String(OPTIONS_DESCRIPTION.to_owned()),
    );
    object.insert("properties".to_owned(), Value::Object(properties));
    insert_property(schema, "options", Value::Object(object))
}

/// The schema of one rule option: its type, its allowed values, its default and the games it serves.
fn option_schema(option: &OfferedOption) -> Value {
    let games = option.games.join(", ");
    match &option.values {
        OfferedValues::Bool => json!({
            "type": "boolean",
            "default": false,
            "description": format!("Games that take it: {games}. The default is false."),
        }),
        OfferedValues::Choices(choices) => json!({
            "type": "string",
            "enum": choices,
            "default": choices.first(),
            "description": format!(
                "Games that take it: {games}. The default is `{}`.",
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

fn insert_enum(schema: &mut JsonObject, field: &str, values: &[String]) -> Result<(), McpError> {
    let property = schema
        .get_mut("properties")
        .and_then(Value::as_object_mut)
        .and_then(|properties| properties.get_mut(field))
        .and_then(Value::as_object_mut)
        .ok_or(McpError::MissingSchemaProperty {
            tool: NEW_GAME_TOOL,
            field: field.to_owned(),
        })?;
    let mut members: Vec<Value> = values
        .iter()
        .map(|value| Value::String(value.clone()))
        .collect();
    members.push(Value::Null);
    property.insert("enum".to_owned(), Value::Array(members));
    Ok(())
}
