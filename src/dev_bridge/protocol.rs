//! JSON-lines wire protocol types for `--dev-bridge`.

use oxysol_tui::{CellPos, FocusSnapshot, LayoutWarning, OverlayKind, ScreenKind};
use serde::{Deserialize, Serialize};

use crate::snapshot::{Format, View};

use super::capture::ImageInfo;
use super::mouse::MouseArgs;
use super::state::BridgeState;

/// Columns of a `start` that names none, and of the bridge's own default session.
pub const DEFAULT_COLS: u16 = 120;
/// Rows of a `start` that names none, and of the bridge's own default session.
pub const DEFAULT_ROWS: u16 = 40;

const DEFAULT_COLORS: &str = "truecolor";
const DEFAULT_LANG: &str = "en-US";
const DEFAULT_THEME: &str = "dark";

pub(super) const fn default_true() -> bool {
    true
}

fn default_colors() -> String {
    DEFAULT_COLORS.to_owned()
}

fn default_lang() -> String {
    DEFAULT_LANG.to_owned()
}

fn default_theme() -> String {
    DEFAULT_THEME.to_owned()
}

/// Optional image files written after a step (`capture` field) or by `snapshot` (flattened fields).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureArgs {
    pub svg_path: Option<String>,
    pub png_path: Option<String>,
    pub scale: Option<u32>,
    #[serde(default)]
    pub pointer: bool,
}

/// Parameters of the `start` command.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartArgs {
    pub cols: Option<u16>,
    pub rows: Option<u16>,
    pub game: Option<String>,
    pub seed: Option<u64>,
    /// The day the session starts on, `YYYY-MM-DD`; the seasons then follow the virtual clock.
    pub date: Option<String>,
    /// Rule options of the dealt game: the saved names of the options it takes, with their values.
    pub options: Option<serde_json::Value>,
    /// Whether undo and redo are allowed in the dealt game (default `true`).
    #[serde(default = "default_true")]
    pub undo: bool,
    #[serde(default)]
    pub ascii: bool,
    /// Whether the session has a simulated sound output with the pieces of the embedded library
    /// (default `false`: the session reports that no sound device was found).
    #[serde(default)]
    pub sound: bool,
    /// Whether animations open on their static final frame (default `false`).
    #[serde(default)]
    pub reduced_motion: bool,
    #[serde(default = "default_colors")]
    pub colors: String,
    #[serde(default = "default_lang")]
    pub lang: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub include_text: bool,
    #[serde(default = "default_true")]
    pub include_state: bool,
    pub capture: Option<CaptureArgs>,
}

/// Parameters of the `key` command.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyArgs {
    pub key: String,
    #[serde(default)]
    pub modifiers: Vec<String>,
    #[serde(default)]
    pub include_text: bool,
    #[serde(default = "default_true")]
    pub include_state: bool,
    pub capture: Option<CaptureArgs>,
}

/// Parameters of the `play` command: one move by its code, as the export writes it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayArgs {
    pub code: String,
    #[serde(default)]
    pub include_text: bool,
    #[serde(default = "default_true")]
    pub include_state: bool,
    pub capture: Option<CaptureArgs>,
}

/// Parameters of the `win` command: opens the win screen for a celebration id without winning.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WinArgs {
    pub id: String,
    #[serde(default)]
    pub include_text: bool,
    #[serde(default = "default_true")]
    pub include_state: bool,
    pub capture: Option<CaptureArgs>,
}

/// Parameters of the `win_strip` command: renders a film strip of a win celebration without
/// modifying the running session.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WinStripArgs {
    pub id: String,
    pub frames: Option<usize>,
    pub svg_path: Option<String>,
    pub png_path: Option<String>,
    pub scale: Option<u32>,
    pub name: Option<String>,
}

/// Parameters of the `action` command.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionArgs {
    pub id: String,
    #[serde(default)]
    pub include_text: bool,
    #[serde(default = "default_true")]
    pub include_state: bool,
    pub capture: Option<CaptureArgs>,
}

/// Parameters of the `resize` command.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResizeArgs {
    pub cols: u16,
    pub rows: u16,
    #[serde(default)]
    pub include_text: bool,
    #[serde(default = "default_true")]
    pub include_state: bool,
    pub capture: Option<CaptureArgs>,
}

/// Parameters of the `tick` command.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TickArgs {
    #[serde(default)]
    pub ms: u64,
    #[serde(default)]
    pub include_text: bool,
    #[serde(default = "default_true")]
    pub include_state: bool,
    pub capture: Option<CaptureArgs>,
}

/// Parameters of the `snapshot` command.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotArgs {
    #[serde(default = "default_true")]
    pub include_text: bool,
    #[serde(default = "default_true")]
    pub include_state: bool,
    pub svg_path: Option<String>,
    pub png_path: Option<String>,
    pub json_path: Option<String>,
    pub view: Option<View>,
    pub scale: Option<u32>,
    #[serde(default)]
    pub pointer: bool,
    pub name: Option<String>,
}

/// Parameters of the `export` command.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportArgs {
    pub view: Option<View>,
    pub format: Option<Format>,
}

/// Parameters of the `describe` command: it takes none.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DescribeArgs {}

impl SnapshotArgs {
    /// The `capture` fields of this `snapshot` command, as the same type the other commands use.
    pub fn capture(&self) -> CaptureArgs {
        CaptureArgs {
            svg_path: self.svg_path.clone(),
            png_path: self.png_path.clone(),
            scale: self.scale,
            pointer: self.pointer,
        }
    }
}

/// Parameters of the debug-only synthetic trace command.
#[cfg(debug_assertions)]
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyntheticTraceArgs {
    pub frames: Option<u16>,
}

/// Incoming JSON-line command.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Command {
    Start(StartArgs),
    Key(KeyArgs),
    Play(PlayArgs),
    Win(WinArgs),
    WinStrip(WinStripArgs),
    Mouse(MouseArgs),
    Action(ActionArgs),
    Resize(ResizeArgs),
    Tick(TickArgs),
    Snapshot(SnapshotArgs),
    Export(ExportArgs),
    Describe(DescribeArgs),
    #[cfg(debug_assertions)]
    SyntheticTrace(SyntheticTraceArgs),
    Quit,
}

/// High-level state transitions observed during a step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BridgeEvent {
    ScreenChanged {
        from: ScreenKind,
        to: ScreenKind,
    },
    ModeChanged {
        from: Option<String>,
        to: Option<String>,
    },
    OverlayChanged {
        from: Option<OverlayKind>,
        to: Option<OverlayKind>,
    },
    FocusChanged {
        from: Option<FocusSnapshot>,
        to: Option<FocusSnapshot>,
    },
    HoverChanged {
        from: Option<CellPos>,
        to: Option<CellPos>,
    },
    MoveApplied {
        moves: usize,
    },
    MoveRejected {
        message: String,
    },
    StatusChanged {
        message: String,
    },
    GameWon,
    Resized {
        cols: u16,
        rows: u16,
    },
    Quit,
}

/// Outgoing JSON-line response.
#[derive(Debug, Clone, Serialize)]
pub struct Response {
    pub frame_id: Option<u64>,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<BridgeState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_frame: Option<String>,
    pub events: Vec<BridgeEvent>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<ImageInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offered: Option<super::offered::Offered>,
    pub warnings: Vec<LayoutWarning>,
}

impl Response {
    pub(super) fn ok(frame_id: Option<u64>) -> Self {
        Self {
            frame_id,
            ok: true,
            error: None,
            state: None,
            text_frame: None,
            events: Vec::new(),
            images: Vec::new(),
            json: None,
            export: None,
            offered: None,
            warnings: Vec::new(),
        }
    }

    pub(super) fn error(frame_id: Option<u64>, message: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: Some(message.into()),
            ..Self::ok(frame_id)
        }
    }
}
