//! Real-time device playback via `cpal`, bounded non-blocking command delivery, background
//! device reopening and idle stream pause.

mod active;
pub mod device;
mod queue;
pub mod shared;
mod worker;

#[cfg(test)]
mod lifecycle_tests;
#[cfg(test)]
mod queue_tests;
#[cfg(test)]
mod tests;

use std::sync::Arc;
use std::time::{Duration, Instant};

use active::{ActiveStream, StreamOpOutcome};
pub use device::{AudioOpener, AudioStream, CpalOpener, CpalStream, PlayerError, StreamOpError};
use shared::NoticeKind;
pub use worker::Loader;
use worker::{OpenedOutput, ReopenWorker};

use crate::engine::{Command, PlaylistState};
use crate::library::Library;
use crate::settings::Settings;

const REOPEN_INTERVAL: Duration = Duration::from_secs(2);
const STABLE_OUTPUT_DURATION: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq)]
enum LossKey {
    Stream(NoticeKind, String),
    ChannelClosed,
}

/// Interface-thread handle owning the output stream, command channel and background reopener.
pub struct Player<S: AudioStream = CpalStream> {
    stream: Option<ActiveStream<S>>,
    worker: ReopenWorker<S>,
    library: Option<Arc<Library>>,
    library_failed: bool,
    playlist_state: PlaylistState,
    last_settings: Option<Settings>,
    last_scene: Option<String>,
    last_reopen_attempt: Option<Instant>,
    reopen_in_flight: bool,
    idle_activity: bool,
    silent_since: Option<Instant>,
    opened_at: Option<Instant>,
    last_logged_loss: Option<LossKey>,
    reopen_logged: bool,
}

impl Player<CpalStream> {
    /// Attempts to open the default `cpal` output device; if no device is available, starts silent
    /// and reopens later in [`Player::tick`].
    pub fn start(load: Loader, music_seed: u64) -> Self {
        Self::start_with(CpalOpener, load, music_seed)
    }
}

impl<S: AudioStream + 'static> Player<S> {
    #[cfg(test)]
    pub(crate) fn open_with<O: AudioOpener<Stream = S>>(
        mut opener: O,
        mut load: Loader,
        music_seed: u64,
    ) -> Result<Self, PlayerError> {
        let playlist_state = PlaylistState::new(music_seed);
        let mut cached = None;
        let opened = worker::open_with_cache(&mut opener, &mut load, &mut cached, playlist_state)?;
        if let Err(error) = opened.stream.play() {
            return Err(map_start_error(error));
        }
        Ok(Self::from_opened(
            opened,
            opener,
            load,
            cached,
            playlist_state,
            Instant::now(),
        ))
    }

    /// Attempts to open an output stream through `opener`; on failure logs once and starts in the
    /// disconnected state so [`Player::tick`] can reopen later unless library loading failed.
    pub fn start_with<O: AudioOpener<Stream = S>>(
        mut opener: O,
        mut load: Loader,
        music_seed: u64,
    ) -> Self {
        let playlist_state = PlaylistState::new(music_seed);
        let mut cached = None;
        match worker::open_with_cache(&mut opener, &mut load, &mut cached, playlist_state) {
            Ok(opened) => match opened.stream.play() {
                Ok(()) => Self::from_opened(
                    opened,
                    opener,
                    load,
                    cached,
                    playlist_state,
                    Instant::now(),
                ),
                Err(error) => {
                    tracing::warn!(%error, "no sound output");
                    Self::disconnected(opener, load, cached, playlist_state, false)
                }
            },
            Err(PlayerError::Library(error)) => {
                tracing::error!(error = %error, "no sound output: audio library failed to load");
                Self::disconnected(opener, load, cached, playlist_state, true)
            }
            Err(error) => {
                tracing::warn!(%error, "no sound output");
                Self::disconnected(opener, load, cached, playlist_state, false)
            }
        }
    }

    fn from_opened<O: AudioOpener<Stream = S>>(
        opened: OpenedOutput<S>,
        opener: O,
        load: Loader,
        cached: Option<Arc<Library>>,
        playlist_state: PlaylistState,
        now: Instant,
    ) -> Self {
        let library = Arc::clone(&opened.library);
        let active = ActiveStream::from_opened(opened);
        let worker = ReopenWorker::spawn(opener, load, cached);
        Self {
            stream: Some(active),
            worker,
            library: Some(library),
            library_failed: false,
            playlist_state,
            last_settings: None,
            last_scene: None,
            last_reopen_attempt: None,
            reopen_in_flight: false,
            idle_activity: false,
            silent_since: None,
            opened_at: Some(now),
            last_logged_loss: None,
            reopen_logged: false,
        }
    }

    fn disconnected<O: AudioOpener<Stream = S>>(
        opener: O,
        load: Loader,
        cached: Option<Arc<Library>>,
        playlist_state: PlaylistState,
        library_failed: bool,
    ) -> Self {
        let library = cached.as_ref().map(Arc::clone);
        let worker = ReopenWorker::spawn(opener, load, cached);
        Self {
            stream: None,
            worker,
            library,
            library_failed,
            playlist_state,
            last_settings: None,
            last_scene: None,
            last_reopen_attempt: None,
            reopen_in_flight: false,
            idle_activity: false,
            silent_since: None,
            opened_at: None,
            last_logged_loss: None,
            reopen_logged: false,
        }
    }

    pub fn configure(&mut self, settings: &Settings) {
        self.last_settings = Some(settings.clone());
        self.drop_if_failed();
        let Some(active) = &mut self.stream else {
            return;
        };
        let mix = active.library.mix(settings);
        active.mix = mix;
        let resume = active.library.is_mix_audible(&mix);
        self.deliver(Command::Configure(mix), resume);
    }

    pub fn scene(&mut self, tag: Option<&str>) {
        self.last_scene = tag.map(str::to_owned);
        self.drop_if_failed();
        let Some(active) = &mut self.stream else {
            return;
        };
        let resolved = tag.and_then(|name| active.library.tag(name));
        let resume = active.library.is_scene_audible(resolved, &active.mix);
        self.deliver(Command::Scene(resolved), resume);
    }

    pub fn play(&mut self, id: &str) {
        self.drop_if_failed();
        let Some(active) = &mut self.stream else {
            return;
        };
        let Some(key) = active.library.sound(id) else {
            return;
        };
        if !active.library.is_sound_audible(key, &active.mix) {
            return;
        }
        self.deliver(Command::Play(key), true);
    }

    pub fn stop(&mut self, tag: &str) {
        self.drop_if_failed();
        let Some(active) = &mut self.stream else {
            return;
        };
        let Some(resolved) = active.library.tag(tag) else {
            return;
        };
        self.deliver(Command::Stop(resolved), false);
    }

    pub fn tick(&mut self, now: Instant) {
        self.drop_if_failed();
        if let Some(active) = &mut self.stream {
            active.log_transient_notices();
            if active.sender.flush().is_err() {
                self.record_loss(LossKey::ChannelClosed, "audio command channel closed");
                self.drop_active();
            } else if self
                .opened_at
                .is_some_and(|opened| now.saturating_duration_since(opened) >= STABLE_OUTPUT_DURATION)
            {
                self.last_logged_loss = None;
                self.reopen_logged = false;
                self.opened_at = None;
            }
        }
        self.poll_worker(now);
        if self.stream.is_none() {
            self.maybe_start_reopen(now);
            return;
        }
        let outcome = self.stream.as_mut().map_or(StreamOpOutcome::Ok, |active| {
            active.tick_idle(now, &mut self.idle_activity, &mut self.silent_since)
        });
        self.handle_stream_outcome("updating stream playback", outcome);
    }

    pub fn is_running(&self) -> bool {
        self.stream
            .as_ref()
            .is_some_and(|active| !active.shared.is_failed())
    }

    pub fn is_library_failed(&self) -> bool {
        self.library_failed
    }

    #[cfg(test)]
    pub(crate) fn is_reopening(&self) -> bool {
        self.reopen_in_flight
    }

    #[cfg(test)]
    pub(crate) fn is_paused(&self) -> bool {
        self.stream.as_ref().is_some_and(|active| active.paused)
    }

    pub fn library(&self) -> Option<&Arc<Library>> {
        self.library.as_ref()
    }

    pub fn has_style(&self, id: &str) -> bool {
        self.library.as_ref().is_some_and(|lib| lib.has_style(id))
    }

    fn deliver(&mut self, command: Command, resume: bool) {
        let Some(active) = &mut self.stream else {
            return;
        };
        if active.sender.send(command).is_err() {
            self.record_loss(LossKey::ChannelClosed, "audio command channel closed");
            self.drop_active();
            return;
        }
        if !resume {
            return;
        }
        self.idle_activity = true;
        self.silent_since = None;
        let outcome = active.resume_if_paused();
        self.handle_stream_outcome("resuming stream", outcome);
    }

    fn poll_worker(&mut self, now: Instant) {
        let Some(result) = self.worker.try_recv() else {
            return;
        };
        self.reopen_in_flight = false;
        match result {
            Ok(opened) => self.attach_opened(opened, now),
            Err(PlayerError::Library(error)) => {
                self.library_failed = true;
                self.library = None;
                tracing::error!(error = %error, "no sound output: audio library failed to load");
            }
            Err(error) => tracing::debug!(%error, "sound output reopen failed"),
        }
    }

    fn maybe_start_reopen(&mut self, now: Instant) {
        if self.library_failed || self.reopen_in_flight {
            return;
        }
        if let Some(last) = self.last_reopen_attempt
            && now.saturating_duration_since(last) < REOPEN_INTERVAL
        {
            return;
        }
        self.last_reopen_attempt = Some(now);
        if self.worker.request(self.playlist_state) {
            self.reopen_in_flight = true;
        }
    }

    fn attach_opened(&mut self, opened: OpenedOutput<S>, now: Instant) {
        let sample_rate = opened.sample_rate;
        let library = Arc::clone(&opened.library);
        self.library = Some(Arc::clone(&library));
        let mut active = ActiveStream::from_opened(opened);
        if let Some(settings) = &self.last_settings {
            let mix = library.mix(settings);
            active.mix = mix;
            if active.sender.send(Command::Configure(mix)).is_err() {
                self.record_loss(LossKey::ChannelClosed, "audio command channel closed");
                return;
            }
        }
        if let Some(scene_name) = &self.last_scene {
            let resolved = library.tag(scene_name);
            if active.sender.send(Command::Scene(resolved)).is_err() {
                self.record_loss(LossKey::ChannelClosed, "audio command channel closed");
                return;
            }
        }
        if let Err(error) = active.stream.play()
            && let StreamOpOutcome::Fatal(kind, msg) = active::classify_op_error("starting reopened", error)
        {
            self.record_loss(LossKey::Stream(kind, msg.clone()), &msg);
            return;
        }
        if !self.reopen_logged {
            tracing::info!(sample_rate, "sound output reopened");
            if self.last_logged_loss.is_some() {
                self.reopen_logged = true;
            }
        } else {
            tracing::debug!(sample_rate, "sound output reopened");
        }
        self.stream = Some(active);
        self.idle_activity = true;
        self.silent_since = None;
        self.opened_at = Some(now);
    }

    fn handle_stream_outcome(&mut self, action: &str, outcome: StreamOpOutcome) {
        if let StreamOpOutcome::Fatal(kind, msg) = outcome {
            self.record_loss(LossKey::Stream(kind, msg.clone()), &format!("{action}: {msg}"));
            self.drop_active();
        }
    }

    fn drop_if_failed(&mut self) {
        let failed = self
            .stream
            .as_ref()
            .is_some_and(|active| active.shared.is_failed());
        if !failed {
            return;
        }
        if let Some(active) = self.stream.as_ref() {
            let (kind, msg) = active.shared.fatal_error();
            self.record_loss(LossKey::Stream(kind, msg.clone()), &msg);
        }
        self.drop_active();
    }

    fn record_loss(&mut self, key: LossKey, message: &str) {
        if self.last_logged_loss.as_ref() == Some(&key) {
            tracing::debug!(error = %message, "audio output stopped again");
            return;
        }
        tracing::error!(error = %message, "audio output stopped");
        self.last_logged_loss = Some(key);
        self.reopen_logged = false;
    }

    fn drop_active(&mut self) {
        if let Some(active) = self.stream.take() {
            let shared = active.shared;
            drop(active.stream);
            self.playlist_state = shared.playlist_state();
        }
        self.silent_since = None;
        self.idle_activity = false;
        self.opened_at = None;
    }
}

#[cfg(test)]
fn map_start_error(error: StreamOpError) -> PlayerError {
    match error {
        StreamOpError::Cpal(cpal_err) => PlayerError::Start(cpal_err),
        StreamOpError::Unsupported => PlayerError::NoDevice,
    }
}
