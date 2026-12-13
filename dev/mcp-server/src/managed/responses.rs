//! Slot state and structured bridge JSON response builders used by [`super::ManagedSession`].

use std::cell::Cell;
use std::time::Duration;

use serde_json::{Value, json};

use crate::build::{BinaryStamp, BuildRevision};
use crate::process::RunningGame;

pub(super) struct ActiveGame {
    pub(super) game: Box<dyn RunningGame>,
    pub(super) stamp: BinaryStamp,
}

pub(super) enum GameSlot {
    NotStarted,
    Running(ActiveGame),
    Dead(String),
}

pub(super) struct NewGameGuard<'a>(pub(super) &'a Cell<usize>);

impl Drop for NewGameGuard<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get().saturating_sub(1));
    }
}

pub(super) fn take_running(slot: &mut GameSlot) -> Option<ActiveGame> {
    if matches!(*slot, GameSlot::Running(_))
        && let GameSlot::Running(active) = std::mem::replace(slot, GameSlot::NotStarted)
    {
        return Some(active);
    }
    None
}

pub(super) fn response_is_ok(response: &Value) -> bool {
    response.get("ok").and_then(Value::as_bool).unwrap_or(false)
}

pub(super) fn building_error(elapsed: Duration) -> Value {
    error_json(&format!(
        "the game is being built ({} s so far); call this tool again",
        elapsed.as_secs()
    ))
}

pub(super) fn build_failed_error(message: &str, kept_running_game: bool) -> Value {
    let prefix = if kept_running_game {
        "build failed; the running game was kept.\n"
    } else {
        "build failed:\n"
    };
    error_json(&format!("{prefix}{message}"))
}

pub(super) fn dead_game_error(detail: &str) -> Value {
    error_json(&format!(
        "the game process is not running ({detail}); call new_game to start a new game"
    ))
}

pub(super) fn synthetic_quit_ok() -> Value {
    json!({
        "frame_id": Value::Null,
        "ok": true,
        "events": [{ "kind": "quit" }],
        "warnings": [],
    })
}

pub(super) fn attach_build_field(response: &mut Value, revision: Option<&BuildRevision>) {
    if let Some(object) = response.as_object_mut() {
        let value = revision
            .and_then(|info| serde_json::to_value(info).ok())
            .unwrap_or(Value::Null);
        object.insert("build".to_owned(), value);
    }
}

pub(super) fn error_json(message: &str) -> Value {
    json!({
        "frame_id": Value::Null,
        "ok": false,
        "error": message,
        "events": [],
        "warnings": [],
    })
}
