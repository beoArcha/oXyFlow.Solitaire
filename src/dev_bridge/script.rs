//! The batch runner of `--dev-script <file> --dev-out <dir>`. It runs a scenario file through the
//! same session as the stdin bridge, with no terminal, and writes the numbered frames, the
//! structured log and the manifest into the output folder.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use oxysol_tui::Headless;

use super::capture::{self, ImageFormat, ImageInfo};
use super::describe;
use super::log::DevLog;
use super::manifest::{self, ErrorEntry, FrameEntry, MANIFEST_FILE, Manifest, Viewport};
use super::protocol::{CaptureArgs, DEFAULT_COLS, DEFAULT_ROWS, Response, SnapshotArgs};
use super::{BridgeError, BridgeSession, Outcome, ProtocolError, step_line};

/// Name of the structured log in the output folder.
pub const LOG_FILE: &str = "logs.jsonl";
const FRAMES_DIR: &str = "frames";
const DEFAULT_FRAME_PREFIX: &str = "frame-";
const MAX_NAME_LEN: usize = 64;
const EARLIER_RUN_FILES: [&str; 3] = [FRAMES_DIR, LOG_FILE, MANIFEST_FILE];

/// What a finished run left behind: how many commands failed, and where the manifest is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptOutcome {
    pub errors: usize,
    pub manifest: PathBuf,
}

/// The state a script run adds to the session: the output folder, the frames and the facts the
/// manifest reports. A session without a script keeps the default value, which records nothing.
#[derive(Debug, Clone, Default)]
pub struct ScriptRun {
    enabled: bool,
    out_dir: PathBuf,
    snapshots: u32,
    started: bool,
    seed: Option<u64>,
    viewports: Vec<Viewport>,
    frames: Vec<FrameEntry>,
    elapsed_ms: u64,
}

/// A validated `snapshot` of a script, numbered before it is written.
pub struct FramePlan {
    index: u32,
    name: Option<String>,
    scale: Option<u32>,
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
        if !self.started {
            self.started = true;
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

    /// Refuses the fields the runner chooses itself, checks the name and scale, and numbers the
    /// frame. The number counts every valid `snapshot` of the script.
    pub(super) fn plan_frame(&mut self, args: &SnapshotArgs) -> Result<FramePlan, ProtocolError> {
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
        Ok(FramePlan {
            index: self.snapshots,
            name: args.name.clone(),
            scale: args.scale,
        })
    }

    /// Writes the SVG and PNG of a planned frame and records it. A failed write marks the
    /// response `ok: false` and records no frame.
    pub(super) fn write_frame(
        &mut self,
        headless: &Headless,
        plan: FramePlan,
        mut response: Response,
    ) -> Response {
        let name = plan
            .name
            .unwrap_or_else(|| format!("{DEFAULT_FRAME_PREFIX}{}", headless.frame_id()));
        let stem = format!("{:04}-{name}", plan.index);
        let frames = self.out_dir.join(FRAMES_DIR);
        let files = CaptureArgs {
            svg_path: Some(frames.join(format!("{stem}.svg")).display().to_string()),
            png_path: Some(frames.join(format!("{stem}.png")).display().to_string()),
            scale: plan.scale,
        };
        match capture::write_frame(headless, Some(&files)) {
            Ok(images) => {
                self.record_frame(headless, &name, &stem, &images);
                response.images = images;
            }
            Err(err) => {
                response.ok = false;
                response.error = Some(describe(&err));
            }
        }
        response
    }

    fn record_frame(&mut self, headless: &Headless, name: &str, stem: &str, images: &[ImageInfo]) {
        let Some(png) = images.iter().find(|image| image.format == ImageFormat::Png) else {
            return;
        };
        let area = headless.buffer().area;
        self.frames.push(FrameEntry {
            name: name.to_owned(),
            svg: format!("{FRAMES_DIR}/{stem}.svg"),
            png: format!("{FRAMES_DIR}/{stem}.png"),
            frame_id: headless.frame_id(),
            cols: area.width,
            rows: area.height,
            width: png.width,
            height: png.height,
        });
    }

    fn manifest(&self, scenario: String, errors: Vec<ErrorEntry>) -> Manifest {
        Manifest {
            version: env!("CARGO_PKG_VERSION"),
            scenario,
            seed: self.seed,
            viewports: self.viewports.clone(),
            elapsed_ms: self.elapsed_ms,
            frames: self.frames.clone(),
            errors,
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
                cmd,
                message: response.error.unwrap_or_default(),
            });
        }
        if stop {
            break;
        }
    }
    let manifest = session.script.manifest(scenario_text(scenario), errors);
    let manifest_path = out.join(MANIFEST_FILE);
    manifest::write(&manifest_path, &manifest)?;
    Ok(ScriptOutcome {
        errors: manifest.errors.len(),
        manifest: manifest_path,
    })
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

/// Creates the output folder, or clears an earlier run's files in it. A folder with anything else
/// in it is refused before any file is touched.
fn prepare_output(out: &Path) -> Result<(), BridgeError> {
    let folder_error = |source: io::Error| BridgeError::OutputFolder {
        path: out.display().to_string(),
        source,
    };
    if out.exists() {
        let names = folder_names(out).map_err(folder_error)?;
        if !is_earlier_run(&names) {
            return Err(BridgeError::OutputNotEmpty {
                path: out.display().to_string(),
            });
        }
        clear_earlier_run(out).map_err(folder_error)?;
    }
    fs::create_dir_all(out.join(FRAMES_DIR)).map_err(folder_error)
}

fn folder_names(out: &Path) -> io::Result<Vec<OsString>> {
    fs::read_dir(out)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect()
}

pub(super) fn is_earlier_run(names: &[OsString]) -> bool {
    names.is_empty()
        || (names.iter().any(|name| name == OsStr::new(MANIFEST_FILE))
            && names.iter().all(|name| {
                EARLIER_RUN_FILES
                    .iter()
                    .any(|known| name == OsStr::new(known))
            }))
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
