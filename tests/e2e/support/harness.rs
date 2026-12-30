//! The in-process harness of decision T-12: the real `App` on a `TestBackend`, with
//! `SqliteStorage` in a temporary folder, a recording `Audio` double and a fixed seed. The clock
//! is the instant the `App` was built at, and only the tests advance it, so no test depends on real
//! time or on the home directory.

use std::cell::{RefCell, RefMut};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use oxysol::snapshot::FileExporter;
use oxysol::storage::SqliteStorage;
use oxysol_core::{Session, Variant};
use oxysol_tui::DisplayDeps;
use oxysol_tui::audio::PieceInfo;
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use oxysol_tui::i18n::Locale;
use oxysol_tui::settings::TerminalKind;
use oxysol_tui::text_width as width;
use oxysol_tui::theme::UserTheme;
use oxysol_tui::{
    App, AudioStatus, Clipboard, ClipboardError, Deps, Exporter, Input, Modal, NullClipboard,
    NullExporter, NullSolver, SavedGame, Screen, Settings, Solver, SoundCue, Storage, StyleInfo,
    Zone,
};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use tempfile::TempDir;

use super::solver::SolverDesk;
use super::sound::{RecordingAudio, Sound};

/// The size of the `TestBackend` a harness draws on unless its [`Setup`] names another.
const DEFAULT_SIZE: (u16, u16) = (120, 40);

/// The smallest terminal the game is played on.
pub(crate) const MINIMUM_SIZE: (u16, u16) = (100, 30);

/// The narrowest terminal with the side panels, and one with room to spare.
pub(crate) const STANDARD_SIZE: (u16, u16) = (130, 40);
pub(crate) const WIDE_SIZE: (u16, u16) = (200, 60);

/// The seed every new game is dealt from, whatever in the application asks for a fresh seed.
const FIXED_SEED: u64 = 5;

/// More presses of one key than any walk of a journey needs.
const MOST_PRESSES: usize = 60;

/// The name of the database file inside the harness folder.
const DB_FILE: &str = "oxysol.db";

/// `Clipboard` double that keeps every text it is given, in order.
struct RecordingClipboard(Rc<RefCell<Vec<String>>>);

impl Clipboard for RecordingClipboard {
    fn copy(&mut self, text: &str) -> Result<(), ClipboardError> {
        self.0.borrow_mut().push(text.to_owned());
        Ok(())
    }
}

/// What a harness starts with, where it differs from a first start on a true-color terminal.
pub(crate) struct Setup {
    pub(crate) size: (u16, u16),
    pub(crate) caps: TerminalCaps,
    pub(crate) start_game: Option<Variant>,
    pub(crate) start_seed: Option<u64>,
    pub(crate) start_locale: Option<Locale>,
    pub(crate) start_ascii: bool,
    pub(crate) user_theme: UserTheme,
    /// Settings written to the database before the start, over any that an earlier run saved; `None`
    /// keeps those.
    pub(crate) stored_settings: Option<Settings>,
    /// A game written to the database as the one an earlier run left, for the menu to resume.
    pub(crate) saved_game: Option<Session>,
    pub(crate) zone: Zone,
    /// Whether a clipboard takes copies and exports reach the folder of the database; without it
    /// both fail.
    pub(crate) copies_and_exports: bool,
    /// Where every new game without a chosen seed gets its seed.
    pub(crate) fresh_seeds: Box<dyn FnMut() -> u64>,
    /// The terminal the application believes to run in.
    pub(crate) terminal: TerminalKind,
    /// Whether the audio double has an output, and if not, why.
    pub(crate) audio_status: AudioStatus,
    /// The pieces of music and the win pieces it can play.
    pub(crate) pieces: Vec<PieceInfo>,
    /// The solver a test answers for; without it every deal and position stays unknown at once.
    pub(crate) solver: Option<SolverDesk>,
    /// Keep SQLite's real journal and sync settings; set on durability, reopen and corruption tests.
    pub(crate) durable_storage: bool,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            size: DEFAULT_SIZE,
            caps: TerminalCaps {
                color: ColorDepth::TrueColor,
                unicode: true,
                remote: false,
            },
            start_game: None,
            start_seed: None,
            start_locale: None,
            start_ascii: false,
            user_theme: UserTheme::Missing,
            stored_settings: None,
            saved_game: None,
            zone: Zone::Utc,
            copies_and_exports: false,
            fresh_seeds: Box::new(|| FIXED_SEED),
            terminal: TerminalKind::Linux,
            audio_status: AudioStatus::Ready,
            pieces: Vec::new(),
            solver: None,
            durable_storage: false,
        }
    }
}

impl Setup {
    /// A first start at [`MINIMUM_SIZE`].
    pub(crate) fn at_minimum_size() -> Self {
        Self {
            size: MINIMUM_SIZE,
            ..Self::default()
        }
    }

    /// A start at [`MINIMUM_SIZE`] by a player who answered the low-vision offer before.
    pub(crate) fn returning_player() -> Self {
        Self::with_settings(Settings {
            low_vision_offered: true,
            ..Settings::default()
        })
    }

    /// A start at [`MINIMUM_SIZE`] with `settings` stored by a former one.
    pub(crate) fn with_settings(settings: Settings) -> Self {
        Self {
            stored_settings: Some(settings),
            ..Self::at_minimum_size()
        }
    }

    /// Starts the application on the database file inside `folder`, which the caller keeps alive.
    pub(crate) fn open(self, folder: &Path) -> Harness {
        Harness::build(folder.join(DB_FILE), None, self)
    }
}

/// The application with its storage, audio double and terminal, driven one input at a time.
pub(crate) struct Harness {
    pub(crate) app: App,
    terminal: Terminal<TestBackend>,
    now: Instant,
    #[allow(
        dead_code,
        reason = "the folder must live as long as the database inside it; the harness and its folder end with the test"
    )]
    dir: Option<TempDir>,
    db_file: PathBuf,
    sound: Rc<RefCell<Sound>>,
    copied: Rc<RefCell<Vec<String>>>,
}

impl Harness {
    /// A harness whose database sits in a new temporary folder, removed when the harness ends.
    pub(crate) fn new() -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder for the harness database");
        let db_file = dir.path().join(DB_FILE);
        Self::build(db_file, Some(dir), Setup::default())
    }

    fn build(db_file: PathBuf, dir: Option<TempDir>, setup: Setup) -> Self {
        let mut storage = if setup.durable_storage {
            SqliteStorage::open_file(&db_file)
        } else {
            SqliteStorage::open_file_unsynced_for_tests(&db_file)
        }
        .expect("the harness database opens in its temporary folder");
        if let Some(settings) = &setup.stored_settings {
            storage
                .save_settings(settings)
                .expect("the stored settings are written");
        }
        if let Some(session) = &setup.saved_game {
            let undo_allowed = setup
                .stored_settings
                .as_ref()
                .is_none_or(|s| s.undo_allowed);
            leave_game(&mut storage, session, undo_allowed);
        }
        let sound = Sound::new(setup.audio_status);
        let copied = Rc::new(RefCell::new(Vec::new()));
        let (clipboard, exporter): (Box<dyn Clipboard>, Box<dyn Exporter>) =
            match db_file.parent().filter(|_| setup.copies_and_exports) {
                Some(folder) => (
                    Box::new(RecordingClipboard(Rc::clone(&copied))),
                    Box::new(FileExporter::new(folder, setup.zone)),
                ),
                None => (Box::new(NullClipboard), Box::new(NullExporter)),
            };
        let solver: Box<dyn Solver> = match setup.solver {
            Some(desk) => Box::new(desk),
            None => Box::new(NullSolver::default()),
        };
        let mut display = DisplayDeps::none();
        display.facts.kind = setup.terminal;
        let mut app = App::new(
            Deps {
                storage: Box::new(storage),
                audio: Box::new(RecordingAudio::new(&sound, setup.pieces)),
                clipboard,
                exporter,
                caps: setup.caps,
                seeds: setup.fresh_seeds,
                unix_ms: Box::new(|| 0),
                seasons_follow_date: false,
                celebration_seed: 0,
                start_seed: setup.start_seed,
                start_game: setup.start_game,
                start_locale: setup.start_locale,
                start_ascii: setup.start_ascii,
                sound_styles: vec![
                    StyleInfo {
                        id: "default".to_owned(),
                        name: "Default".to_owned(),
                    },
                    StyleInfo {
                        id: "retro".to_owned(),
                        name: "Retro".to_owned(),
                    },
                ],
                user_theme: setup.user_theme,
                solver,
                display,
                version: env!("OXYSOL_VERSION"),
                zone: setup.zone,
                catalog: oxysol_core::Catalog::STANDARD,
            },
            Instant::now(),
        );
        let (columns, rows) = setup.size;
        let mut terminal = Terminal::new(TestBackend::new(columns, rows))
            .expect("the harness terminal is created");
        let now = app.now();
        app.handle(Input::Tick, now);
        terminal
            .draw(|frame| app.draw(frame))
            .expect("the harness draws its first frame");
        Self {
            app,
            terminal,
            now,
            dir,
            db_file,
            sound,
            copied,
        }
    }

    /// The database file of this harness.
    pub(crate) fn db_file(&self) -> &Path {
        &self.db_file
    }

    /// How many cues the audio double has been asked to play so far: a mark for [`Self::cues_since`].
    pub(crate) fn cue_count(&self) -> usize {
        self.sound.borrow().cues.len()
    }

    /// Every cue played since `mark` (see [`Self::cue_count`]), in order.
    pub(crate) fn cues_since(&self, mark: usize) -> Vec<SoundCue> {
        self.sound.borrow().cues[mark..].to_vec()
    }

    /// What the audio double was asked for and does now.
    pub(crate) fn sound(&self) -> RefMut<'_, Sound> {
        self.sound.borrow_mut()
    }

    /// Every text the clipboard double took, in order.
    pub(crate) fn copied(&self) -> Vec<String> {
        self.copied.borrow().clone()
    }

    /// The screen behind the modal layer.
    pub(crate) fn screen(&self) -> Screen {
        self.app.screen()
    }

    /// The open modal, if any.
    pub(crate) fn modal(&self) -> Option<&Modal> {
        self.app.modal()
    }

    /// Whether the application asked to quit.
    pub(crate) fn should_quit(&self) -> bool {
        self.app.should_quit()
    }

    /// Hands one input to the application at the harness clock.
    pub(crate) fn send(&mut self, input: Input) {
        self.app.handle(input, self.now);
    }

    /// Presses `code`, with Shift for an upper-case letter as a terminal reports it.
    pub(crate) fn press(&mut self, code: KeyCode) {
        let modifiers = if matches!(code, KeyCode::Char(c) if c.is_uppercase()) {
            KeyModifiers::SHIFT
        } else {
            KeyModifiers::NONE
        };
        self.press_with(code, modifiers);
    }

    /// Presses `code` until `reached`, and fails with the screen when that never comes.
    pub(crate) fn press_until(
        &mut self,
        code: KeyCode,
        mut reached: impl FnMut(&mut Self) -> bool,
    ) {
        for _ in 0..MOST_PRESSES {
            if reached(self) {
                return;
            }
            self.press(code);
        }
        assert!(
            reached(self),
            "{MOST_PRESSES} presses of {code:?} did not lead there:\n{}",
            self.text()
        );
    }

    /// Presses `code` with exactly these `modifiers`.
    pub(crate) fn press_with(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        self.send(Input::Key(KeyEvent::new(code, modifiers)));
    }

    /// Changes the size of the terminal and tells the application, as the event loop would.
    pub(crate) fn resize(&mut self, columns: u16, rows: u16) {
        self.terminal.backend_mut().resize(columns, rows);
        self.send(Input::Resize(columns, rows));
    }

    /// Presses the character `c` as a player types it.
    pub(crate) fn type_char(&mut self, c: char) {
        self.press(KeyCode::Char(c));
    }

    /// Reports the mouse event `kind` at the cell.
    pub(crate) fn mouse(&mut self, kind: MouseEventKind, cell: (u16, u16)) {
        self.mouse_with(kind, cell, KeyModifiers::NONE);
    }

    /// Reports the mouse event `kind` at the cell with these `modifiers` held.
    pub(crate) fn mouse_with(
        &mut self,
        kind: MouseEventKind,
        (column, row): (u16, u16),
        modifiers: KeyModifiers,
    ) {
        self.send(Input::Mouse(MouseEvent {
            kind,
            column,
            row,
            modifiers,
        }));
    }

    /// Clicks the cell at (`column`, `row`) with the left mouse button.
    pub(crate) fn click(&mut self, column: u16, row: u16) {
        self.mouse(MouseEventKind::Down(MouseButton::Left), (column, row));
        self.mouse(MouseEventKind::Up(MouseButton::Left), (column, row));
    }

    /// Clicks the middle of the first drawn occurrence of `needle`; `false` when it is not drawn.
    pub(crate) fn click_text(&mut self, needle: &str) -> bool {
        let Some((column, row)) = self.find(needle) else {
            return false;
        };
        let half = u16::try_from(needle.chars().count() / 2).unwrap_or(u16::MAX);
        self.click(column.saturating_add(half), row);
        true
    }

    /// Clicks the drawn text `needle`, which the screen must show.
    pub(crate) fn click_on(&mut self, needle: &str) {
        assert!(
            self.click_text(needle),
            "{needle} is not drawn:\n{}",
            self.text()
        );
    }

    /// The settings as the database holds them now.
    pub(crate) fn saved_settings(&self) -> Settings {
        SqliteStorage::open_file(&self.db_file)
            .expect("the harness database opens a second time")
            .load_settings()
            .expect("the settings are read")
            .expect("settings are stored")
    }

    /// Advances the harness clock by `seconds` and sends a tick, as the event loop would.
    pub(crate) fn advance_secs(&mut self, seconds: u64) {
        self.advance(Duration::from_secs(seconds));
    }

    /// Advances the harness clock by `time` and sends a tick, as the event loop would.
    pub(crate) fn advance(&mut self, time: Duration) {
        self.now += time;
        self.send(Input::Tick);
    }

    /// Renders one frame of the current screen.
    pub(crate) fn draw(&mut self) {
        self.terminal
            .draw(|frame| self.app.draw(frame))
            .expect("the harness draws the screen");
    }

    /// Draws the current screen and gives its cells.
    pub(crate) fn buffer(&mut self) -> &Buffer {
        self.draw();
        self.terminal.backend().buffer()
    }

    /// Draws the current screen and reads its lines of text, one character per cell. The cell a wide
    /// character covers reads as a space: the backend leaves there what an earlier frame drew.
    pub(crate) fn lines(&mut self) -> Vec<String> {
        let buffer = self.buffer();
        let area = buffer.area;
        (0..area.height)
            .map(|y| {
                let mut line = String::new();
                let mut covered = 0;
                for x in 0..area.width {
                    let symbol = buffer[(x, y)].symbol();
                    if covered > 0 {
                        line.push(' ');
                        covered -= 1;
                    } else {
                        line.push_str(symbol);
                        covered = width(symbol).saturating_sub(1);
                    }
                }
                line
            })
            .collect()
    }

    /// Draws the current screen and reads it as one text with newlines.
    pub(crate) fn text(&mut self) -> String {
        self.lines().join("\n")
    }

    /// The cell where the drawn text `needle` starts, scanning top to bottom.
    pub(crate) fn find(&mut self, needle: &str) -> Option<(u16, u16)> {
        self.lines().iter().enumerate().find_map(|(row, line)| {
            let byte = line.find(needle)?;
            let column = line[..byte].chars().count();
            Some((u16::try_from(column).ok()?, u16::try_from(row).ok()?))
        })
    }

    /// Steps `Down` in the game selection until the row with `label` has the focus marker.
    pub(crate) fn focus_variant(&mut self, label: &str) {
        let mut focused = false;
        for _ in 0..(oxysol_core::Variant::ALL.len() + 16) {
            if self
                .lines()
                .iter()
                .any(|line| is_focused_variant_line(line, label))
            {
                focused = true;
                break;
            }
            self.press(KeyCode::Down);
        }
        assert!(focused, "variant {label} was not focused");
    }
}

/// Writes `session` to `storage` as a run that ended in the middle of the game leaves it.
fn leave_game(storage: &mut SqliteStorage, session: &Session, undo_allowed: bool) {
    let (variant, seed, options) = (session.variant(), session.seed(), session.options());
    let id = storage
        .start_game(variant, seed, options, undo_allowed)
        .expect("the game enters the history");
    storage
        .save_game(&SavedGame {
            id,
            record: session.record(),
            elapsed_ms: 0,
            undo_allowed,
        })
        .expect("the game is saved");
}

fn is_focused_variant_line(line: &str, label: &str) -> bool {
    let Some(at) = line.find('►').or_else(|| line.find('>')) else {
        return false;
    };
    let s = line[at..].trim_end();
    let s = s.strip_suffix(['█', '░', '#', ':']).unwrap_or(s).trim_end();
    let r = s.trim_start_matches(['►', '>', ' ']);
    if r.starts_with('[') {
        return false;
    }
    r.match_indices(label).any(|(at, _)| {
        let before = at == 0 || r[..at].ends_with(' ');
        let after = &r[at + label.len()..];
        before && (after.is_empty() || after.starts_with("  "))
    })
}
