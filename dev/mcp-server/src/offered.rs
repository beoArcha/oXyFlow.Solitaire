//! The values the host offers for the `new_game` arguments, written into its input schema.

use rmcp::model::JsonObject;
use serde_json::Value;

use crate::error::McpError;

/// The tool whose `game`, `theme` and `lang` properties receive the offered values.
pub(crate) const NEW_GAME_TOOL: &str = "new_game";

/// The values the host offers for `new_game`: the allowed `game`, `theme` and `lang` values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferedNames {
    pub games: Vec<String>,
    pub themes: Vec<String>,
    pub langs: Vec<String>,
}

/// Writes `offered` as the `enum` of the `game`, `theme` and `lang` properties of `schema`.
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
