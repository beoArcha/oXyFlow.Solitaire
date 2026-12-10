//! `--dev-mcp` transport: wires [`oxysol_mcp::serve_stdio`] to the shared bridge handler.

use std::path::Path;

use serde_json::Value;

use super::log::DevLog;
use super::protocol::Response;
use super::{BridgeError, BridgeSession, describe, step_value};

pub(super) fn run(
    default_seed: Option<u64>,
    dev_log_path: Option<&Path>,
) -> Result<(), BridgeError> {
    let mut dev_log = dev_log_path.map(DevLog::open).transpose()?;
    let mut session = BridgeSession::new(default_seed);
    oxysol_mcp::serve_stdio(move |command: Value| {
        let frame_id = session.frame_id();
        let response = match step_value(&mut session, command, dev_log.as_mut()) {
            Ok(outcome) => outcome.response,
            Err(err) => {
                tracing::error!(%err, "dev log write failed");
                Response::error(frame_id, describe(&err))
            }
        };
        serialize_response(&response)
    })?;
    Ok(())
}

fn serialize_response(response: &Response) -> Value {
    match serde_json::to_value(response) {
        Ok(value) => value,
        Err(err) => {
            tracing::error!(%err, "cannot serialize bridge response");
            serde_json::json!({
                "frame_id": response.frame_id,
                "ok": false,
                "error": err.to_string(),
                "events": [],
                "warnings": [],
            })
        }
    }
}
