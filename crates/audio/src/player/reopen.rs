use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::Player;
use super::active::ActiveStream;
use super::device::{AudioStream, PlayerError};
use super::loss::Loss;
use super::worker::{OpenedOutput, ReopenPoll};
use crate::engine::Command;

/// Shortest time between two attempts to reopen a lost output.
pub(super) const REOPEN_INTERVAL: Duration = Duration::from_secs(2);

impl<S: AudioStream + 'static> Player<S> {
    pub(super) fn poll_worker(&mut self) {
        let Some(worker) = &mut self.worker else {
            return;
        };
        let result = match worker.try_recv() {
            ReopenPoll::Ready(result) => result,
            ReopenPoll::Empty => return,
            ReopenPoll::Gone => {
                self.reopen_in_flight = false;
                return;
            }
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
        let Some(worker) = &mut self.worker else {
            return;
        };
        if worker.is_gone() {
            return;
        }
        if let Some(last) = self.last_reopen_attempt
            && now.saturating_duration_since(last) < REOPEN_INTERVAL
        {
            return;
        }
        self.last_reopen_attempt = Some(now);
        self.reopen_in_flight = worker.request(self.playlist_state);
    }

    /// A broken library cannot be repaired by reopening the device, so no further attempt is made.
    pub(super) fn fail_library(&mut self, error: &(dyn Error + 'static)) {
        self.library_failed = true;
        self.library = None;
        tracing::error!(error, "no sound output: the audio library failed to load");
    }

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
        let hold = self.music_held.then_some(Command::HoldMusic(true));
        let restored = [hold, configure, scene]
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

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use tracing::Level;

    use super::*;
    use crate::player::device::{AudioOpener, ErrorCallback, RenderCallback};
    use crate::player::fake_device_tests::{FakeScript, FakeStream, ScriptOpener, bundle_loader};
    use crate::player::log_capture_tests;
    use crate::player::shared::NoticeKind;
    use crate::test_support::RATE;

    struct PanicsOnReopen {
        inner: ScriptOpener,
        opens: Arc<AtomicUsize>,
    }

    impl AudioOpener for PanicsOnReopen {
        type Stream = FakeStream;

        fn open(
            &mut self,
            prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
            on_error: ErrorCallback,
        ) -> Result<(u32, Self::Stream), PlayerError> {
            if self.opens.fetch_add(1, Ordering::Relaxed) > 0 {
                panic!("the reopen worker blows up");
            }
            self.inner.open(prepare, on_error)
        }
    }

    #[test]
    fn a_reopen_worker_that_dies_logs_once_and_is_not_asked_again() {
        log_capture_tests::start();
        let script = FakeScript::default();
        script.push_ok(RATE);
        let opens = Arc::new(AtomicUsize::new(0));
        let mut player = Player::start_with(
            PanicsOnReopen {
                inner: ScriptOpener(script.clone()),
                opens: Arc::clone(&opens),
            },
            bundle_loader(Arc::new(Mutex::new(Vec::new()))),
            5,
        );
        assert!(player.is_running(), "initial open succeeds");
        script
            .handle(0)
            .emit_error(NoticeKind::DeviceNotAvailable, Some("device lost"));
        let t0 = Instant::now();
        player.tick(t0);
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline && opens.load(Ordering::Relaxed) < 2 {
            player.tick(t0);
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(opens.load(Ordering::Relaxed), 2, "the reopen was attempted");
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline
            && !log_capture_tests::messages(Level::WARN)
                .iter()
                .any(|message| message.contains("reopen"))
        {
            player.tick(t0 + REOPEN_INTERVAL);
            std::thread::sleep(Duration::from_millis(1));
        }
        player.tick(t0 + Duration::from_secs(60));
        player.tick(t0 + Duration::from_secs(120));
        let warnings: Vec<String> = log_capture_tests::messages(Level::WARN)
            .into_iter()
            .filter(|message| message.contains("reopen"))
            .collect();
        assert_eq!(warnings.len(), 1, "warnings: {warnings:?}");
        assert!(!player.is_reopening(), "no reopen is left in flight");
        assert_eq!(
            opens.load(Ordering::Relaxed),
            2,
            "the worker is not asked again"
        );
    }
}
