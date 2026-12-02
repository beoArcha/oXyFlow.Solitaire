use std::sync::Arc;
use std::time::{Duration, Instant};

use super::device::AudioStream;
use super::queue::CommandSender;
use super::shared::CallbackShared;
use super::worker::OpenedOutput;
use crate::library::Library;

const IDLE_PAUSE_DELAY: Duration = Duration::from_secs(5);

pub(super) struct ActiveStream<S: AudioStream> {
    pub stream: S,
    pub library: Arc<Library>,
    pub sender: CommandSender,
    pub shared: Arc<CallbackShared>,
    pub paused: bool,
    pub pause_supported: bool,
    pub last_transient_count: u32,
}

impl<S: AudioStream> ActiveStream<S> {
    pub(super) fn from_opened(opened: OpenedOutput<S>) -> Self {
        Self {
            stream: opened.stream,
            library: opened.library,
            sender: opened.sender,
            shared: opened.shared,
            paused: false,
            pause_supported: true,
            last_transient_count: 0,
        }
    }

    pub(super) fn log_transient_notices(&mut self) {
        let (count, kind) = self.shared.transient_snapshot();
        if count != self.last_transient_count {
            self.last_transient_count = count;
            tracing::debug!(?kind, count, "transient sound output notice");
        }
    }

    /// Returns `false` if a fatal stream error occurred and the stream should be dropped.
    pub(super) fn resume_if_paused(&mut self) -> bool {
        if !self.paused {
            return true;
        }
        match self.stream.play() {
            Ok(()) => {
                self.paused = false;
                tracing::debug!("sound output resumed from idle pause");
                true
            }
            Err(error) => {
                let kind = error.notice_kind();
                if !kind.keeps_stream() {
                    tracing::error!(?kind, %error, "the sound output stopped on resume; the game runs silent");
                    false
                } else {
                    tracing::debug!(?kind, %error, "transient notice resuming sound output");
                    true
                }
            }
        }
    }

    /// Returns `false` if a fatal stream error occurred and the stream should be dropped.
    pub(super) fn update_idle_pause(
        &mut self,
        now: Instant,
        idle_activity: &mut bool,
        silent_since: &mut Option<Instant>,
    ) -> bool {
        if self.paused || !self.pause_supported {
            return true;
        }
        if *idle_activity {
            *idle_activity = false;
            *silent_since = None;
            return true;
        }
        if !self.shared.is_silent() {
            *silent_since = None;
            return true;
        }
        let Some(since) = *silent_since else {
            *silent_since = Some(now);
            return true;
        };
        if now.saturating_duration_since(since) < IDLE_PAUSE_DELAY {
            return true;
        }
        match self.stream.pause() {
            Ok(()) => {
                self.paused = true;
                tracing::debug!("sound output paused while idle");
                true
            }
            Err(error) if error.is_unsupported() => {
                self.pause_supported = false;
                tracing::debug!("sound output device does not support pausing");
                true
            }
            Err(error) => {
                let kind = error.notice_kind();
                if !kind.keeps_stream() {
                    tracing::error!(?kind, %error, "the sound output stopped on pause; the game runs silent");
                    false
                } else {
                    tracing::debug!(?kind, %error, "transient notice pausing sound output");
                    true
                }
            }
        }
    }
}
