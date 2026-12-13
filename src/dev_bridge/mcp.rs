//! `--dev-mcp` transport: wires [`oxysol_mcp::serve_stdio`] to the shared bridge handler.

use std::path::Path;

use oxysol_core::OptionValues;
use serde_json::Value;

use super::log::DevLog;
use super::offered::{game_names, locale_names, theme_names};
use super::options::offered_options;
use super::protocol::Response;
use super::{BridgeError, BridgeSession, step_value};

pub(super) fn run(
    default_seed: Option<u64>,
    dev_log_path: Option<&Path>,
) -> Result<(), BridgeError> {
    let mut dev_log = dev_log_path.map(DevLog::open).transpose()?;
    let mut session = BridgeSession::new(default_seed);
    oxysol_mcp::serve_stdio(
        move |command: Value| {
            let outcome = step_value(&mut session, command, dev_log.as_mut());
            serialize_response(&outcome.response)
        },
        offered_names()?,
    )?;
    Ok(())
}

fn offered_names() -> Result<oxysol_mcp::OfferedNames, BridgeError> {
    Ok(oxysol_mcp::OfferedNames {
        games: game_names(),
        themes: theme_names().map_err(BridgeError::OfferedNames)?,
        langs: locale_names(),
        options: offered_options().into_iter().map(offered_option).collect(),
    })
}

fn offered_option(option: super::options::OfferedOption) -> oxysol_mcp::OfferedOption {
    oxysol_mcp::OfferedOption {
        name: option.name.to_owned(),
        values: match option.values {
            OptionValues::Bool => oxysol_mcp::OfferedValues::Bool,
            OptionValues::Choices(choices) => oxysol_mcp::OfferedValues::Choices(
                choices.iter().map(|text| (*text).to_owned()).collect(),
            ),
        },
        games: option.games,
    }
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
