//! Building an [`App`]: the startup sequence, the stored settings and game, and the fallbacks
//! when a saved look or a file is missing.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Instant;

use oxysol_core::Variant;

use super::display::FullScreenState;
use super::priority::PriorityState;
use super::screen::Screens;
use super::{App, Deps, Modal};
use crate::action::Screen;
use crate::card_style::{CardStyles, DEFAULT_BACK, DEFAULT_FRONT};
use crate::celebration::CelebrationPicker;
use crate::effect::Effect;
use crate::events::{
    AchievementObserver, CounterObserver, Dispatcher, LogObserver, NoticeQueue, latest_earned,
};
use crate::glyphs::Glyphs;
use crate::settings::{DEFAULT_SOUND_STYLE, Settings};
use crate::storage::StorageError;
use crate::theme::{Theme, ThemeId, UserTheme};
use crate::widgets::footer::FooterMap;
use crate::widgets::overlay;

impl App {
    /// Builds the application: loads the settings and the saved game from storage, applies the
    /// settings to the theme, the language and the audio. A storage failure opens an alert and
    /// the defaults are used.
    pub fn new(deps: Deps) -> Self {
        let Deps {
            storage,
            audio,
            clipboard,
            exporter,
            caps,
            seeds,
            unix_ms,
            celebration_seed,
            start_seed,
            start_game,
            start_locale,
            sound_styles,
            user_theme,
            solver,
            display,
            version,
            zone,
            catalog,
        } = deps;
        let (display, priority) = display.split_priority();
        let settings = Settings::for_caps(&caps);
        let storage = Rc::new(RefCell::new(storage));
        let mut dispatcher = Dispatcher::new();
        dispatcher.register(Box::new(LogObserver));
        dispatcher.register(Box::new(CounterObserver::new(Rc::clone(&storage))));
        dispatcher.register(Box::new(AchievementObserver::with_clock(
            Rc::clone(&storage),
            unix_ms,
        )));
        let mut app = Self {
            storage,
            audio,
            clipboard,
            exporter,
            seeds,
            celebrations: CelebrationPicker::new(celebration_seed),
            solver,
            full_screen: FullScreenState::new(display),
            priority: PriorityState::new(priority),
            search: None,
            check: None,
            winnable: None,
            best_line: None,
            deal_moves: None,
            best_move_wanted: false,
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
            locale_baseline: None,
            settings,
            saved: None,
            writes_failed: Vec::new(),
            assist_written: None,
            settings_write_failed: false,
            menu_history_read_failed: false,
            screen: Screen::MainMenu,
            modal: None,
            pending_alerts: VecDeque::new(),
            quit_asked: None,
            dock: overlay::dock::DockState::default(),
            zone,
            sample: None,
            sample_piece: None,
            player_open: false,
            screens: Screens::new(
                start_seed.filter(|_| start_game.is_none()),
                version,
                zone,
                catalog,
            ),
            area: None,
            pointer: None,
            modal_footer: FooterMap::default(),
            now: Instant::now(),
            dispatcher,
            pending_events: Vec::new(),
            notices: NoticeQueue::default(),
            latest_achievement: None,
            game_restarted: false,
            quit: false,
            #[cfg(test)]
            apply_calls: 0,
        };
        app.load_stored_state();
        if app.storage.borrow().damaged_database_set_aside() {
            app.push_alert(Modal::alert("common.error.database_damaged"));
        }
        if let Some(locale) = start_locale {
            app.locale_baseline = Some(app.settings.locale);
            app.settings.locale = locale;
        }
        app.load_latest_achievement();
        app.check_user_theme();
        app.fit_theme();
        app.refresh_menu_history();
        app.fit_sound_style();
        app.fit_card_styles();
        app.note_cell_size();
        app.sync_console_look();
        app.follow_cell_size();
        app.sync_full_screen();
        app.sync_window_size();
        app.sync_priority();
        app.refresh_view();
        app.log_startup_summary();
        if let Some(variant) = start_game {
            app.start_from_command_line(variant, start_seed);
        }
        app
    }

    fn start_from_command_line(&mut self, variant: Variant, seed: Option<u64>) {
        let start = Effect::Start {
            variant,
            seed,
            undo_allowed: self.settings.undo_allowed,
        };
        match self.abandoned_game() {
            Some((_, true)) => {
                self.push_alert(Modal::confirm("menu.confirm.start_over_saved", start))
            }
            _ => self.apply(start),
        }
    }

    /// A saved sound style that no longer exists falls back to the default style.
    fn fit_sound_style(&mut self) {
        let known = self
            .sound_styles
            .iter()
            .any(|style| style.id == self.settings.sound_style);
        if !known {
            let requested = std::mem::replace(
                &mut self.settings.sound_style,
                DEFAULT_SOUND_STYLE.to_owned(),
            );
            tracing::warn!(
                requested = %requested,
                fallback = DEFAULT_SOUND_STYLE,
                "saved sound style is missing; falling back to default"
            );
        }
    }

    /// A saved front or back style that no longer exists falls back to the default style.
    fn fit_card_styles(&mut self) {
        let styles = CardStyles::embedded();
        if !styles.has_front(&self.settings.front_style) {
            let requested =
                std::mem::replace(&mut self.settings.front_style, DEFAULT_FRONT.to_owned());
            tracing::warn!(
                kind = "front",
                requested = %requested,
                fallback = DEFAULT_FRONT,
                "saved card style is missing; falling back to default"
            );
        }
        if !styles.has_back(&self.settings.back_style) {
            let requested =
                std::mem::replace(&mut self.settings.back_style, DEFAULT_BACK.to_owned());
            tracing::warn!(
                kind = "back",
                requested = %requested,
                fallback = DEFAULT_BACK,
                "saved card style is missing; falling back to default"
            );
        }
    }

    fn log_startup_summary(&self) {
        tracing::info!(
            saved_game = self.saved.is_some(),
            saved_variant = ?self.saved.as_ref().map(|saved| saved.record.variant),
            saved_moves = self.saved.as_ref().map(|saved| saved.record.cursor),
            audio_status = ?self.audio.status(),
            audio_enabled = self.settings.audio.enabled,
            audio_master = self.settings.audio.master,
            music_place = ?self.settings.audio.music_place,
            sound_style = %self.settings.sound_style,
            terminal = ?self.full_screen.facts.kind,
            owns_window = self.full_screen.facts.owns_window,
            glyph_mode = ?self.settings.drawn_glyph_mode(self.console_shows_card_font()),
            color = ?self.settings.color_depth(&self.caps),
            unicode = self.caps.unicode,
            card_font = ?self.full_screen.card_font,
            console_face = ?self.full_screen.face,
            front_style = %self.settings.front_style,
            back_style = %self.settings.back_style,
            "startup state ready"
        );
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
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "stored settings could not be loaded; using defaults"
                );
                self.push_alert(Modal::alert("common.error.settings_load"));
            }
        }
        let game_result = self.storage.borrow().load_game();
        match game_result {
            Ok(saved) => self.saved = saved,
            Err(error) => {
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "saved game could not be loaded"
                );
                self.push_alert(Modal::alert("common.error.resume"));
                if matches!(
                    error,
                    StorageError::Corrupt { .. } | StorageError::Incompatible { .. }
                ) {
                    self.discard_unusable_save(None);
                }
            }
        }
    }

    fn load_latest_achievement(&mut self) {
        match self.storage.borrow().earned_achievements() {
            Ok(earned) => self.latest_achievement = latest_earned(&earned),
            Err(error) => {
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "the earned achievements could not be read for the corner"
                );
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
                    self.push_alert(Modal::alert("settings.theme.user_missing"));
                }
            }
            UserTheme::Unreadable { path, detail } => {
                tracing::warn!(%path, error = %detail, "user theme could not be loaded; ignoring it");
                self.push_alert(Modal::alert("settings.theme.user_unreadable"));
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
                self.push_alert(Modal::alert("settings.theme.user_low_contrast"));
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
}

#[cfg(test)]
mod tests;
