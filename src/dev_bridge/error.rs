//! Error types of the dev bridge: fatal errors of the stream and the dev log, and the recoverable
//! errors that come back as `ok: false`.

use std::io;

use thiserror::Error;

use super::images::{self, ImageError};

/// Fatal I/O or start-up error on the bridge stream or dev log.
#[derive(Debug, Error)]
pub enum BridgeError {
    #[error("dev bridge stream I/O failed")]
    Io(#[from] io::Error),
    #[error("cannot open dev log `{path}`")]
    LogOpen {
        path: String,
        #[source]
        source: io::Error,
    },
    #[error("cannot read script `{path}`")]
    ScriptRead {
        path: String,
        #[source]
        source: io::Error,
    },
    #[error("cannot use output folder `{path}`")]
    OutputFolder {
        path: String,
        #[source]
        source: io::Error,
    },
    #[error("output folder `{path}` is not empty and is not the output of an earlier run")]
    OutputNotEmpty { path: String },
    #[error("the manifest cannot be written")]
    Manifest(#[source] ImageError),
}

/// Recoverable protocol or command error returned as `ok: false` in the JSON response.
#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("malformed JSON command: {0}")]
    InvalidJson(String),
    #[error("unknown command `{0}`")]
    UnknownCommand(String),
    #[error("no session started; send `start` first")]
    NotStarted,
    #[error("invalid terminal dimensions {cols}x{rows}")]
    InvalidDimensions { cols: u16, rows: u16 },
    #[error("unknown game `{name}`; valid games are: {valid}")]
    InvalidGame { name: String, valid: String },
    #[error("unknown win `{name}`; valid wins are: {valid}")]
    InvalidWin { name: String, valid: String },
    #[error("invalid frame count `{count}`; valid counts are: {valid}")]
    InvalidStripFrames { count: usize, valid: String },
    #[error("win_strip needs at least one output: `svg_path` or `png_path`")]
    NoStripOutput,
    #[error("`options` must be an object of rule options, such as {{\"freecell_cells\": \"two\"}}")]
    OptionsNotAnObject,
    #[error("unknown rule option `{name}`; the options are: {known}")]
    UnknownOption { name: String, known: String },
    #[error("rule option `{name}` does not belong to `{game}`; its options are: {known}")]
    OptionOfAnotherGame {
        name: String,
        game: String,
        known: String,
    },
    #[error("`{game}` has no rule options, so `{name}` cannot be set")]
    NoRuleOptions { name: String, game: String },
    #[error("rule option `{name}` takes {expected}, got {got}")]
    OptionType {
        name: String,
        expected: String,
        got: String,
    },
    #[error("rule option `{name}` has no value `{value}`; the values are: {known}")]
    OptionValue {
        name: String,
        value: String,
        known: String,
    },
    #[error("unknown color mode `{0}`")]
    InvalidColors(String),
    #[error("`{0}` is no date; write it as YYYY-MM-DD")]
    InvalidDate(String),
    #[error("unknown language `{name}`; valid languages are: {valid}")]
    InvalidLocale { name: String, valid: String },
    #[error("unknown theme `{name}`; valid themes are: {valid}")]
    InvalidTheme { name: String, valid: String },
    #[error("cannot name theme `{0:?}`")]
    UnnameableTheme(oxysol_tui::theme::ThemeId),
    #[error("unknown key `{0}`")]
    InvalidKey(String),
    #[error("unknown modifier `{0}`")]
    InvalidModifier(String),
    #[error("unknown mouse action `{0}`")]
    InvalidMouseAction(String),
    #[error("unknown mouse button `{0}`; the buttons are: left, right, middle")]
    InvalidMouseButton(String),
    #[error("`{field}` is only for the mouse actions {actions}")]
    MouseField {
        field: &'static str,
        actions: &'static str,
    },
    #[error("`drag` takes `from` and `to`, not `target`")]
    DragTarget,
    #[error("give either `{name}` or `{x}` and `{y}`, not both")]
    TargetAndCell {
        name: &'static str,
        x: &'static str,
        y: &'static str,
    },
    #[error("the mouse needs a place: `{name}`, or `{x}` and `{y}`")]
    NoPlace {
        name: &'static str,
        x: &'static str,
        y: &'static str,
    },
    #[error("unknown target `{name}`; the targets are: {valid}")]
    UnknownTarget { name: String, valid: String },
    #[error("unknown target `{0}`; nothing on this frame can be clicked by name")]
    NoTargets(String),
    #[error("`drag` cell {x},{y} is outside the {cols}x{rows} terminal")]
    DragOutside {
        x: u16,
        y: u16,
        cols: u16,
        rows: u16,
    },
    #[error("scale must be from 1 to {max}, got {scale}", max = images::MAX_SCALE)]
    InvalidScale { scale: u32 },
    #[error("`{0}` is not allowed in a script: the runner chooses the frame files")]
    ScriptOutputField(&'static str),
    #[error("`name` is only for a script run (`--dev-script`)")]
    NameOutsideScript,
    #[error("frame name `{0}` must be 1 to 64 characters of a-z, 0-9, `-` and `_`")]
    InvalidFrameName(String),
    #[error("two outputs name the same file `{0}`")]
    SameOutputFile(String),
    #[error("no game is running to export")]
    NoGameToExport,
    #[error("`export` is not allowed in a script: `snapshot` writes the export beside the picture")]
    ExportInScript,
    #[error("`describe` is not allowed in a script: its answer would go nowhere in a run")]
    DescribeInScript,
    #[error(transparent)]
    Export(#[from] crate::snapshot::SnapshotError),
    #[error(transparent)]
    Image(#[from] ImageError),
    #[error("the sound library cannot be loaded")]
    SoundLibrary(#[from] oxysol_audio::LibraryError),
    #[error("headless step failed")]
    HeadlessIo(#[from] io::Error),
}
