//! The application as the integration tests run it: test dependencies, a clock the test moves by
//! hand, and key presses.

use std::time::{Duration, Instant};

use oxysol::audio::style_list;
use oxysol_tui::app::DisplayDeps;
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use oxysol_tui::theme::UserTheme;
use oxysol_tui::widgets::overlay::TextDialog;
use oxysol_tui::{
    App, Audio, AudioStatus, Deps, Input, Modal, NullAudio, NullClipboard, NullSolver, Storage,
    Zone,
};

const CAPS: TerminalCaps = TerminalCaps {
    color: ColorDepth::TrueColor,
    unicode: true,
    remote: false,
};
const VERSION: &str = "0.0.0-test";
const CELEBRATION_SEED: u64 = 0;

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
        Self::build(storage, audio, seed, UserTheme::Missing)
    }

    pub(crate) fn with_user_theme(
        storage: Box<dyn Storage>,
        seed: u64,
        user_theme: UserTheme,
    ) -> Self {
        Self::build(
            storage,
            Box::new(NullAudio::new(AudioStatus::NotBuilt)),
            seed,
            user_theme,
        )
    }

    fn build(
        storage: Box<dyn Storage>,
        audio: Box<dyn Audio>,
        seed: u64,
        user_theme: UserTheme,
    ) -> Self {
        let app = App::new(Deps {
            storage,
            audio,
            clipboard: Box::new(NullClipboard),
            caps: CAPS,
            seeds: Box::new(move || seed),
            celebration_seed: CELEBRATION_SEED,
            start_seed: None,
            sound_styles: style_list(),
            user_theme,
            solver: Box::new(NullSolver::default()),
            display: DisplayDeps::none(),
            version: VERSION,
            zone: Zone::Utc,
        });
        Self {
            app,
            now: Instant::now(),
        }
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

    /// Whether an alert dialog is open.
    pub(crate) fn alert(&self) -> bool {
        matches!(
            self.app.modal(),
            Some(Modal::Text(TextDialog::Alert { .. }))
        )
    }
}
