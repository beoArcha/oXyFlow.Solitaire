//! The application shell: screens, the modal layer, settings and the services behind `Deps`.
//! Screens never change shared state themselves; they return an [`Effect`] and `App` applies it.

use std::collections::VecDeque;

#[cfg(test)]
use crate::effect::Effect;
#[cfg(test)]
use crate::input::Input;
#[cfg(test)]
use ratatui::crossterm::event::KeyEventKind;

use self::best_move::{BestLine, DealMoves};
use self::deals::Check;
use self::display::FullScreenState;
use self::priority::PriorityState;
use self::screen::{Active, ActiveMut, Screens};
use self::search::Search;
use self::winnable::Asked;
use crate::action::Screen;
use crate::audio::{Audio, SoundSample, StyleInfo};
use crate::caps::TerminalCaps;
use crate::celebration::CelebrationPicker;
use crate::clipboard::Clipboard;
use crate::clock::Instant;
use crate::events::{AppEvent, Dispatcher, LatestAchievement, NoticeQueue, Outbox, SharedStorage};
#[cfg(test)]
use crate::events::{Notice, Observer};
use crate::export::Exporter;
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale};
use crate::screens::board::BoardScreen;
use crate::settings::seasons::Look;
use crate::settings::{Settings, SoundField};
use crate::solver::Solver;
use crate::storage::{AssistCounters, GameId, SavedGame};
use crate::theme::{Theme, UserTheme};
use crate::view::PlayingPiece;
use crate::widgets::footer::FooterMap;
use crate::widgets::overlay::{self, Modal};

pub use crate::clock::Zone;
#[cfg(test)]
pub use crate::console::FontFacts;
pub use crate::console::{CardFontState, PriorityOutcome};
pub use deps::Deps;
#[cfg(test)]
pub use display::NullConsoleDisplay;
pub use display::{ConsoleDisplay, DisplayDeps, DisplayFacts, WindowFit};
pub use font::{ConsoleFont, FontStep, NullConsoleFont, fitted_font_size, font_step_for_key};
#[cfg(feature = "dev")]
pub use play::PlayRefusal;
pub use priority::{PriorityControl, PriorityDeps};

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
            latest_achievement: $app.latest_achievement.as_ref(),
            playing_sample: $app
                .sample
                .map(|(field, sample)| crate::view::PlayingSample {
                    field,
                    sample,
                    piece: $app.sample_piece.as_ref(),
                }),
            keys_covered: false,
        }
    };
}

/// The whole application state.
pub struct App {
    storage: SharedStorage,
    audio: Box<dyn Audio>,
    clipboard: Box<dyn Clipboard>,
    exporter: Box<dyn Exporter>,
    seeds: Box<dyn FnMut() -> u64>,
    celebrations: CelebrationPicker,
    solver: Box<dyn Solver>,
    full_screen: FullScreenState,
    priority: PriorityState,
    search: Option<Search>,
    check: Option<Check>,
    winnable: Option<Asked>,
    best_line: Option<BestLine>,
    deal_moves: Option<DealMoves>,
    best_move_wanted: bool,
    next_query: u64,
    caps: TerminalCaps,
    sound_styles: Vec<StyleInfo>,
    user_theme: UserTheme,
    settings: Settings,
    /// The look of the player below the seasons, while one is on.
    own_look: Option<Look>,
    calendar: seasons::Calendar,
    locale_baseline: Option<Locale>,
    ascii_run: Option<ascii_run::AsciiRun>,
    theme: Theme,
    glyphs: Glyphs,
    saved: Option<SavedGame>,
    writes_failed: Vec<&'static str>,
    assist_written: Option<(GameId, AssistCounters)>,
    settings_write_failed: bool,
    menu_history_read_failed: bool,
    screen: Screen,
    modal: Option<Modal>,
    pending_alerts: VecDeque<Modal>,
    /// The focused button of the quit question opened by `q` or Ctrl+C, while it is open. It is
    /// a layer of its own, so the screen, the modal and the board below it stay untouched.
    quit_asked: Option<usize>,
    dock: overlay::dock::DockState,
    zone: Zone,
    sample: Option<(SoundField, SoundSample)>,
    sample_piece: Option<PlayingPiece>,
    /// Whether the background music is held silent for the open player window.
    player_open: bool,
    screens: Screens,
    modal_footer: FooterMap,
    area: Option<(u16, u16)>,
    pointer: Option<(u16, u16)>,
    /// The cell of the last mouse event, where the block pointer stands. Unlike `pointer`, a click
    /// or the wheel keeps it; only a key clears it.
    mouse_cell: Option<(u16, u16)>,
    now: Instant,
    dispatcher: Dispatcher,
    pending_events: Vec<AppEvent>,
    notices: NoticeQueue,
    latest_achievement: Option<LatestAchievement>,
    game_restarted: bool,
    quit: bool,
    #[cfg(test)]
    apply_calls: usize,
}

impl App {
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

    #[cfg(test)]
    pub(crate) fn settings_focus(&self) -> (usize, usize) {
        self.screens.settings.focus_place()
    }

    #[cfg(test)]
    pub(crate) fn menu_index(&self) -> Option<usize> {
        (self.screen == Screen::MainMenu)
            .then(|| self.screens.menu.focused_index())
            .flatten()
    }

    #[cfg(test)]
    pub(crate) fn has_saved_game(&self) -> bool {
        self.saved.is_some()
    }

    #[cfg(test)]
    pub(crate) fn game_select_focused_variant(&self) -> Option<oxysol_core::Variant> {
        self.screens
            .select
            .focused_variant(&self.settings.favourites, &self.settings.folded_families)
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

    /// The instant of the last input, or of [`Self::new`] before the first one. A game that starts
    /// with the application counts its time from there, so a caller with a clock of its own begins
    /// at this instant.
    pub fn now(&self) -> Instant {
        self.now
    }

    /// Registers an observer to react to [`AppEvent`]s after each handled input.
    #[cfg(test)]
    pub(crate) fn register_observer(&mut self, observer: Box<dyn Observer>) {
        self.dispatcher.register(observer);
    }

    /// The notice currently visible on screen, if any.
    #[cfg(test)]
    pub(crate) fn active_notice(&self) -> Option<&Notice> {
        self.notices.current()
    }

    /// The latest earned achievement shown in the corner, if any.
    #[cfg(test)]
    pub(crate) fn latest_achievement(&self) -> Option<&LatestAchievement> {
        self.latest_achievement.as_ref()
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
        if let Some(latest) = outbox.take_latest() {
            self.latest_achievement = Some(latest);
        }
    }
}

mod ascii_run;
mod best_move;
mod build;
mod deals;
mod deps;
mod display;
mod dock;
mod draw;
mod effects;
mod event;
mod finish;
mod font;
mod listen;
mod menu_cues;
mod modal;
mod persist;
#[cfg(feature = "dev")]
mod play;
mod player;
mod priority;
mod quick;
mod quit;
mod records;
mod screen;
mod search;
mod seasons;
#[cfg(feature = "dev")]
pub mod snapshot;
mod winnable;
mod work;

#[cfg(test)]
mod ascii_run_tests;
#[cfg(test)]
mod best_move_tests;
#[cfg(test)]
mod block_pointer_tests;
#[cfg(test)]
mod caps_lock_tests;
#[cfg(test)]
mod card_font_tests;
#[cfg(test)]
mod celebration_tests;
#[cfg(test)]
mod covered_keys_tests;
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
mod season_calendar_tests;
#[cfg(test)]
mod seasons_tests;
#[cfg(test)]
mod start_tests;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod chosen_deal_tests;

#[cfg(test)]
mod deals_tests;

#[cfg(test)]
mod quit_tests;

#[cfg(test)]
mod new_game_question_tests;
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
mod player_tests;

#[cfg(test)]
mod dock_mouse_tests;
#[cfg(test)]
mod dock_tests;

#[cfg(test)]
mod user_theme_tests;

#[cfg(test)]
mod win_status_tests;
#[cfg(test)]
mod win_tests;
