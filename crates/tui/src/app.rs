//! The application shell: screens, the modal layer, settings and the services behind `Deps`.
//! Screens never change shared state themselves; they return an [`Effect`] and `App` applies it.

#[cfg(test)]
use crate::effect::Effect;
#[cfg(test)]
use crate::input::Input;
#[cfg(test)]
use ratatui::crossterm::event::KeyEventKind;

use self::events_state::Events;
use self::overlays::Overlays;
use self::saves::Saves;
use self::screen::{Active, ActiveMut, Screens};
use self::services::Services;
use self::solver_state::SolverState;
use self::view::View;
use crate::action::Screen;
use crate::clock::Instant;
use crate::events::AppEvent;
#[cfg(test)]
use crate::events::{LatestAchievement, Notice, Observer};
use crate::screens::board::BoardScreen;
use crate::settings::Settings;
use crate::theme::Theme;
use crate::widgets::overlay::Modal;

#[cfg(test)]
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
#[cfg(feature = "dev")]
pub use preview_win::WinRefusal;
pub use priority::{PriorityControl, PriorityDeps};

/// The whole application state.
pub struct App {
    services: Services,
    solver: SolverState,
    saves: Saves,
    view: View,
    overlays: Overlays,
    events: Events,
    settings: Settings,
    screen: Screen,
    screens: Screens,
    now: Instant,
    quit: bool,
    #[cfg(test)]
    apply_calls: usize,
}

impl App {
    fn refresh_view(&mut self) {
        self.view
            .refresh(&self.settings, self.console_shows_card_font());
        self.services
            .audio
            .set_in_game(self.screen == Screen::Board);
        self.services.audio.configure(&self.settings.audio());
    }

    /// The screen behind the modal layer.
    pub fn screen(&self) -> Screen {
        self.screen
    }

    /// The open modal, if any.
    pub fn modal(&self) -> Option<&Modal> {
        self.overlays.modal.as_ref()
    }

    /// The settings in effect.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The resolved theme in effect.
    pub fn theme(&self) -> &Theme {
        &self.view.theme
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
        self.saves.has_saved()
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
        self.view.user_theme.palette().copied()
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
        self.events.register_observer(observer);
    }

    /// The notice currently visible on screen, if any.
    #[cfg(test)]
    pub(crate) fn active_notice(&self) -> Option<&Notice> {
        self.events.current_notice()
    }

    /// The latest earned achievement shown in the corner, if any.
    #[cfg(test)]
    pub(crate) fn latest_achievement(&self) -> Option<&LatestAchievement> {
        self.events.latest_achievement()
    }

    #[cfg(test)]
    pub(crate) fn apply_calls(&self) -> usize {
        self.apply_calls
    }

    pub(super) fn emit(&mut self, event: AppEvent) {
        self.events.emit(event);
    }

    pub(super) fn dispatch_events(&mut self) {
        self.events.dispatch(self.now);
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
mod events_state;
mod finish;
mod font;
mod listen;
mod menu_cues;
mod modal;
mod overlays;
mod persist;
#[cfg(feature = "dev")]
mod play;
mod player;
#[cfg(feature = "dev")]
mod preview_win;
mod priority;
mod quick;
mod quit;
mod records;
mod saves;
mod screen;
mod search;
mod seasons;
mod services;
#[cfg(feature = "dev")]
pub mod snapshot;
mod solver_state;
mod view;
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
mod season_parts_tests;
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
mod monte_carlo_solver_tests;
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
