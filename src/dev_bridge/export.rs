//! The export of the running game beside a bridge picture (P8-41): the text of
//! `oxysol::snapshot::export` for the board session, with the elapsed time of the
//! virtual clock, so two runs of one scenario give the same bytes.

use oxysol_core::Session;
use oxysol_tui::{Clock, Headless};

use crate::snapshot::{Format, View, export};

use super::ProtocolError;
use super::capture::JsonRequest;

/// The view of an export beside a developer picture when `snapshot` names none:
/// a developer tool, so the full view (P8-41), unlike the `export` command.
pub(super) const DEFAULT_VIEW_BESIDE_PICTURE: View = View::Full;

/// The view of the `export` command when it names none: the player view, so an
/// AI is never given hidden cards by default (T-77, P8-70).
pub(super) const EXPORT_DEFAULT_VIEW: View = View::Player;

/// The format of the `export` command when it names none.
pub(super) const EXPORT_DEFAULT_FORMAT: Format = Format::Json;

/// Whether a game has been started in this session: the board holds a session,
/// whatever screen is showing.
pub(super) fn has_game(headless: &Headless) -> bool {
    session(headless).is_some()
}

/// The export request for a script frame at `path`, or none when no game has
/// been started: a script writes pictures only for such a frame.
pub(super) fn script_request(headless: &Headless, path: String, view: View) -> Option<JsonRequest> {
    has_game(headless).then_some(JsonRequest { path, view })
}

/// The JSON export of the running game in `view`, or `NoGameToExport` when no
/// game has been started. The elapsed time comes from the virtual clock.
pub(super) fn text(headless: &Headless, view: View) -> Result<String, ProtocolError> {
    command_text(headless, Some(view), Some(Format::Json))
}

/// The export of the running game for the `export` command: `view` and `format`
/// fall back to the command defaults, or `NoGameToExport` when no game has been
/// started. The elapsed time comes from the virtual clock.
pub(super) fn command_text(
    headless: &Headless,
    view: Option<View>,
    format: Option<Format>,
) -> Result<String, ProtocolError> {
    let session = session(headless).ok_or(ProtocolError::NoGameToExport)?;
    let elapsed_seconds = headless
        .app()
        .board()
        .elapsed(headless.clock().now())
        .as_secs();
    let view = view.unwrap_or(EXPORT_DEFAULT_VIEW);
    let format = format.unwrap_or(EXPORT_DEFAULT_FORMAT);
    Ok(export(session, view, format, elapsed_seconds)?)
}

fn session(headless: &Headless) -> Option<&Session> {
    headless.app().board().session()
}
