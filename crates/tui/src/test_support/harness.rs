//! The harness that drives `App` on a `TestBackend` terminal: keys, mouse, typing and rendering.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use oxysol_core::Variant;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::app::{App, Deps, DisplayDeps, Zone};
use crate::caps::TerminalCaps;
use crate::i18n::Locale;
use crate::input::Input;
use crate::storage::memory::MemoryStorage;
use crate::theme::{Theme, UserTheme};

use super::{
    AudioLog, ClipboardLog, ExporterLog, RecordingAudio, RecordingClipboard, RecordingExporter,
    SharedStorage, StubSolver, StubState, TEST_VERSION, TRUE_COLOR, buffer_lines,
    lines_without_pane, pane_cells,
};

/// An application with its storage, doubles and terminal, driven one input at a time.
pub struct Harness {
    pub app: App,
    pub terminal: Terminal<TestBackend>,
    pub caps: TerminalCaps,
    pub storage: Rc<RefCell<MemoryStorage>>,
    pub audio: Rc<RefCell<AudioLog>>,
    pub clipboard: Rc<RefCell<ClipboardLog>>,
    pub exporter: Rc<RefCell<ExporterLog>>,
    pub solver: Rc<RefCell<StubState>>,
    pub now: Instant,
}

impl Harness {
    pub fn new() -> Self {
        Self::with(MemoryStorage::new(), TRUE_COLOR, 120, 40)
    }

    fn open_default(
        storage: MemoryStorage,
        start_seed: Option<u64>,
        display: Option<DisplayDeps>,
        user_theme: UserTheme,
    ) -> Self {
        Self::build(
            storage,
            TRUE_COLOR,
            120,
            40,
            start_seed,
            None,
            None,
            false,
            display,
            Zone::Utc,
            user_theme,
            None,
        )
    }

    /// A harness whose application was started with the command-line seed `seed`.
    pub fn starting_at_seed(seed: u64) -> Self {
        Self::open_default(MemoryStorage::new(), Some(seed), None, UserTheme::Missing)
    }

    /// A harness whose application was started from the command line with `start_game`, the
    /// optional `start_seed` and the run-only `start_locale`.
    pub fn starting_with(
        storage: MemoryStorage,
        start_game: Option<Variant>,
        start_seed: Option<u64>,
        start_locale: Option<Locale>,
    ) -> Self {
        Self::build(
            storage,
            TRUE_COLOR,
            120,
            40,
            start_seed,
            start_game,
            start_locale,
            false,
            None,
            Zone::Utc,
            UserTheme::Missing,
            None,
        )
    }

    /// A harness whose application was started with `--ascii`, with `display` for the console.
    pub fn starting_in_ascii(storage: MemoryStorage, display: Option<DisplayDeps>) -> Self {
        Self::build(
            storage,
            TRUE_COLOR,
            120,
            40,
            None,
            None,
            None,
            true,
            display,
            Zone::Utc,
            UserTheme::Missing,
            None,
        )
    }

    /// A harness whose application was given `display` for the full-screen switch.
    pub fn with_display(storage: MemoryStorage, display: DisplayDeps) -> Self {
        Self::open_default(storage, None, Some(display), UserTheme::Missing)
    }

    /// A harness with a loaded (or failed) user theme.
    pub fn with_user_theme(storage: MemoryStorage, user_theme: UserTheme) -> Self {
        Self::open_default(storage, None, None, user_theme)
    }

    pub fn with(storage: MemoryStorage, caps: TerminalCaps, width: u16, height: u16) -> Self {
        Self::build(
            storage,
            caps,
            width,
            height,
            None,
            None,
            None,
            false,
            None,
            Zone::Utc,
            UserTheme::Missing,
            None,
        )
    }

    /// Like [`Harness::with`], with the statistics history shown in `zone`.
    pub fn with_zone(
        storage: MemoryStorage,
        caps: TerminalCaps,
        width: u16,
        height: u16,
        zone: Zone,
    ) -> Self {
        Self::build(
            storage,
            caps,
            width,
            height,
            None,
            None,
            None,
            false,
            None,
            zone,
            UserTheme::Missing,
            None,
        )
    }

    /// Like [`Harness::with`], with a wall clock that the test sets through `wall` (Unix
    /// milliseconds) and seasons that follow it in `zone`.
    pub fn dated(storage: MemoryStorage, wall: &Rc<Cell<i64>>, zone: Zone) -> Self {
        Self::build(
            storage,
            TRUE_COLOR,
            100,
            30,
            None,
            None,
            None,
            false,
            None,
            zone,
            UserTheme::Missing,
            Some(Rc::clone(wall)),
        )
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "test harness builder keeps explicit fixtures"
    )]
    pub(crate) fn build(
        storage: MemoryStorage,
        caps: TerminalCaps,
        width: u16,
        height: u16,
        start_seed: Option<u64>,
        start_game: Option<Variant>,
        start_locale: Option<Locale>,
        start_ascii: bool,
        display: Option<DisplayDeps>,
        zone: Zone,
        user_theme: UserTheme,
        wall: Option<Rc<Cell<i64>>>,
    ) -> Self {
        let seasons_follow_date = wall.is_some();
        let wall = wall.unwrap_or_default();
        let storage = Rc::new(RefCell::new(storage));
        let audio = Rc::new(RefCell::new(AudioLog::default()));
        let clipboard = Rc::new(RefCell::new(ClipboardLog::default()));
        let exporter = Rc::new(RefCell::new(ExporterLog::default()));
        let solver = Rc::new(RefCell::new(StubState::default()));
        let mut next_seed = 41_u64;
        let app = App::new(
            Deps {
                storage: Box::new(SharedStorage(Rc::clone(&storage))),
                audio: Box::new(RecordingAudio(Rc::clone(&audio))),
                clipboard: Box::new(RecordingClipboard(Rc::clone(&clipboard))),
                exporter: Box::new(RecordingExporter(Rc::clone(&exporter))),
                caps,
                seeds: Box::new(move || {
                    next_seed += 1;
                    next_seed
                }),
                unix_ms: Box::new(move || wall.get()),
                seasons_follow_date,
                celebration_seed: 0,
                start_seed,
                start_game,
                start_locale,
                start_ascii,
                sound_styles: super::sound_styles(),
                user_theme,
                solver: Box::new(StubSolver(Rc::clone(&solver))),
                display: display.unwrap_or_else(DisplayDeps::none),
                version: TEST_VERSION,
                zone,
                catalog: oxysol_core::Catalog::STANDARD,
            },
            Instant::now(),
        );
        Self {
            now: app.now(),
            app,
            terminal: Terminal::new(TestBackend::new(width, height))
                .unwrap_or_else(|never| match never {}),
            caps,
            storage,
            audio,
            clipboard,
            exporter,
            solver,
        }
    }

    pub fn send(&mut self, input: Input) {
        self.app.handle(input, self.now);
    }

    /// Presses `code`, with Shift for an upper-case letter as a terminal reports it.
    pub fn press(&mut self, code: KeyCode) {
        let modifiers = match code {
            KeyCode::Char(c) if c.is_uppercase() => KeyModifiers::SHIFT,
            _ => KeyModifiers::NONE,
        };
        self.send(Input::Key(KeyEvent::new(code, modifiers)));
    }

    pub fn type_char(&mut self, c: char) {
        self.press(KeyCode::Char(c));
    }

    pub fn click(&mut self, column: u16, row: u16) {
        self.send(Input::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }));
    }

    pub fn advance(&mut self, seconds: u64) {
        self.now += Duration::from_secs(seconds);
        self.send(Input::Tick);
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.terminal.backend_mut().resize(width, height);
        self.send(Input::Resize(width, height));
    }

    pub fn lines(&mut self) -> Vec<String> {
        let Harness { app, terminal, .. } = self;
        terminal.clear().unwrap_or_else(|never| match never {});
        terminal
            .draw(|frame| app.draw(frame))
            .unwrap_or_else(|never| match never {});
        buffer_lines(terminal.backend().buffer())
    }

    pub fn text(&mut self) -> String {
        self.lines().join("\n")
    }

    fn draw_and_theme(&mut self) -> Theme {
        let Harness {
            app,
            terminal,
            caps,
            ..
        } = self;
        terminal.clear().unwrap_or_else(|never| match never {});
        terminal
            .draw(|frame| app.draw(frame))
            .unwrap_or_else(|never| match never {});
        let s = app.settings();
        Theme::for_settings(s.theme, app.user_theme_palette(), s.color_depth(caps))
            .with_color_vision(s.color_vision)
            .with_low_vision(s.low_vision)
    }

    /// The lines of the screen with the preview pane of the settings screen blanked, so a test that
    /// looks for a focus marker or an arrow meets the list only.
    pub fn lines_without_pane(&mut self) -> Vec<String> {
        let theme = self.draw_and_theme();
        lines_without_pane(self.terminal.backend().buffer(), &theme)
    }

    /// The look of the preview pane of the settings screen, cell by cell.
    pub fn pane_cells(&mut self) -> Vec<String> {
        let theme = self.draw_and_theme();
        pane_cells(self.terminal.backend().buffer(), &theme)
    }

    pub fn find(&mut self, needle: &str) -> Option<(u16, u16)> {
        let lines = self.lines();
        lines.iter().enumerate().find_map(|(row, line)| {
            let byte = line.find(needle)?;
            let column = crate::text::width(&line[..byte]);
            Some((u16::try_from(column).ok()?, u16::try_from(row).ok()?))
        })
    }

    /// Steps `Down` in the game selection list until `variant` has the focus.
    pub fn focus_game_variant(&mut self, variant: Variant) {
        let max_steps = Variant::ALL.len() + 16;
        if self.app.screen() == crate::action::Screen::GameSelect {
            for _ in 0..max_steps {
                if self.app.game_select_focused_variant() == Some(variant) {
                    return;
                }
                self.press(KeyCode::Down);
            }
        } else {
            let label = crate::i18n::t(&crate::game_ui::variant_label_key(variant)).into_owned();
            for _ in 0..max_steps {
                if self
                    .lines()
                    .iter()
                    .any(|l| is_focused_variant_line(l, &label))
                {
                    return;
                }
                self.press(KeyCode::Down);
            }
        }
        panic!("variant {variant:?} was not focused within {max_steps} steps");
    }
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
