use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::Player;
use super::active::ActiveStream;
use super::device::{AudioStream, PlayerError};
use super::loss::Loss;
use super::worker::OpenedOutput;
use crate::engine::Command;

/// Shortest time between two attempts to reopen a lost output.
pub(super) const REOPEN_INTERVAL: Duration = Duration::from_secs(2);

impl<S: AudioStream + 'static> Player<S> {
    pub(super) fn poll_worker(&mut self) {
        let Some(result) = self.worker.try_recv() else {
            return;
        };
        self.reopen_in_flight = false;
        match result {
            Ok(opened) => {
                let sample_rate = opened.sample_rate;
                if self.attach(opened) {
                    self.losses.reopened(sample_rate);
                }
            }
            Err(PlayerError::Library(error)) => self.fail_library(&error),
            Err(error) => {
                tracing::debug!(error = &error as &dyn Error, "sound output reopen failed");
            }
        }
    }

    pub(super) fn maybe_start_reopen(&mut self, now: Instant) {
        if self.library_failed || self.reopen_in_flight {
            return;
        }
        if let Some(last) = self.last_reopen_attempt
            && now.saturating_duration_since(last) < REOPEN_INTERVAL
        {
            return;
        }
        self.last_reopen_attempt = Some(now);
        self.reopen_in_flight = self.worker.request(self.playlist_state);
    }

    /// A broken library cannot be repaired by reopening the device, so no further attempt is made.
    pub(super) fn fail_library(&mut self, error: &(dyn Error + 'static)) {
        self.library_failed = true;
        self.library = None;
        tracing::error!(error, "no sound output: the audio library failed to load");
    }

    /// Restores the settings and scene on a freshly opened output and starts it.
    pub(super) fn attach(&mut self, opened: OpenedOutput<S>) -> bool {
        self.library = Some(Arc::clone(&opened.library));
        let mut active = ActiveStream::from_opened(opened);
        let configure = self.last_settings.as_ref().map(|settings| {
            active.mix = active.library.mix(settings);
            Command::Configure(active.mix)
        });
        let scene = self
            .last_scene
            .as_deref()
            .map(|name| Command::Scene(active.library.tag(name)));
        let restored = [configure, scene]
            .into_iter()
            .flatten()
            .try_for_each(|command| active.sender.send(command));
        if restored.is_err() {
            self.losses.lost(Loss::channel_closed());
            return false;
        }
        if let Some(loss) = active.wake() {
            self.losses.lost(loss);
            return false;
        }
        self.stream = Some(active);
        true
    }
}
