use std::sync::Arc;
use std::time::{Duration, Instant};

use super::device::{AudioStream, StreamOpError};
use super::queue::CommandSender;
use super::shared::{CallbackShared, NoticeKind};
use super::worker::OpenedOutput;
use crate::library::{Library, Mix};

/// Delay after audio goes silent before pausing the stream: Bluetooth, HDMI and USB outputs may
/// wake slowly and swallow the start of a short cue, and a minute still lets Windows sleep.
pub(crate) const IDLE_PAUSE_DELAY: Duration = Duration::from_secs(60);

pub(super) struct ActiveStream<S: AudioStream> {
    pub stream: S,
    pub library: Arc<Library>,
    pub mix: Mix,
    pub sender: CommandSender,
    pub shared: Arc<CallbackShared>,
    pub paused: bool,
    pub resume_pending: bool,
    pub pause_supported: bool,
    pub last_transient_count: u32,
}

pub(super) enum StreamOpOutcome {
    Ok,
    Transient(NoticeKind, String),
    Fatal(NoticeKind, String),
}

impl<S: AudioStream> ActiveStream<S> {
    pub(super) fn from_opened(opened: OpenedOutput<S>) -> Self {
        Self {
            stream: opened.stream,
            library: opened.library,
            mix: Mix::default(),
            sender: opened.sender,
            shared: opened.shared,
            paused: false,
            resume_pending: false,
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

    pub(super) fn resume_if_paused(&mut self) -> StreamOpOutcome {
        if !self.paused {
            self.resume_pending = false;
            return StreamOpOutcome::Ok;
        }
        match self.stream.play() {
            Ok(()) => {
                self.paused = false;
                self.resume_pending = false;
                tracing::debug!("sound output resumed from idle pause");
                StreamOpOutcome::Ok
            }
            Err(error) => {
                let outcome = classify_op_error("resuming", error);
                if matches!(outcome, StreamOpOutcome::Transient(..)) {
                    self.resume_pending = true;
                }
                outcome
            }
        }
    }

    pub(super) fn tick_idle(
        &mut self,
        now: Instant,
        idle_activity: &mut bool,
        silent_since: &mut Option<Instant>,
    ) -> StreamOpOutcome {
        if self.resume_pending {
            let outcome = self.resume_if_paused();
            if !matches!(outcome, StreamOpOutcome::Ok) || self.resume_pending {
                return outcome;
            }
        }
        self.update_idle_pause(now, idle_activity, silent_since)
    }

    fn update_idle_pause(
        &mut self,
        now: Instant,
        idle_activity: &mut bool,
        silent_since: &mut Option<Instant>,
    ) -> StreamOpOutcome {
        if self.paused || !self.pause_supported {
            return StreamOpOutcome::Ok;
        }
        if *idle_activity {
            *idle_activity = false;
            *silent_since = None;
            return StreamOpOutcome::Ok;
        }
        if !self.shared.is_silent() {
            *silent_since = None;
            return StreamOpOutcome::Ok;
        }
        let Some(since) = *silent_since else {
            *silent_since = Some(now);
            return StreamOpOutcome::Ok;
        };
        if now.saturating_duration_since(since) < IDLE_PAUSE_DELAY {
            return StreamOpOutcome::Ok;
        }
        match self.stream.pause() {
            Ok(()) => {
                self.paused = true;
                tracing::debug!("sound output paused while idle");
                StreamOpOutcome::Ok
            }
            Err(error) if error.is_unsupported() => {
                self.pause_supported = false;
                tracing::debug!("sound output device does not support pausing");
                StreamOpOutcome::Ok
            }
            Err(error) => classify_op_error("pausing", error),
        }
    }
}

pub(super) fn classify_op_error(action: &str, error: StreamOpError) -> StreamOpOutcome {
    let kind = error.notice_kind();
    let msg = error.to_string();
    if kind.keeps_stream() {
        tracing::debug!(?kind, error = %msg, action, "transient stream operation notice");
        StreamOpOutcome::Transient(kind, msg)
    } else {
        StreamOpOutcome::Fatal(kind, msg)
    }
}
