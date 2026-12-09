//! The application shell: screens, the modal layer, settings and the services behind `Deps`.
//! Screens never change shared state themselves; they return an [`Effect`] and `App` applies it.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

#[cfg(test)]
use crate::input::Input;
#[cfg(test)]
use crate::screens::Effect;
#[cfg(test)]
use ratatui::crossterm::event::KeyEventKind;

use self::deals::Check;
use self::display::FullScreenState;
use self::priority::PriorityState;
use self::screen::{Active, ActiveMut, Screens};
use self::search::Search;
use self::winnable::Asked;
use crate::audio::{Audio, SoundSample, StyleInfo};
use crate::caps::TerminalCaps;
use crate::card_style::{CardStyles, DEFAULT_BACK, DEFAULT_FRONT};
use crate::celebration::CelebrationPicker;
use crate::clipboard::Clipboard;
use crate::events::{
    AchievementObserver, AppEvent, CounterObserver, Dispatcher, LogObserver, Notice, NoticeQueue,
    Observer, Outbox, SharedStorage,
};
use crate::glyphs::Glyphs;
use crate::i18n;
use crate::screens::board::BoardScreen;
use crate::screens::settings::options::Field;
use crate::settings::{DEFAULT_SOUND_STYLE, Settings};
use crate::solver::Solver;
use crate::storage::{AssistCounters, GameId, SavedGame, StorageError};
use crate::theme::{Theme, ThemeId, UserTheme};
use crate::widgets::footer::FooterMap;
use crate::widgets::overlay;

pub use deps::{Deps, Zone};
pub use display::{ConsoleDisplay, DisplayDeps, DisplayFacts, NullConsoleDisplay};
pub use font::{
    CardFontState, ConsoleFont, FontFacts, FontStep, NullConsoleFont, font_step_for_key,
};
pub use modal::Modal;
pub use priority::{NullPriority, PriorityControl, PriorityDeps, PriorityOutcome};
pub use search::{SEED_CAP, SearchCommand, SearchProgress};

/// The screen behind the modal layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    MainMenu,
    GameSelect,
    Board,
    Settings,
    Stats,
    Achievements,
}

macro_rules! view_ctx {
    ($app:expr) => {
        ViewCtx {
            theme: &$app.theme,
            glyphs: &$app.glyphs,
            settings: &$app.settings,
            caps: &$app.caps,
            audio_status: $app.audio.status(),
            sound_styles: &$app.sound_styles,
            saved: $app.saved_summary(),
            pointer: $app.pointer,
            now: $app.now,
            font: $app.font_facts(),
            notice: $app.notices.current(),
        }
    };
}

/// The whole application state.
pub struct App {
    storage: SharedStorage,
    audio: Box<dyn Audio>,
    clipboard: Box<dyn Clipboard>,
    seeds: Box<dyn FnMut() -> u64>,
    celebrations: CelebrationPicker,
    solver: Box<dyn Solver>,
    full_screen: FullScreenState,
    priority: PriorityState,
    search: Option<Search>,
    check: Option<Check>,
    winnable: Option<Asked>,
    next_query: u64,
    caps: TerminalCaps,
    sound_styles: Vec<StyleInfo>,
    user_theme: UserTheme,
    settings: Settings,
    interface_baseline: Option<Settings>,
    theme: Theme,
    glyphs: Glyphs,
    saved: Option<SavedGame>,
    write_failed: bool,
    assist_written: Option<(GameId, AssistCounters)>,
    settings_write_failed: bool,
    screen: Screen,
    modal: Option<Modal>,
    /// The focused button of the quit question Ctrl+C opened, while it is open. It is a layer of
    /// its own, so the screen, the modal and the board below it stay untouched (P8-52).
    quit_asked: Option<usize>,
    dock: overlay::dock::DockState,
    zone: Zone,
    sample: Option<(Field, SoundSample)>,
    screens: Screens,
    modal_footer: FooterMap,
    area: Option<(u16, u16)>,
    pointer: Option<(u16, u16)>,
    now: Instant,
    dispatcher: Dispatcher,
    pending_events: Vec<AppEvent>,
    notices: NoticeQueue,
    game_restarted: bool,
    quit: bool,
    #[cfg(test)]
    apply_calls: usize,
}

impl App {
    /// Builds the application: loads the settings and the saved game from storage, applies the
    /// settings to the theme, the language and the audio. A storage failure opens an alert and
    /// the defaults are used.
    pub fn new(deps: Deps) -> Self {
        let Deps {
            storage,
            audio,
            clipboard,
            caps,
            seeds,
            celebration_seed,
            start_seed,
            sound_styles,
            user_theme,
            solver,
            display,
            version,
            zone,
        } = deps;
        let (display, priority) = display.split_priority();
        let settings = Settings::for_caps(&caps);
        let storage = Rc::new(RefCell::new(storage));
        let mut dispatcher = Dispatcher::new();
        dispatcher.register(Box::new(LogObserver));
        dispatcher.register(Box::new(CounterObserver::new(Rc::clone(&storage))));
        dispatcher.register(Box::new(AchievementObserver::new(Rc::clone(&storage))));
        let mut app = Self {
            storage,
            audio,
            clipboard,
            seeds,
            celebrations: CelebrationPicker::new(celebration_seed),
            solver,
            full_screen: FullScreenState::new(display),
            priority: PriorityState::new(priority),
            search: None,
            check: None,
            winnable: None,
            next_query: 0,
            caps,
            sound_styles,
            theme: Theme::for_settings(
                settings.theme,
                user_theme.palette().copied(),
                settings.color_depth(&caps),
            )
            .with_color_vision(settings.color_vision)
            .with_low_vision(settings.low_vision),
            user_theme,
            glyphs: Glyphs::styled(
                settings.drawn_glyph_mode(false),
                &settings.front_style,
                &settings.back_style,
            ),
            interface_baseline: None,
            settings,
            saved: None,
            write_failed: false,
            assist_written: None,
            settings_write_failed: false,
            screen: Screen::MainMenu,
            modal: None,
            quit_asked: None,
            dock: overlay::dock::DockState::default(),
            zone,
            sample: None,
            screens: Screens::new(start_seed, version, zone),
            area: None,
            pointer: None,
            modal_footer: FooterMap::default(),
            now: Instant::now(),
            dispatcher,
            pending_events: Vec::new(),
            notices: NoticeQueue::default(),
            game_restarted: false,
            quit: false,
            #[cfg(test)]
            apply_calls: 0,
        };
        app.load_stored_state();
        app.check_user_theme();
        app.fit_theme();
        app.refresh_menu_history();
        app.fit_sound_style();
        app.fit_card_styles();
        app.sync_console_look();
        app.sync_full_screen();
        app.sync_window_size();
        app.sync_priority();
        app.refresh_view();
        app
    }

    /// A saved sound style that no longer exists falls back to the default style.
    fn fit_sound_style(&mut self) {
        let known = self
            .sound_styles
            .iter()
            .any(|style| style.id == self.settings.sound_style);
        if !known {
            self.settings.sound_style = DEFAULT_SOUND_STYLE.to_owned();
        }
    }

    /// A saved front or back style that no longer exists falls back to the default style.
    fn fit_card_styles(&mut self) {
        let styles = CardStyles::embedded();
        if !styles.has_front(&self.settings.front_style) {
            self.settings.front_style = DEFAULT_FRONT.to_owned();
        }
        if !styles.has_back(&self.settings.back_style) {
            self.settings.back_style = DEFAULT_BACK.to_owned();
        }
    }

    fn load_stored_state(&mut self) {
        let settings_result = self.storage.borrow().load_settings();
        match settings_result {
            Ok(Some(stored)) => {
                self.settings = Settings {
                    locale: stored.locale.or_source(),
                    ..stored
                };
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(%error, "stored settings could not be loaded; using defaults");
                self.modal = Some(Modal::alert("common.error.settings_load"));
            }
        }
        let game_result = self.storage.borrow().load_game();
        match game_result {
            Ok(saved) => self.saved = saved,
            Err(error) => {
                tracing::warn!(%error, "saved game could not be loaded");
                self.modal
                    .get_or_insert(Modal::alert("common.error.resume"));
                if matches!(
                    error,
                    StorageError::Corrupt { .. } | StorageError::Incompatible { .. }
                ) {
                    self.discard_unusable_save(None);
                }
            }
        }
    }

    fn check_user_theme(&mut self) {
        match &self.user_theme {
            UserTheme::Missing => {
                if self.settings.theme == ThemeId::Custom {
                    tracing::warn!(
                        "saved theme is custom, but theme.toml is missing; falling back to default theme"
                    );
                    self.modal
                        .get_or_insert(Modal::alert("settings.theme.user_missing"));
                }
            }
            UserTheme::Unreadable { path, detail } => {
                tracing::warn!(%path, error = %detail, "user theme could not be loaded; ignoring it");
                self.modal
                    .get_or_insert(Modal::alert("settings.theme.user_unreadable"));
            }
            UserTheme::LowContrast {
                path,
                fg,
                bg,
                ratio,
                required,
            } => {
                tracing::warn!(
                    %path,
                    fg = fg.name(),
                    bg = bg.name(),
                    ratio,
                    required,
                    "user theme failed contrast check; ignoring it"
                );
                self.modal
                    .get_or_insert(Modal::alert("settings.theme.user_low_contrast"));
            }
            UserTheme::Valid(_) => {}
        }
    }

    /// A saved `Custom` theme falls back to `Dark` when no valid user theme is loaded.
    fn fit_theme(&mut self) {
        if self.user_theme.palette().is_some() {
            return;
        }
        if self.settings.theme == ThemeId::Custom {
            self.settings.theme = ThemeId::Dark;
        }
        if let Some(ref mut backup) = self.settings.low_vision_saved
            && backup.theme == ThemeId::Custom
        {
            backup.theme = ThemeId::Dark;
        }
    }

    fn refresh_view(&mut self) {
        self.theme = Theme::for_settings(
            self.settings.theme,
            self.user_theme.palette().copied(),
            self.settings.color_depth(&self.caps),
        )
        .with_color_vision(self.settings.color_vision)
        .with_low_vision(self.settings.low_vision);
        self.glyphs = Glyphs::styled(
            self.settings
                .drawn_glyph_mode(self.console_shows_card_font()),
            &self.settings.front_style,
            &self.settings.back_style,
        );
        i18n::set_locale(self.settings.locale);
        self.audio.set_in_game(self.screen == Screen::Board);
        self.audio.configure(&self.settings.audio());
    }

    /// The screen behind the modal layer.
    pub fn screen(&self) -> Screen {
        self.screen
    }

    /// The open modal, if any.
    pub fn modal(&self) -> Option<&Modal> {
        self.modal.as_ref()
    }

    /// The settings in effect.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The resolved theme in effect.
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// The board screen, with the running session and the clock.
    pub fn board(&self) -> &BoardScreen {
        &self.screens.board
    }

    #[cfg(test)]
    pub(crate) fn board_mut(&mut self) -> &mut BoardScreen {
        &mut self.screens.board
    }

    fn active(&self) -> Active<'_> {
        self.screens.active(self.screen)
    }

    fn active_mut(&mut self) -> ActiveMut<'_> {
        self.screens.active_mut(self.screen)
    }

    #[cfg(test)]
    pub(crate) fn user_theme_palette(&self) -> Option<crate::theme::Palette> {
        self.user_theme.palette().copied()
    }

    /// Whether the player asked to quit; the event loop ends when this is true.
    pub fn should_quit(&self) -> bool {
        self.quit
    }

    /// Registers an observer to react to [`AppEvent`]s after each handled input.
    pub fn register_observer(&mut self, observer: Box<dyn Observer>) {
        self.dispatcher.register(observer);
    }

    /// The notice currently visible on screen, if any.
    pub fn active_notice(&self) -> Option<&Notice> {
        self.notices.current()
    }

    #[cfg(test)]
    pub(crate) fn apply_calls(&self) -> usize {
        self.apply_calls
    }

    pub(super) fn emit(&mut self, event: AppEvent) {
        self.pending_events.push(event);
    }

    pub(super) fn dispatch_events(&mut self) {
        let events = std::mem::take(&mut self.pending_events);
        if events.is_empty() {
            return;
        }
        let mut outbox = Outbox::default();
        for event in &events {
            self.dispatcher.dispatch(event, &mut outbox);
        }
        for notice in outbox.take_notices() {
            self.notices.push(notice, self.now);
        }
    }
}

mod deals;
mod deps;
mod display;
mod dock;
mod draw;
mod effects;
mod event;
mod finish;
mod font;
mod interface;
mod listen;
mod menu_cues;
mod modal;
mod persist;
mod priority;
mod quick;
mod quit;
mod records;
mod screen;
mod search;
#[cfg(feature = "dev")]
pub mod snapshot;
mod winnable;

#[cfg(test)]
mod caps_lock_tests;
#[cfg(test)]
mod card_font_tests;
#[cfg(test)]
mod celebration_tests;
#[cfg(test)]
mod display_tests;
#[cfg(test)]
mod font_tests;

#[cfg(test)]
mod listen_tests;
#[cfg(test)]
mod menu_cues_tests;
#[cfg(test)]
mod priority_tests;
#[cfg(test)]
mod quick_sound_tests;

#[cfg(test)]
mod records_tests;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod chosen_deal_tests;

#[cfg(test)]
mod deals_tests;

#[cfg(test)]
mod quit_tests;

#[cfg(test)]
mod options_tests;

#[cfg(test)]
mod effect_tests;

#[cfg(test)]
mod events_tests;

#[cfg(test)]
mod path_tests;

#[cfg(test)]
mod persist_tests;

#[cfg(test)]
mod dock_tests;

#[cfg(test)]
mod user_theme_tests;

#[cfg(test)]
mod win_status_tests;
#[cfg(test)]
mod win_tests;
