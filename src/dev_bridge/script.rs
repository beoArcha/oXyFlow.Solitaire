//! The batch runner of `--dev-script <file> --dev-out <dir>`. It runs a scenario file through the
//! same session as the stdin bridge, with no terminal, and writes the numbered frames, the
//! structured log and the manifest into the output folder.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use oxysol_tui::{Headless, LayoutWarning};

use super::capture::{self, ImageFormat, WrittenFrame};
use super::describe;
use super::export;
use super::images::ImageError;
use super::log::DevLog;
use super::manifest::{
    self, ErrorEntry, ExitReason, FrameEntry, MANIFEST_FILE, Manifest, Viewport,
};
use super::protocol::{
    CaptureArgs, DEFAULT_COLS, DEFAULT_ROWS, Response, SnapshotArgs, WinStripArgs,
};
use super::{BridgeError, BridgeSession, CMD_FIELD, COMMANDS, Outcome, ProtocolError, step_line};

/// Name of the structured log in the output folder.
pub const LOG_FILE: &str = "logs.jsonl";
const FRAMES_DIR: &str = "frames";
const DEFAULT_FRAME_PREFIX: &str = "frame-";
const MAX_NAME_LEN: usize = 64;
/// Empty file that marks an output folder as the output of a run; the run writes it first.
pub const MARKER_FILE: &str = ".oxysol-dev-out";
const OUTPUT_FILES: [&str; 4] = [MARKER_FILE, FRAMES_DIR, LOG_FILE, MANIFEST_FILE];
const FRAME_DIGITS: usize = 4;
const EXT_SVG: &str = "svg";
const EXT_PNG: &str = "png";
const EXT_JSON: &str = "json";
/// The kinds of files a run writes for a frame.
const FRAME_EXTENSIONS: [&str; 3] = [EXT_SVG, EXT_PNG, EXT_JSON];
const MISSING_ERROR_MESSAGE: &str = "command failed without message";

/// What a finished run left behind: how many commands failed, how many lint issues occurred,
/// the exit reason, and where the manifest is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptOutcome {
    pub errors: usize,
    pub warnings: usize,
    pub exit_reason: ExitReason,
    pub manifest: PathBuf,
}

/// The state a script run adds to the session: the output folder, the frames and the facts the
/// manifest reports. A session without a script keeps the default value, which records nothing.
#[derive(Debug, Clone, Default)]
pub struct ScriptRun {
    enabled: bool,
    out_dir: PathBuf,
    snapshots: u32,
    seed: Option<u64>,
    viewports: Vec<Viewport>,
    frames: Vec<FrameEntry>,
    elapsed_ms: u64,
    warnings: Vec<LayoutWarning>,
}

/// A validated `snapshot` of a script, numbered before it is written.
pub struct FramePlan {
    index: u32,
    name: Option<String>,
    scale: Option<u32>,
    pointer: bool,
    view: crate::snapshot::View,
}

impl ScriptRun {
    pub(super) fn new(out_dir: PathBuf) -> Self {
        Self {
            enabled: true,
            out_dir,
            ..Self::default()
        }
    }

    pub(super) fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub(super) fn note_start(&mut self, seed: Option<u64>, size: (u16, u16)) {
        if !self.enabled {
            return;
        }
        if self.seed.is_none() {
            self.seed = seed;
        }
        self.note_viewport(size);
    }

    pub(super) fn note_viewport(&mut self, (cols, rows): (u16, u16)) {
        let viewport = Viewport { cols, rows };
        if self.enabled && !self.viewports.contains(&viewport) {
            self.viewports.push(viewport);
        }
    }

    pub(super) fn add_elapsed(&mut self, ms: u64) {
        if self.enabled {
            self.elapsed_ms = self.elapsed_ms.saturating_add(ms);
        }
    }

    pub(super) fn record_warnings(&mut self, warnings: &[LayoutWarning]) {
        if self.enabled {
            self.warnings.extend_from_slice(warnings);
        }
    }

    /// Refuses the fields the runner chooses itself, checks the name and scale, and numbers the
    /// frame. The number counts every valid `snapshot` of the script.
    pub(super) fn plan_frame(&mut self, args: &SnapshotArgs) -> Result<FramePlan, ProtocolError> {
        if args.svg_path.is_some() {
            return Err(ProtocolError::ScriptOutputField("svg_path"));
        }
        if args.png_path.is_some() {
            return Err(ProtocolError::ScriptOutputField("png_path"));
        }
        if args.json_path.is_some() {
            return Err(ProtocolError::ScriptOutputField("json_path"));
        }
        if let Some(name) = &args.name {
            validate_name(name)?;
        }
        capture::validate_scale(args.scale)?;
        self.snapshots += 1;
        Ok(FramePlan {
            index: self.snapshots,
            name: args.name.clone(),
            scale: args.scale,
            pointer: args.pointer,
            view: args.view.unwrap_or(export::DEFAULT_VIEW_BESIDE_PICTURE),
        })
    }

    /// Writes the SVG and PNG of a planned frame and records it. A failed write marks the
    /// response `ok: false` and records no frame.
    pub(super) fn write_frame(
        &mut self,
        headless: &Headless,
        plan: FramePlan,
        pointer: Option<(u16, u16)>,
        mut response: Response,
    ) -> Response {
        let name = plan
            .name
            .unwrap_or_else(|| format!("{DEFAULT_FRAME_PREFIX}{}", headless.frame_id()));
        let stem = format!("{:0width$}-{name}", plan.index, width = FRAME_DIGITS);
        let frames = self.out_dir.join(FRAMES_DIR);
        let files = CaptureArgs {
            svg_path: Some(
                frames
                    .join(format!("{stem}.{EXT_SVG}"))
                    .display()
                    .to_string(),
            ),
            png_path: Some(
                frames
                    .join(format!("{stem}.{EXT_PNG}"))
                    .display()
                    .to_string(),
            ),
            scale: plan.scale,
            pointer: plan.pointer,
        };
        let json_path = frames
            .join(format!("{stem}.{EXT_JSON}"))
            .display()
            .to_string();
        let json = export::script_request(headless, json_path, plan.view);
        match capture::write_frame(headless, Some(&files), json.as_ref(), pointer) {
            Ok(written) => {
                self.record_frame(headless, &name, &stem, &written);
                response.images = written.images;
                response.json = written.json;
            }
            Err(err) => {
                response.ok = false;
                response.error = Some(frame_failure_message(&err));
            }
        }
        response
    }

    /// Plans and writes a `win_strip` image pair inside a script run, recording no JSON export.
    pub(super) fn write_strip_frame(
        &mut self,
        headless: &Headless,
        buffer: &oxysol_snapshot::Buffer,
        args: &WinStripArgs,
        fallback_name: &str,
    ) -> Result<Response, ProtocolError> {
        if args.svg_path.is_some() {
            return Err(ProtocolError::ScriptOutputField("svg_path"));
        }
        if args.png_path.is_some() {
            return Err(ProtocolError::ScriptOutputField("png_path"));
        }
        if let Some(name) = &args.name {
            validate_name(name)?;
        }
        capture::validate_scale(args.scale)?;
        self.snapshots += 1;
        let name = args.name.as_deref().unwrap_or(fallback_name);
        let stem = format!("{:0width$}-{name}", self.snapshots, width = FRAME_DIGITS);
        let frames = self.out_dir.join(FRAMES_DIR);
        let svg_path = frames
            .join(format!("{stem}.{EXT_SVG}"))
            .display()
            .to_string();
        let png_path = frames
            .join(format!("{stem}.{EXT_PNG}"))
            .display()
            .to_string();
        let mut response = Response::ok(Some(headless.frame_id()));
        match capture::write_buffer(
            buffer,
            headless.theme().default_rgb(),
            Some(&svg_path),
            Some(&png_path),
            args.scale,
        ) {
            Ok(images) => {
                if let Some(png) = images.iter().find(|i| i.format == ImageFormat::Png) {
                    let area = buffer.area;
                    self.frames.push(FrameEntry {
                        name: name.to_owned(),
                        svg: format!("{FRAMES_DIR}/{stem}.{EXT_SVG}"),
                        png: format!("{FRAMES_DIR}/{stem}.{EXT_PNG}"),
                        json: None,
                        frame_id: headless.frame_id(),
                        cols: area.width,
                        rows: area.height,
                        width: png.width,
                        height: png.height,
                    });
                }
                response.images = images;
            }
            Err(err) => {
                response.ok = false;
                response.error = Some(frame_failure_message(&err));
            }
        }
        Ok(response)
    }

    fn record_frame(
        &mut self,
        headless: &Headless,
        name: &str,
        stem: &str,
        written: &WrittenFrame,
    ) {
        let Some(png) = written.images.iter().find(|i| i.format == ImageFormat::Png) else {
            return;
        };
        let area = headless.buffer().area;
        self.frames.push(FrameEntry {
            name: name.to_owned(),
            svg: format!("{FRAMES_DIR}/{stem}.{EXT_SVG}"),
            png: format!("{FRAMES_DIR}/{stem}.{EXT_PNG}"),
            json: written
                .json
                .as_ref()
                .map(|_| format!("{FRAMES_DIR}/{stem}.{EXT_JSON}")),
            frame_id: headless.frame_id(),
            cols: area.width,
            rows: area.height,
            width: png.width,
            height: png.height,
        });
    }

    fn manifest(
        &self,
        scenario: String,
        errors: Vec<ErrorEntry>,
        exit_reason: ExitReason,
    ) -> Manifest {
        Manifest {
            version: env!("CARGO_PKG_VERSION"),
            scenario,
            seed: self.seed,
            viewports: self.viewports.clone(),
            elapsed_ms: self.elapsed_ms,
            frames: self.frames.clone(),
            errors,
            warnings: self.warnings.clone(),
            exit_reason,
        }
    }
}

/// Runs the scenario file `scenario` into the output folder `out`. A command that fails is
/// recorded and the run goes on; the manifest is written in every case.
pub fn run(
    scenario: &Path,
    out: &Path,
    default_seed: Option<u64>,
    viewport: Option<(u16, u16)>,
    strict: bool,
) -> Result<ScriptOutcome, BridgeError> {
    let text = fs::read_to_string(scenario).map_err(|source| BridgeError::ScriptRead {
        path: scenario.display().to_string(),
        source,
    })?;
    prepare_output(out)?;
    let mut dev_log = DevLog::open(&out.join(LOG_FILE))?;
    let default_size = viewport.unwrap_or((DEFAULT_COLS, DEFAULT_ROWS));
    let mut session = BridgeSession::for_script(
        default_seed,
        default_size,
        ScriptRun::new(out.to_path_buf()),
    );
    let mut errors = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let Outcome {
            response,
            cmd,
            stop,
            ..
        } = step_line(&mut session, line, Some(&mut dev_log))?;
        if !response.ok {
            errors.push(ErrorEntry {
                line: index + 1,
                cmd: cmd
                    .filter(|name| COMMANDS.contains(&name.as_str()))
                    .or_else(|| known_command_of(line)),
                message: error_message(response.error),
            });
        }
        if stop {
            break;
        }
    }
    let exit_reason = if !errors.is_empty() {
        ExitReason::CommandErrors
    } else if strict && !session.script.warnings.is_empty() {
        ExitReason::LintIssues
    } else {
        ExitReason::Ok
    };
    let manifest = session
        .script
        .manifest(scenario_text(scenario), errors, exit_reason);
    let manifest_path = out.join(MANIFEST_FILE);
    manifest::write(&manifest_path, &manifest)?;
    Ok(ScriptOutcome {
        errors: manifest.errors.len(),
        warnings: manifest.warnings.len(),
        exit_reason,
        manifest: manifest_path,
    })
}

pub(super) fn error_message(error: Option<String>) -> String {
    error
        .filter(|text| !text.trim().is_empty())
        .unwrap_or_else(|| MISSING_ERROR_MESSAGE.to_owned())
}

pub(super) fn scenario_text(scenario: &Path) -> String {
    scenario.to_string_lossy().replace('\\', "/")
}

pub(super) fn validate_name(name: &str) -> Result<(), ProtocolError> {
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_';
    let length = name.chars().count();
    if (1..=MAX_NAME_LEN).contains(&length) && name.chars().all(allowed) {
        Ok(())
    } else {
        Err(ProtocolError::InvalidFrameName(name.to_owned()))
    }
}

/// The message of a frame that cannot be written. A path in it is shown as `frames/<file>`, so the
/// log and the manifest never hold an absolute path; the cause is the operating system's message.
pub(super) fn frame_failure_message(err: &ProtocolError) -> String {
    match err {
        ProtocolError::Image(ImageError::Write { path, source }) => {
            format!("cannot write `{}`: {}", frame_path(path), describe(source))
        }
        ProtocolError::Image(ImageError::MissingFolder { path }) => {
            format!("the folder of `{}` does not exist", frame_path(path))
        }
        other => describe(other),
    }
}

fn frame_path(path: &Path) -> String {
    let file = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    format!("{FRAMES_DIR}/{file}")
}

/// The known command name in a line that failed to parse, such as a `key` without its `key`.
fn known_command_of(line: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    let name = value.get(CMD_FIELD)?.as_str()?;
    COMMANDS.contains(&name).then(|| name.to_owned())
}

/// Creates the output folder, or clears the output of an earlier run in it, and writes the marker
/// first. A folder that is not empty and not the output of a run is refused before anything in it
/// is touched.
fn prepare_output(out: &Path) -> Result<(), BridgeError> {
    let folder_error = |source: io::Error| BridgeError::OutputFolder {
        path: out.display().to_string(),
        source,
    };
    if out.exists() {
        let names = folder_names(out).map_err(folder_error)?;
        let ours = names.is_empty()
            || (is_ours(&names) && frames_hold_only_frames(out).map_err(folder_error)?);
        if !ours {
            return Err(BridgeError::OutputNotEmpty {
                path: out.display().to_string(),
            });
        }
        clear_earlier_run(out).map_err(folder_error)?;
    } else {
        fs::create_dir_all(out).map_err(folder_error)?;
    }
    fs::write(out.join(MARKER_FILE), b"").map_err(folder_error)?;
    fs::create_dir_all(out.join(FRAMES_DIR)).map_err(folder_error)
}

fn folder_names(out: &Path) -> io::Result<Vec<OsString>> {
    fs::read_dir(out)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect()
}

/// A folder is the output of a run when it holds the marker and nothing except the marker, `frames`,
/// `logs.jsonl` and `manifest.json`.
pub(super) fn is_ours(names: &[OsString]) -> bool {
    names.iter().any(|name| name == OsStr::new(MARKER_FILE))
        && names
            .iter()
            .all(|name| OUTPUT_FILES.iter().any(|known| name == OsStr::new(known)))
}

/// `frames/` may be cleared only when every entry in it is a frame file of a run.
fn frames_hold_only_frames(out: &Path) -> io::Result<bool> {
    let frames = out.join(FRAMES_DIR);
    if !frames.exists() {
        return Ok(true);
    }
    if !frames.is_dir() {
        return Ok(false);
    }
    Ok(folder_names(&frames)?
        .iter()
        .all(|name| name.to_str().is_some_and(is_frame_file)))
}

/// `NNNN-<name>.svg`, `.png` or `.json` with a valid frame name, the names a run gives its frames.
pub(super) fn is_frame_file(file: &str) -> bool {
    let Some((stem, extension)) = file.rsplit_once('.') else {
        return false;
    };
    let Some((number, name)) = stem.split_once('-') else {
        return false;
    };
    FRAME_EXTENSIONS.contains(&extension)
        && number.len() >= FRAME_DIGITS
        && number.bytes().all(|byte| byte.is_ascii_digit())
        && validate_name(name).is_ok()
}

fn clear_earlier_run(out: &Path) -> io::Result<()> {
    ignore_missing(fs::remove_dir_all(out.join(FRAMES_DIR)))?;
    ignore_missing(fs::remove_file(out.join(LOG_FILE)))?;
    ignore_missing(fs::remove_file(out.join(MANIFEST_FILE)))
}

fn ignore_missing(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(source) if source.kind() != io::ErrorKind::NotFound => Err(source),
        _ => Ok(()),
    }
}
