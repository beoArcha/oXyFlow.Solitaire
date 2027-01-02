//! Headless driver of the real `App` over `TestBackend` and [`VirtualClock`].
//! Single-threaded and deterministic: in-memory storage, simulated audio, recording clipboard,
//! sequential seed counter and synchronous solver.

pub mod actions;
pub mod lint;
mod play;
mod strip;
mod win;

#[cfg(test)]
mod action_tests;
#[cfg(test)]
mod play_tests;
#[cfg(test)]
mod snapshot_tests;
#[cfg(test)]
mod tests;

use std::cell::{Cell, Ref, RefCell};
use std::io;
use std::rc::Rc;

use oxysol_core::Variant;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

pub use self::actions::ActionError;
use self::lint::{LayoutWarning, LintInput};
pub use self::strip::{
    DEFAULT_STRIP_FRAMES, RenderedStripFrame, STRIP_COUNTS, StripFrame, strip_frames, strip_label,
};

use crate::app::snapshot::{UiSnapshot, WinPieceSnapshot};
use crate::app::{App, Deps, DisplayDeps};
use crate::audio::simulated::{SimulatedAudio, SimulatedSound};
use crate::audio::{AudioStatus, PieceInfo, StyleInfo};
use crate::caps::{ColorDepth, TerminalCaps};
use crate::click_targets::Target;
use crate::clock::{Clock, Date, Instant, VirtualClock, Zone};
use crate::input::Input;
use crate::settings::Settings;
use crate::solver::SyncSolver;
use crate::storage::SavedGame;
use crate::storage::memory::MemoryStorage;
use crate::terminal;
use crate::test_doubles::{
    ClipboardLog, ExporterLog, RecordingClipboard, RecordingExporter, SharedStorage, sound_styles,
};
use crate::theme::{Theme, UserTheme};
use crate::trace::{self, LayoutTrace};

/// Configuration for building a [`Headless`] session.
#[derive(Debug, Clone)]
pub struct HeadlessConfig {
    pub cols: u16,
    pub rows: u16,
    pub caps: TerminalCaps,
    pub settings: Option<Settings>,
    pub saved: Option<SavedGame>,
    pub audio_status: AudioStatus,
    /// The pieces of the simulated sound output, which plays them on the virtual clock.
    pub pieces: Vec<PieceInfo>,
    pub start_seed: Option<u64>,
    /// Starts like a run with `--ascii`.
    pub start_ascii: bool,
    pub seed_start: u64,
    pub celebration_seed: u64,
    pub sound_styles: Vec<StyleInfo>,
    pub version: &'static str,
    pub zone: Zone,
    pub base_time: Option<Instant>,
    /// The day the session starts on, at midnight UTC. Without one the dates begin at 1970-01-01 and
    /// the seasons do not follow them, so a plain session asks nothing.
    pub start_date: Option<Date>,
}

/// Default terminal width for a headless session, matching the dev bridge default.
const DEFAULT_COLS: u16 = 120;
/// Default terminal height for a headless session, matching the dev bridge default.
const DEFAULT_ROWS: u16 = 40;

impl Default for HeadlessConfig {
    fn default() -> Self {
        Self {
            cols: DEFAULT_COLS,
            rows: DEFAULT_ROWS,
            caps: TerminalCaps {
                color: ColorDepth::TrueColor,
                unicode: true,
                remote: false,
            },
            settings: None,
            saved: None,
            audio_status: AudioStatus::NotBuilt,
            pieces: Vec::new(),
            start_seed: None,
            start_ascii: false,
            seed_start: 1,
            celebration_seed: 1,
            sound_styles: sound_styles(),
            version: env!("CARGO_PKG_VERSION"),
            zone: Zone::Utc,
            base_time: None,
            start_date: None,
        }
    }
}

/// Deterministic, single-threaded driver of [`App`] over `TestBackend` and [`VirtualClock`].
pub struct Headless {
    app: App,
    terminal: Terminal<TestBackend>,
    clock: VirtualClock,
    wall_ms: Rc<Cell<i64>>,
    start_ms: i64,
    frame_id: u64,
    storage: Rc<RefCell<MemoryStorage>>,
    clipboard: Rc<RefCell<ClipboardLog>>,
    exporter: Rc<RefCell<ExporterLog>>,
    sound: Rc<RefCell<SimulatedSound>>,
    last_trace: LayoutTrace,
    prev_snapshot: Option<UiSnapshot>,
    warnings: Vec<LayoutWarning>,
}

fn draw_traced(terminal: &mut Terminal<TestBackend>, app: &mut App) -> LayoutTrace {
    let size = terminal.size().unwrap_or_else(|never| match never {});
    let viewport = Rect::new(0, 0, size.width, size.height);
    let (_, trace) = trace::capture(viewport, || {
        terminal.clear().unwrap_or_else(|never| match never {});
        terminal
            .draw(|frame| app.draw(frame))
            .unwrap_or_else(|never| match never {});
    });
    trace
}

/// Appends the findings of `frame` to `all`, keeping one of each: the same code, severity, place
/// and message describe one problem, however many frames it was drawn in.
fn collect_warnings(all: &mut Vec<LayoutWarning>, frame: &[LayoutWarning]) {
    for warning in frame {
        let known = all.iter().any(|seen| {
            seen.code == warning.code
                && seen.severity == warning.severity
                && seen.rect == warning.rect
                && seen.message == warning.message
        });
        if !known {
            all.push(warning.clone());
        }
    }
}

impl Headless {
    /// Starts a headless session with `config`, drawing the initial frame (`frame_id = 0`).
    pub fn new(config: HeadlessConfig) -> io::Result<Self> {
        let mut memory = MemoryStorage::new();
        memory.settings = config.settings;
        if let Some(saved) = config.saved {
            memory.saved.save(&saved);
        }
        let storage = Rc::new(RefCell::new(memory));
        let clipboard = Rc::new(RefCell::new(ClipboardLog::default()));
        let exporter = Rc::new(RefCell::new(ExporterLog::default()));
        let mut next_seed = config.seed_start;
        let start_ms = config.start_date.map_or(0, Date::unix_ms);
        let wall_ms = Rc::new(Cell::new(start_ms));
        let clock = config
            .base_time
            .map_or_else(VirtualClock::new, VirtualClock::from_instant);
        let audio = SimulatedAudio::new(config.audio_status, config.pieces);
        let sound = audio.sound();
        let mut app = App::new(
            Deps {
                storage: Box::new(SharedStorage(Rc::clone(&storage))),
                audio: Box::new(audio),
                clipboard: Box::new(RecordingClipboard(Rc::clone(&clipboard))),
                exporter: Box::new(RecordingExporter(Rc::clone(&exporter))),
                caps: config.caps,
                seeds: Box::new(move || {
                    let seed = next_seed;
                    next_seed = next_seed.wrapping_add(1);
                    seed
                }),
                unix_ms: {
                    let wall_ms = Rc::clone(&wall_ms);
                    Box::new(move || wall_ms.get())
                },
                seasons_follow_date: config.start_date.is_some(),
                celebration_seed: config.celebration_seed,
                start_seed: config.start_seed,
                start_game: None,
                start_locale: None,
                start_ascii: config.start_ascii,
                sound_styles: config.sound_styles,
                user_theme: UserTheme::Missing,
                solver: Box::new(SyncSolver::default()),
                display: DisplayDeps::none(),
                version: config.version,
                zone: config.zone,
                catalog: oxysol_core::Catalog::STANDARD,
            },
            clock.now(),
        );
        let mut terminal = Terminal::new(TestBackend::new(config.cols, config.rows))
            .unwrap_or_else(|never| match never {});
        app.handle(Input::Tick, clock.now());
        let last_trace = draw_traced(&mut terminal, &mut app);
        let snapshot = app.snapshot();
        let warnings = lint::check(&LintInput {
            trace: &last_trace,
            snapshot: &snapshot,
            buffer: terminal.backend().buffer(),
            prev_snapshot: None,
            frame_id: 0,
        });
        Ok(Self {
            app,
            terminal,
            clock,
            wall_ms,
            start_ms,
            frame_id: 0,
            storage,
            clipboard,
            exporter,
            sound,
            last_trace,
            prev_snapshot: None,
            warnings,
        })
    }

    /// The virtual clock as Unix milliseconds from the start of the session, the date a headless run shows.
    fn sync_wall_ms(&self) {
        let now = i64::try_from(self.clock.elapsed().as_millis()).unwrap_or(i64::MAX);
        self.wall_ms.set(self.start_ms.saturating_add(now));
    }

    /// Gives the history rows a step added the virtual date of the step: the in-memory storage
    /// has no clock of its own, so its id-based time would not follow the virtual clock.
    fn stamp_new_rows(&mut self, before: usize) {
        let now = self.wall_ms.get();
        let mut storage = self.storage.borrow_mut();
        for row in storage.history.iter_mut().skip(before) {
            row.started_at_ms = now;
        }
    }

    fn history_rows(&self) -> usize {
        self.storage.borrow().history.len()
    }

    /// Starts `variant` at `seed` (or the next counter seed) and redraws frame `frame_id`.
    pub fn start_game(&mut self, variant: Variant, seed: Option<u64>, undo_allowed: bool) {
        let rows_before = self.history_rows();
        self.sync_wall_ms();
        self.app.handle(Input::Tick, self.clock.now());
        self.app.apply(crate::effect::Effect::Start {
            variant,
            seed,
            undo_allowed,
        });
        self.app.dispatch_events();
        self.stamp_new_rows(rows_before);
        self.last_trace = draw_traced(&mut self.terminal, &mut self.app);
        let snapshot = self.app.snapshot();
        self.warnings = lint::check(&LintInput {
            trace: &self.last_trace,
            snapshot: &snapshot,
            buffer: self.terminal.backend().buffer(),
            prev_snapshot: self.prev_snapshot.as_ref(),
            frame_id: self.frame_id,
        });
    }

    /// Runs one synchronous step via the shared terminal step function and increments `frame_id`.
    pub fn step(&mut self, input: Input) -> io::Result<()> {
        let rows_before = self.history_rows();
        self.sync_wall_ms();
        let prev = self.app.snapshot();
        let mut drawn_trace = None;
        let Self {
            app,
            terminal,
            clock,
            ..
        } = self;
        terminal::step(app, clock, input, &mut |app| {
            drawn_trace = Some(draw_traced(terminal, app));
            Ok(())
        })?;
        self.stamp_new_rows(rows_before);
        self.record_frame(prev, drawn_trace);
        Ok(())
    }

    /// Counts the frame a step drew: the counter, the layout trace and the linter's findings, and
    /// keeps the snapshot the next frame is compared with. A step that drew nothing keeps no
    /// findings.
    fn record_frame(&mut self, prev: UiSnapshot, trace: Option<LayoutTrace>) {
        self.frame_id += 1;
        match trace {
            Some(trace) => {
                self.last_trace = trace;
                let snapshot = self.app.snapshot();
                self.warnings = lint::check(&LintInput {
                    trace: &self.last_trace,
                    snapshot: &snapshot,
                    buffer: self.terminal.backend().buffer(),
                    prev_snapshot: Some(&prev),
                    frame_id: self.frame_id,
                });
            }
            None => self.warnings.clear(),
        }
        self.prev_snapshot = Some(prev);
    }

    /// Resizes the backing `TestBackend` and steps with [`Input::Resize`].
    pub fn resize(&mut self, cols: u16, rows: u16) -> io::Result<()> {
        self.terminal.backend_mut().resize(cols, rows);
        self.step(Input::Resize(cols, rows))
    }

    /// Steps each of `inputs`, appending the layout warnings of every frame it draws to `warnings`
    /// without duplicates, and stops at the first failing step. The warnings of the frames that ran
    /// before a failure stay in `warnings`.
    pub fn step_all(
        &mut self,
        inputs: impl IntoIterator<Item = Input>,
        warnings: &mut Vec<LayoutWarning>,
    ) -> io::Result<()> {
        for input in inputs {
            self.step(input)?;
            collect_warnings(warnings, &self.warnings);
        }
        Ok(())
    }

    /// Advances the virtual clock by `ms` milliseconds and steps with [`Input::Tick`].
    pub fn tick(&mut self, ms: u64) -> io::Result<()> {
        self.clock.advance_ms(ms);
        self.step(Input::Tick)
    }

    /// Current frame counter (0 after construction, incremented for each stepped frame).
    pub fn frame_id(&self) -> u64 {
        self.frame_id
    }

    /// Ratatui cell buffer of the last rendered frame.
    pub fn buffer(&self) -> &Buffer {
        self.terminal.backend().buffer()
    }

    /// Plain text lines of the `cols × rows` grid.
    pub fn lines(&self) -> Vec<String> {
        let buffer = self.buffer();
        let area = buffer.area;
        (0..area.height)
            .map(|y| (0..area.width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    /// Plain text `cols × rows` grid joined with newlines.
    pub fn text_frame(&self) -> String {
        self.lines().join("\n")
    }

    /// Read-only snapshot of the current UI state.
    pub fn snapshot(&self) -> UiSnapshot {
        let mut snapshot = self.app.snapshot();
        if let Some(win) = snapshot.win.as_mut()
            && win.sound
            && let Some(piece) = self.sound.borrow().win_piece.as_ref()
            && piece.id == win.id
        {
            win.piece = Some(WinPieceSnapshot {
                id: piece.id.clone(),
                title: piece.title.clone(),
                length_ms: u64::try_from(piece.length.as_millis()).unwrap_or(u64::MAX),
                position_ms: u64::try_from(piece.position.as_millis()).unwrap_or(u64::MAX),
                playing: piece.playing,
            });
        }
        snapshot
    }

    /// What a click reaches by name on the last drawn frame.
    pub fn targets(&self) -> Vec<Target> {
        self.app.targets()
    }

    /// The virtual clock driving this session.
    pub fn clock(&self) -> &VirtualClock {
        &self.clock
    }

    /// The underlying application.
    pub fn app(&self) -> &App {
        &self.app
    }

    /// Resolved theme of the application.
    pub fn theme(&self) -> &Theme {
        self.app.theme()
    }

    /// Mutable access to the underlying application.
    pub fn app_mut(&mut self) -> &mut App {
        &mut self.app
    }

    /// Whether the application requested exit.
    pub fn should_quit(&self) -> bool {
        self.app.should_quit()
    }

    /// Texts written to the recording clipboard, in order.
    pub fn clipboard_copies(&self) -> Vec<String> {
        self.clipboard.borrow().copies.clone()
    }

    /// Games written to the recording exporter, in order.
    pub fn exports(&self) -> Vec<crate::test_doubles::ExportedGame> {
        self.exporter.borrow().exports.clone()
    }

    /// Shared in-memory storage backing this session.
    pub fn storage(&self) -> Ref<'_, MemoryStorage> {
        self.storage.borrow()
    }

    /// Layout trace recorded during the last drawn frame.
    pub fn trace(&self) -> &LayoutTrace {
        &self.last_trace
    }

    /// Layout linter warnings produced for the last drawn frame.
    pub fn warnings(&self) -> &[LayoutWarning] {
        &self.warnings
    }

    /// Snapshot of the frame before the last [`Headless::step`], if any.
    pub fn prev_snapshot(&self) -> Option<&UiSnapshot> {
        self.prev_snapshot.as_ref()
    }
}
