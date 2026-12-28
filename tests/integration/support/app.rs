//! The application as the integration tests run it: test dependencies, a clock the test moves by
//! hand, key presses, and a wait that ends on a condition.

use std::time::{Duration, Instant};

use oxysol::audio::style_list;
use oxysol_tui::app::DisplayDeps;
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use oxysol_tui::export::NullExporter;
use oxysol_tui::theme::UserTheme;
use oxysol_tui::widgets::overlay::TextDialog;
use oxysol_tui::{
    App, Audio, AudioStatus, Deps, Input, Modal, NullAudio, NullClipboard, NullSolver, Solver,
    Storage, Zone,
};

const CAPS: TerminalCaps = TerminalCaps {
    color: ColorDepth::TrueColor,
    unicode: true,
    remote: false,
};
const VERSION: &str = "0.0.0-test";
const CELEBRATION_SEED: u64 = 0;
/// The guard against a test that waits forever. A wait ends on its condition, not on this clock: a
/// busy machine takes as long as it needs.
const WAIT_LIMIT: Duration = Duration::from_secs(60);
/// The pause between two ticks of a wait: long enough for a worker thread to get its turn.
const WAIT_PAUSE: Duration = Duration::from_millis(1);

/// An [`App`] with test dependencies and a clock that only the test moves.
pub(crate) struct TestApp {
    pub app: App,
    now: Instant,
}

impl TestApp {
    /// An application with silent audio, no user theme and `seed` for a new deal.
    pub(crate) fn new(storage: Box<dyn Storage>, seed: u64) -> Self {
        Self::with_audio(
            storage,
            Box::new(NullAudio::new(AudioStatus::NotBuilt)),
            seed,
        )
    }

    pub(crate) fn with_audio(storage: Box<dyn Storage>, audio: Box<dyn Audio>, seed: u64) -> Self {
        Self::build(
            storage,
            audio,
            Box::new(NullSolver::default()),
            seed,
            None,
            UserTheme::Missing,
        )
    }

    pub(crate) fn with_user_theme(
        storage: Box<dyn Storage>,
        seed: u64,
        user_theme: UserTheme,
    ) -> Self {
        Self::build(
            storage,
            Box::new(NullAudio::new(AudioStatus::NotBuilt)),
            Box::new(NullSolver::default()),
            seed,
            None,
            user_theme,
        )
    }

    /// An application with `solver` behind the winnability check, already offering the games of
    /// `start_seed` as if the seed had been typed on the menu.
    pub(crate) fn with_solver(
        storage: Box<dyn Storage>,
        solver: Box<dyn Solver>,
        start_seed: u64,
    ) -> Self {
        Self::build(
            storage,
            Box::new(NullAudio::new(AudioStatus::NotBuilt)),
            solver,
            start_seed,
            Some(start_seed),
            UserTheme::Missing,
        )
    }

    fn build(
        storage: Box<dyn Storage>,
        audio: Box<dyn Audio>,
        solver: Box<dyn Solver>,
        seed: u64,
        start_seed: Option<u64>,
        user_theme: UserTheme,
    ) -> Self {
        let app = App::new(
            Deps {
                storage,
                audio,
                clipboard: Box::new(NullClipboard),
                exporter: Box::new(NullExporter),
                caps: CAPS,
                seeds: Box::new(move || seed),
                unix_ms: Box::new(|| 0),
                seasons_follow_date: false,
                celebration_seed: CELEBRATION_SEED,
                start_seed,
                start_game: None,
                start_locale: None,
                start_ascii: false,
                sound_styles: style_list(),
                user_theme,
                solver,
                display: DisplayDeps::none(),
                version: VERSION,
                zone: Zone::Utc,
                catalog: oxysol_core::Catalog::STANDARD,
            },
            Instant::now(),
        );
        let now = app.now();
        Self { app, now }
    }

    pub(crate) fn now(&self) -> Instant {
        self.now
    }

    /// Presses `code`; an upper-case character is pressed with Shift, as a keyboard sends it.
    pub(crate) fn press(&mut self, code: KeyCode) {
        let modifiers = match code {
            KeyCode::Char(c) if c.is_uppercase() => KeyModifiers::SHIFT,
            _ => KeyModifiers::NONE,
        };
        let key = KeyEvent::new(code, modifiers);
        self.app.handle(Input::Key(key), self.now);
    }

    pub(crate) fn type_char(&mut self, c: char) {
        self.press(KeyCode::Char(c));
    }

    /// Moves the clock to `at` and ticks the application there.
    pub(crate) fn tick_at(&mut self, at: Instant) {
        self.now = at;
        self.app.handle(Input::Tick, at);
    }

    /// Advances the clock by `seconds` and ticks the application at the new time.
    pub(crate) fn wait(&mut self, seconds: u64) {
        let now = self.now + Duration::from_secs(seconds);
        self.tick_at(now);
    }

    /// Ticks the application until `done` holds, pausing between the ticks so that a worker thread
    /// outside the application gets its turn. Only a build that never reaches the condition fails.
    pub(crate) fn tick_until(&mut self, mut done: impl FnMut() -> bool) {
        let deadline = Instant::now() + WAIT_LIMIT;
        while !done() {
            assert!(
                Instant::now() < deadline,
                "the application did not reach the expected state within {WAIT_LIMIT:?}"
            );
            self.app.handle(Input::Tick, self.now);
            std::thread::sleep(WAIT_PAUSE);
        }
    }

    /// Whether an alert dialog is open.
    pub(crate) fn alert(&self) -> bool {
        matches!(
            self.app.modal(),
            Some(Modal::Text(TextDialog::Alert { .. }))
        )
    }

    /// The localization key of the open alert, if an alert is open.
    pub(crate) fn alert_key(&self) -> Option<&'static str> {
        match self.app.modal() {
            Some(Modal::Text(TextDialog::Alert { message })) => Some(message),
            _ => None,
        }
    }
}
