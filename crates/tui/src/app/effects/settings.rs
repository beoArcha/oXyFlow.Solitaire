//! Settings in the running application: applying, showing without saving, persisting, and the
//! card-size shortcut.

use super::super::{App, Modal};
use crate::events::{Icon, Notice};
use crate::settings::seasons::{SEASONS, follow, lay_over};
use crate::settings::{CardSizeSetting, Settings};

impl App {
    /// Changes the card size and saves it with the settings.
    pub(super) fn set_card_size(&mut self, card_size: CardSizeSetting) {
        let settings = Settings {
            card_size,
            ..self.settings.clone()
        };
        self.apply_settings(settings);
    }

    pub(super) fn reset_settings(&mut self) {
        if let Some(own) = self.own_look.take() {
            own.put_into(&mut self.settings);
        }
        let reset = self.settings.reset(&self.caps);
        self.apply_settings(reset);
    }

    pub(in crate::app) fn apply_settings(&mut self, mut settings: Settings) {
        self.note_season_switches(&mut settings);
        let banner_answered = !self.settings.low_vision_offered && settings.low_vision_offered;
        let low_vision_on = settings.low_vision;
        self.show_settings(settings);
        self.persist_settings();
        if banner_answered {
            let key = if low_vision_on {
                "menu.low_vision.accepted_notice"
            } else {
                "menu.low_vision.declined_notice"
            };
            self.notices
                .push(Notice::new(Icon::new("", ""), key), self.now);
        }
    }

    /// Makes `settings` the ones in use without saving them: the console, priority, theme and
    /// running view follow.
    pub(in crate::app) fn show_settings(&mut self, mut settings: Settings) {
        if self.settings.locale != settings.locale {
            self.locale_baseline = None;
        }
        let full_screen_changed = self.settings.full_screen != settings.full_screen;
        let window_size_changed = self.settings.window_size != settings.window_size;
        let console_font_changed = self.settings.console_font != settings.console_font
            || self.settings.console_face != settings.console_face
            || self.settings.console_font_size != settings.console_font_size;
        let priority_changed = self.settings.process_priority != settings.process_priority;
        let check = self.needs_graphics_check(&settings);
        if check {
            settings.glyph_mode = self.settings.glyph_mode;
        }
        if self.settings.glyph_mode != settings.glyph_mode {
            self.end_ascii_run();
        }
        let was_full_screen = self.services.full_screen.active;
        self.settings = match &self.own_look {
            Some(own) => follow(&self.settings, own, settings),
            None => settings,
        };
        self.lay_seasons();
        let waste_key = self.settings.effective_waste_key();
        if let Some(Modal::Help(help)) = &mut self.modal {
            help.set_waste_key(waste_key);
            help.set_best_move(self.settings.best_move);
        }
        if full_screen_changed {
            self.full_screen_setting_changed();
        }
        let left_full_screen = was_full_screen && !self.services.full_screen.active;
        if window_size_changed || left_full_screen {
            self.sync_window_size();
        }
        if console_font_changed {
            self.console_font_setting_changed();
        }
        if priority_changed {
            self.priority_setting_changed();
        }
        if check {
            self.open_graphics_check();
        }
        self.refresh_view();
    }

    /// Lays the seasons that are on over the settings of the player, which `self.settings` holds.
    pub(in crate::app) fn lay_seasons(&mut self) {
        (self.settings, self.own_look) = lay_over(self.settings.clone(), SEASONS);
    }

    /// Saves the settings through storage, without what the seasons and this run lay over them.
    /// The first failure since the last successful write is
    /// logged and shown as an alert; later failures stay silent until a write succeeds again.
    pub(in crate::app) fn persist_settings(&mut self) {
        let mut saved = self.settings.clone();
        if let Some(own) = &self.own_look {
            own.put_into(&mut saved);
        }
        if let Some(locale) = self.locale_baseline {
            saved.locale = locale;
        }
        if let Some(run) = &self.ascii_run {
            saved.glyph_mode = run.stored;
        }
        let save_result = self.services.storage.borrow_mut().save_settings(&saved);
        let Err(error) = save_result else {
            self.settings_write_failed = false;
            return;
        };
        if self.settings_write_failed {
            return;
        }
        self.settings_write_failed = true;
        tracing::warn!(
            error = &error as &dyn std::error::Error,
            "settings could not be saved; they hold for this session"
        );
        self.push_alert(Modal::alert(super::STORAGE_ERROR_ALERT));
    }
}
