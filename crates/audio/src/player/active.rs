use std::sync::Arc;
use std::time::{Duration, Instant};

use super::device::AudioStream;
use super::loss::{Loss, fatal_loss};
use super::queue::CommandSender;
use super::shared::CallbackShared;
use super::worker::OpenedOutput;
use crate::library::{Library, Mix};

/// Silence before the stream is paused. Bluetooth, HDMI and USB outputs may wake slowly and swallow
/// the start of a short cue, so the delay is long; a minute still lets Windows sleep.
pub(super) const IDLE_PAUSE_DELAY: Duration = Duration::from_secs(60);

/// One open output stream and everything that is lost with it.
pub(super) struct ActiveStream<S: AudioStream> {
    pub stream: S,
    pub library: Arc<Library>,
    pub mix: Mix,
    pub sender: CommandSender,
    pub shared: Arc<CallbackShared>,
    pub paused: bool,
    audition: Option<u32>,
    auditions_started: u32,
    resume_pending: bool,
    pause_supported: bool,
    silent_since: Option<Instant>,
    working_since: Option<Instant>,
    last_transient_count: u32,
}

impl<S: AudioStream> ActiveStream<S> {
    /// The stream starts out paused; [`ActiveStream::wake`] plays it.
    pub(super) fn from_opened(opened: OpenedOutput<S>) -> Self {
        Self {
            stream: opened.stream,
            library: opened.library,
            mix: Mix::default(),
            sender: opened.sender,
            shared: opened.shared,
            paused: true,
            audition: None,
            auditions_started: 0,
            resume_pending: false,
            pause_supported: true,
            silent_since: None,
            working_since: None,
            last_transient_count: 0,
        }
    }

    /// The number of a new audition, which is now the running one.
    pub(super) fn begin_audition(&mut self) -> u32 {
        self.auditions_started = self.auditions_started.wrapping_add(1);
        self.audition = Some(self.auditions_started);
        self.auditions_started
    }

    /// Forgets the running audition; false when there is none.
    pub(super) fn forget_audition(&mut self) -> bool {
        self.audition.take().is_some()
    }

    pub(super) fn current_audition(&self) -> Option<u32> {
        self.audition
            .filter(|&id| id != self.shared.finished_audition())
    }

    pub(super) fn is_auditioning(&self) -> bool {
        self.current_audition().is_some()
    }

    pub(super) fn log_transient_notices(&mut self) {
        if !tracing::enabled!(tracing::Level::DEBUG) {
            return;
        }
        let (count, kind) = self.shared.transient_snapshot();
        if count != self.last_transient_count {
            self.last_transient_count = count;
            tracing::debug!(?kind, count, "transient sound output notice");
        }
    }

    pub(super) fn has_worked_for(&mut self, now: Instant, duration: Duration) -> bool {
        let since = *self.working_since.get_or_insert(now);
        now.saturating_duration_since(since) >= duration
    }

    /// Restarts the idle countdown and plays a paused stream.
    pub(super) fn wake(&mut self) -> Option<Loss> {
        self.silent_since = None;
        self.resume_pending = self.paused;
        self.resume_if_paused()
    }

    pub(super) fn tick_idle(&mut self, now: Instant) -> Option<Loss> {
        if self.resume_pending {
            return self.resume_if_paused();
        }
        self.update_idle_pause(now)
    }

    fn resume_if_paused(&mut self) -> Option<Loss> {
        if !self.resume_pending {
            return None;
        }
        match self.stream.play() {
            Ok(()) => {
                self.paused = false;
                self.resume_pending = false;
                tracing::debug!("sound output playing");
                None
            }
            Err(error) => fatal_loss("playing", &error),
        }
    }

    fn update_idle_pause(&mut self, now: Instant) -> Option<Loss> {
        if self.paused || !self.pause_supported {
            return None;
        }
        if !self.shared.is_silent() {
            self.silent_since = None;
            return None;
        }
        let since = *self.silent_since.get_or_insert(now);
        if now.saturating_duration_since(since) < IDLE_PAUSE_DELAY {
            return None;
        }
        match self.stream.pause() {
            Ok(()) => {
                self.paused = true;
                tracing::debug!("sound output paused while idle");
                None
            }
            Err(error) if error.is_unsupported() => {
                self.pause_supported = false;
                tracing::debug!("sound output device does not support pausing");
                None
            }
            Err(error) => fatal_loss("pausing", &error),
        }
    }
}
