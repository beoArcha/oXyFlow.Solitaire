//! Synchronous JSON-lines developer bridge (`--dev-bridge`, feature `dev-bridge`).
//! Reads one JSON command per line from `stdin` and writes one JSON response per line to `stdout`.

mod capture;
pub mod entry;
mod error;
mod events;
mod export;
mod handlers;
#[cfg(test)]
mod image_tests;
mod images;
mod input_map;
pub mod log;
mod manifest;
#[cfg(feature = "dev-mcp")]
mod mcp;
mod offered;
mod options;
pub mod protocol;
pub mod script;
#[cfg(test)]
mod script_tests;
#[cfg(test)]
mod tests;

use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::Path;

use oxysol_tui::{Headless, UiSnapshot};

pub use self::error::{BridgeError, ProtocolError};
use self::log::DevLog;
use self::protocol::{Command, DEFAULT_COLS, DEFAULT_ROWS, Response};
use self::script::ScriptRun;

/// Runs the dev bridge synchronously over `stdin` and `stdout`, optionally opening `--dev-log`.
pub fn run(default_seed: Option<u64>, dev_log_path: Option<&Path>) -> Result<(), BridgeError> {
    let mut dev_log = dev_log_path.map(DevLog::open).transpose()?;
    let stdin = io::stdin();
    let stdout = io::stdout();
    run_with_options(stdin.lock(), stdout.lock(), default_seed, dev_log.as_mut())
}

/// Runs the dev bridge loop over arbitrary buffered `reader` and `writer` streams.
pub fn run_streams<R: BufRead, W: Write>(reader: R, writer: W) -> Result<(), BridgeError> {
    run_with_options(reader, writer, None, None)
}

/// Runs the dev bridge loop with an optional default seed and structured dev log.
pub fn run_with_options<R: BufRead, W: Write>(
    reader: R,
    writer: W,
    default_seed: Option<u64>,
    mut dev_log: Option<&mut DevLog>,
) -> Result<(), BridgeError> {
    let mut reader = BufReader::new(reader);
    let mut writer = BufWriter::new(writer);
    let mut session = BridgeSession::new(default_seed);
    let mut line = String::new();

    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let outcome = step_line(&mut session, trimmed, dev_log.as_deref_mut())?;
        let json = serde_json::to_string(&outcome.response).map_err(io::Error::other)?;
        writeln!(writer, "{json}")?;
        writer.flush()?;
        if outcome.stop {
            break;
        }
    }
    Ok(())
}

/// Runs one non-blank line through `session` and appends it to `dev_log`. The stdin bridge and
/// the script runner both go through here, so a command means the same in either.
fn step_line(
    session: &mut BridgeSession,
    line: &str,
    dev_log: Option<&mut DevLog>,
) -> Result<Outcome, BridgeError> {
    let was_started = session.headless.is_some();
    let outcome = session.process_line(line);
    record_outcome(session, line, was_started, &outcome, dev_log)?;
    Ok(outcome)
}

/// Runs one JSON command value through `session` and appends it to `dev_log`, sharing the same
/// execution and logging path as [`step_line`]. A failed log write does not lose the outcome: the
/// command has already run, so its real response is stamped `ok: false` with the log error instead
/// of being replaced by a synthetic error at the pre-command frame.
#[cfg(any(test, feature = "dev-mcp"))]
fn step_value(
    session: &mut BridgeSession,
    value: serde_json::Value,
    dev_log: Option<&mut DevLog>,
) -> Outcome {
    let was_started = session.headless.is_some();
    let raw = dev_log.is_some().then(|| value.to_string());
    let mut outcome = session.process_value(value);
    if let Some(raw_text) = raw.as_deref()
        && let Err(err) = record_outcome(session, raw_text, was_started, &outcome, dev_log)
    {
        tracing::error!(%err, "dev log write failed");
        stamp_log_failure(&mut outcome, &err);
    }
    outcome
}

/// Marks `outcome`'s response failed with the dev-log error, keeping its frame, state and events.
#[cfg(any(test, feature = "dev-mcp"))]
fn stamp_log_failure(outcome: &mut Outcome, error: &BridgeError) {
    outcome.response.ok = false;
    let detail = describe(error);
    outcome.response.error = Some(match outcome.response.error.take() {
        Some(existing) => format!("{existing}; dev log write failed: {detail}"),
        None => format!("dev log write failed: {detail}"),
    });
}

fn record_outcome(
    session: &BridgeSession,
    raw: &str,
    was_started: bool,
    outcome: &Outcome,
    dev_log: Option<&mut DevLog>,
) -> Result<(), BridgeError> {
    if let Some(log) = dev_log {
        let after = session.snapshot();
        log.record_step(
            raw,
            outcome.cmd.as_deref(),
            was_started,
            outcome.ran,
            after.as_ref(),
            &outcome.response,
        )?;
    }
    Ok(())
}

/// The state of one bridge session: the headless app, or none before `start`.
struct BridgeSession {
    default_seed: Option<u64>,
    default_size: (u16, u16),
    headless: Option<Headless>,
    script: ScriptRun,
}

impl BridgeSession {
    fn new(default_seed: Option<u64>) -> Self {
        Self {
            default_seed,
            default_size: (DEFAULT_COLS, DEFAULT_ROWS),
            headless: None,
            script: ScriptRun::default(),
        }
    }

    fn for_script(default_seed: Option<u64>, default_size: (u16, u16), script: ScriptRun) -> Self {
        Self {
            default_seed,
            default_size,
            headless: None,
            script,
        }
    }

    fn frame_id(&self) -> Option<u64> {
        self.headless.as_ref().map(Headless::frame_id)
    }

    fn snapshot(&self) -> Option<UiSnapshot> {
        self.headless.as_ref().map(Headless::snapshot)
    }

    fn process_line(&mut self, line: &str) -> Outcome {
        self.process_parsed(parse_command(line))
    }

    #[cfg(any(test, feature = "dev-mcp"))]
    fn process_value(&mut self, value: serde_json::Value) -> Outcome {
        self.process_parsed(parse_command_value(value))
    }

    fn process_parsed(&mut self, parsed: Result<Command, ProtocolError>) -> Outcome {
        let cmd = match parsed {
            Ok(cmd) => cmd,
            Err(err) => {
                let cmd_name = match &err {
                    ProtocolError::UnknownCommand(name) => Some(name.clone()),
                    _ => None,
                };
                return Outcome::refused(self.frame_id(), &err, cmd_name);
            }
        };
        let cmd_name = Some(command_name(&cmd).to_owned());
        if matches!(cmd, Command::Quit) {
            return Outcome {
                response: self.handle_quit(),
                cmd: cmd_name,
                stop: true,
                ran: false,
            };
        }
        match self.execute(cmd) {
            Ok(response) => Outcome {
                response,
                cmd: cmd_name,
                stop: false,
                ran: true,
            },
            Err(err) => Outcome::refused(self.frame_id(), &err, cmd_name),
        }
    }

    fn execute(&mut self, cmd: Command) -> Result<Response, ProtocolError> {
        match cmd {
            Command::Start(args) => self.handle_start(args),
            Command::Key(args) => self.handle_key(args),
            Command::Play(args) => self.handle_play(args),
            Command::Mouse(args) => self.handle_mouse(args),
            Command::Action(args) => self.handle_action(args),
            Command::Resize(args) => self.handle_resize(args),
            Command::Tick(args) => self.handle_tick(args),
            Command::Snapshot(args) => self.handle_snapshot(args),
            Command::Export(args) => self.handle_export(args),
            Command::Describe(_args) => self.handle_describe(),
            Command::Quit => unreachable!(),
        }
    }
}

/// What one input line did: its response, its command name, whether the bridge stops, and whether
/// the command ran (a refused line, such as a bad scale or unknown field, did not).
struct Outcome {
    response: Response,
    cmd: Option<String>,
    stop: bool,
    ran: bool,
}

impl Outcome {
    fn refused(frame_id: Option<u64>, err: &ProtocolError, cmd: Option<String>) -> Self {
        Self {
            response: Response::error(frame_id, describe(err)),
            cmd,
            stop: false,
            ran: false,
        }
    }
}

/// The message of `error` followed by the messages of its sources, skipping any source whose
/// message the text already contains.
fn describe(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        let message = cause.to_string();
        if !text.contains(&message) {
            text.push_str(": ");
            text.push_str(&message);
        }
        source = cause.source();
    }
    text
}

fn command_name(cmd: &Command) -> &'static str {
    match cmd {
        Command::Start(_) => "start",
        Command::Key(_) => "key",
        Command::Play(_) => "play",
        Command::Mouse(_) => "mouse",
        Command::Action(_) => "action",
        Command::Resize(_) => "resize",
        Command::Tick(_) => "tick",
        Command::Snapshot(_) => "snapshot",
        Command::Export(_) => "export",
        Command::Describe(_) => "describe",
        Command::Quit => "quit",
    }
}

/// The names of the commands of the protocol.
pub(super) const COMMANDS: [&str; 11] = [
    "start", "key", "play", "mouse", "action", "resize", "tick", "snapshot", "export", "describe",
    "quit",
];

fn parse_command(line: &str) -> Result<Command, ProtocolError> {
    match serde_json::from_str::<Command>(line) {
        Ok(cmd) => Ok(cmd),
        Err(err) => {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(line)
                && let Some(cmd_name) = unknown_command_name(&value)
            {
                return Err(ProtocolError::UnknownCommand(cmd_name));
            }
            Err(ProtocolError::InvalidJson(err.to_string()))
        }
    }
}

#[cfg(any(test, feature = "dev-mcp"))]
fn parse_command_value(value: serde_json::Value) -> Result<Command, ProtocolError> {
    let unknown = unknown_command_name(&value);
    match serde_json::from_value::<Command>(value) {
        Ok(cmd) => Ok(cmd),
        Err(err) => {
            if let Some(cmd_name) = unknown {
                return Err(ProtocolError::UnknownCommand(cmd_name));
            }
            Err(ProtocolError::InvalidJson(err.to_string()))
        }
    }
}

fn unknown_command_name(value: &serde_json::Value) -> Option<String> {
    let cmd_name = value.get("cmd").and_then(serde_json::Value::as_str)?;
    (!COMMANDS.contains(&cmd_name)).then(|| cmd_name.to_owned())
}
