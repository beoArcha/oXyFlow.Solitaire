//! Building an [`App`]: the startup sequence, the stored settings and game, and the fallbacks
//! when a saved look or a file is missing.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use super::display::FullScreenState;
use super::priority::PriorityState;
use super::screen::Screens;
use super::seasons::Calendar;
use super::services::Services;
use super::{App, Deps, Modal};
use crate::action::Screen;
use crate::card_style::CardStyles;
use crate::celebration::CelebrationPicker;
use crate::clock::Instant;
use crate::effect::Effect;
use crate::events::{
    AchievementObserver, CounterObserver, Dispatcher, LogObserver, NoticeQueue, latest_earned,
};
use crate::glyphs::Glyphs;
use crate::settings::Settings;
use crate::settings::defaults::cards::{BACK_STYLE, FRONT_STYLE};
use crate::settings::defaults::sound::TIMBRE;
use crate::theme::{Theme, ThemeId, UserTheme};
use crate::widgets::footer::FooterMap;
use crate::widgets::overlay;

impl App {
    /// Builds the application at `now`: loads the settings and the saved game from storage,
    /// applies the settings to the theme, the language and the audio. A storage failure opens an
    /// alert and the defaults are used.
    pub fn new(deps: Deps, now: Instant) -> Self {
        let Deps {
            storage,
            audio,
            clipboard,
            exporter,
            caps,
            seeds,
            unix_ms,
            seasons_follow_date,
            celebration_seed,
            start_seed,
            start_game,
            start_locale,
            start_ascii,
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
        let calendar = Calendar::new(unix_ms, zone, seasons_follow_date);
        let mut dispatcher = Dispatcher::new();
        dispatcher.register(Box::new(LogObserver));
        dispatcher.register(Box::new(CounterObserver::new(Rc::clone(&storage))));
        dispatcher.register(Box::new(AchievementObserver::with_clock(
            Rc::clone(&storage),
            calendar.clock(),
        )));
        let services = Services::new(
            storage,
            audio,
            clipboard,
            exporter,
            seeds,
            CelebrationPicker::new(celebration_seed),
            solver,
            calendar,
            FullScreenState::new(display),
            PriorityState::new(priority),
        );
        let mut app = Self {
            services,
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
            own_look: None,
            locale_baseline: None,
            ascii_run: None,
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
            sample: None,
            sample_piece: None,
            player_open: false,
            screens: Screens::new(
                start_seed.filter(|_| start_game.is_none()),
                version,
                zone,
                catalog,
                now,
            ),
            area: None,
            pointer: None,
            mouse_cell: None,
            modal_footer: FooterMap::default(),
            now,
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
        if app.services.storage.borrow().damaged_database_set_aside() {
            app.push_alert(Modal::alert("common.error.database_damaged"));
        }
        if let Some(locale) = start_locale {
            app.locale_baseline = Some(app.settings.locale);
            app.settings.locale = locale;
        }
        if start_ascii {
            app.start_ascii_run();
        }
        app.load_latest_achievement();
        app.check_user_theme();
        app.fit_theme();
        app.refresh_menu_history();
        app.fit_sound_style();
        app.fit_card_styles();
        app.lay_seasons();
        app.note_cell_size();
        app.sync_console_look();
        app.follow_cell_size();
        app.sync_full_screen();
        app.sync_window_size();
        app.sync_priority();
        app.refresh_view();
        app.log_startup_summary();
        if let Some(variant) = start_game {
            app.apply(Effect::Start {
                variant,
                seed: start_seed,
                undo_allowed: app.settings.undo_allowed,
            });
        }
        app.attend_seasons();
        app
    }

    /// A saved sound style that no longer exists falls back to the default style.
    fn fit_sound_style(&mut self) {
        let known = self
            .sound_styles
            .iter()
            .any(|style| style.id == self.settings.sound_style);
        if !known {
            let requested = std::mem::replace(&mut self.settings.sound_style, TIMBRE.to_owned());
            tracing::warn!(
                requested = %requested,
                fallback = TIMBRE,
                "saved sound style is missing; falling back to default"
            );
        }
    }

    /// A saved front or back style that no longer exists falls back to the default style.
    fn fit_card_styles(&mut self) {
        let styles = CardStyles::embedded();
        if !styles.has_front(&self.settings.front_style) {
            let requested =
                std::mem::replace(&mut self.settings.front_style, FRONT_STYLE.to_owned());
            tracing::warn!(
                kind = "front",
                requested = %requested,
                fallback = FRONT_STYLE,
                "saved card style is missing; falling back to default"
            );
        }
        if !styles.has_back(&self.settings.back_style) {
            let requested = std::mem::replace(&mut self.settings.back_style, BACK_STYLE.to_owned());
            tracing::warn!(
                kind = "back",
                requested = %requested,
                fallback = BACK_STYLE,
                "saved card style is missing; falling back to default"
            );
        }
    }

    fn log_startup_summary(&self) {
        tracing::info!(
            saved_game = self.saved.is_some(),
            saved_variant = ?self.saved.as_ref().map(|saved| saved.record.variant),
            saved_moves = self.saved.as_ref().map(|saved| saved.record.cursor),
            audio_status = ?self.services.audio.status(),
            audio_enabled = self.settings.audio.enabled,
            audio_master = self.settings.audio.master,
            game_music_enabled = self.settings.audio.game_music.enabled,
            menu_music_enabled = self.settings.audio.menu_music.enabled,
            sound_style = %self.settings.sound_style,
            terminal = ?self.services.full_screen.facts.kind,
            owns_window = self.services.full_screen.facts.owns_window,
            glyph_mode = ?self.settings.drawn_glyph_mode(self.console_shows_card_font()),
            color = ?self.settings.color_depth(&self.caps),
            unicode = self.caps.unicode,
            card_font = ?self.services.full_screen.card_font,
            console_face = ?self.services.full_screen.face,
            front_style = %self.settings.front_style,
            back_style = %self.settings.back_style,
            "startup state ready"
        );
    }

    fn load_latest_achievement(&mut self) {
        match self.services.storage.borrow().earned_achievements() {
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

mod stored_state;
#[cfg(test)]
mod tests;
