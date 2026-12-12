//! The sample of the Sound tab. It lives as long as the row it was started for would start the same
//! one, so every way out of that row ends it in [`App::settle_sample`].

use super::{App, Screen};
use crate::audio::SoundSample;
use crate::screens::settings::options::Field;

impl App {
    /// Starts the sample of the focused row, stops it while it plays, or switches to it from the
    /// sample of another row that plays.
    pub(super) fn toggle_sample(&mut self) {
        let wanted = self.wanted_sample();
        if self.audio.sample_playing() {
            let playing = self.sample;
            self.end_sample();
            if wanted == playing {
                return;
            }
        }
        self.sample = wanted;
        if let Some((_, sample)) = self.sample {
            self.audio.start_sample(sample);
        }
    }

    /// Ends a sample whose row no longer asks for it, and forgets one that ended by itself.
    pub(super) fn settle_sample(&mut self) {
        if self.sample.is_none() {
            return;
        }
        if !self.audio.sample_playing() {
            self.sample = None;
        } else if self.wanted_sample() != self.sample {
            self.end_sample();
        }
    }

    fn end_sample(&mut self) {
        self.sample = None;
        self.audio.stop_sample();
    }

    fn wanted_sample(&self) -> Option<(Field, SoundSample)> {
        let in_reach = !self.quit
            && self.screen == Screen::Settings
            && !self.modal_takes_keys()
            && !self.too_small();
        in_reach
            .then(|| {
                self.screens
                    .settings
                    .sample(&self.settings, self.audio.status())
            })
            .flatten()
    }
}
