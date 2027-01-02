//! Tool answers and the bridge response helpers shared by server modules.

use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::{Value, json};

use crate::summary::answer_text;

pub(crate) fn bridge_result(response: Value) -> CallToolResult {
    let is_error = !response_is_ok(&response);
    structured_result(response, is_error)
}

pub(crate) fn error_result(response: Value) -> CallToolResult {
    structured_result(response, true)
}

pub(crate) fn structured_result(value: Value, is_error: bool) -> CallToolResult {
    let content = vec![ContentBlock::text(answer_text(&value))];
    let mut result = if is_error {
        CallToolResult::error(content)
    } else {
        CallToolResult::success(content)
    };
    result.structured_content = Some(value);
    result
}

pub(crate) fn text_result(structured: Value, text: String) -> CallToolResult {
    let mut result = CallToolResult::structured(structured);
    result.content = vec![ContentBlock::text(text)];
    result
}

pub(crate) fn response_is_ok(response: &Value) -> bool {
    response.get("ok").and_then(Value::as_bool).unwrap_or(false)
}

pub(crate) fn response_quits(response: &Value) -> bool {
    let Some(events) = response.get("events").and_then(Value::as_array) else {
        return false;
    };
    events
        .iter()
        .any(|event| event.get("kind").and_then(Value::as_str) == Some("quit"))
}

pub(crate) fn error_response(message: &str) -> Value {
    json!({
        "frame_id": Value::Null,
        "ok": false,
        "error": message,
        "events": [],
        "warnings": [],
    })
}
