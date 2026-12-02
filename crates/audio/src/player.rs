//! Real-time device playback via `cpal`, bounded non-blocking command delivery, background
//! device reopening and idle stream pause.

mod active;
pub mod device;
mod mailbox;
mod queue;
pub mod shared;
mod worker;

#[cfg(test)]
mod queue_tests;
#[cfg(test)]
mod tests;

use std::sync::Arc;
use std::time::{Duration, Instant};

use active::ActiveStream;
pub use device::{AudioOpener, AudioStream, CpalOpener, CpalStream, PlayerError, StreamOpError};
use shared::NoticeKind;
pub use worker::Loader;
use worker::{OpenedOutput, ReopenWorker};

use crate::engine::{Command, PlaylistState};
use crate::library::Library;
use crate::settings::Settings;

const REOPEN_INTERVAL: Duration = Duration::from_secs(2);

/// Interface-thread handle owning the output stream, command channel and background reopener.
pub struct Player<S: AudioStream = CpalStream> {
    stream: Option<ActiveStream<S>>,
    worker: ReopenWorker<S>,
    library: Option<Arc<Library>>,
    playlist_state: PlaylistState,
    last_settings: Option<Settings>,
    last_scene: Option<String>,
    last_reopen_attempt: Option<Instant>,
    reopen_in_flight: bool,
    idle_activity: bool,
    silent_since: Option<Instant>,
}

impl Player<CpalStream> {
    /// Opens the default `cpal` output device, loads the library at its sample rate, and starts
    /// playback.
    pub fn open(load: Loader, music_seed: u64) -> Result<Self, PlayerError> {
        Self::open_with(CpalOpener, load, music_seed)
    }

    /// Attempts to open the default `cpal` output device; if no device is available, starts silent
    /// and reopens later in [`Player::tick`].
    pub fn start(load: Loader, music_seed: u64) -> Self {
        Self::start_with(CpalOpener, load, music_seed)
    }
}

impl<S: AudioStream + 'static> Player<S> {
    /// Opens an output stream through `opener`, loads the library at its sample rate, and starts
    /// playback.
    pub fn open_with<O: AudioOpener<Stream = S>>(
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
        ))
    }

    /// Attempts to open an output stream through `opener`; on failure logs once and starts in the
    /// disconnected state so [`Player::tick`] can reopen later.
    pub fn start_with<O: AudioOpener<Stream = S>>(
        mut opener: O,
        mut load: Loader,
        music_seed: u64,
    ) -> Self {
        let playlist_state = PlaylistState::new(music_seed);
        let mut cached = None;
        match worker::open_with_cache(&mut opener, &mut load, &mut cached, playlist_state) {
            Ok(opened) => match opened.stream.play() {
                Ok(()) => Self::from_opened(opened, opener, load, cached, playlist_state),
                Err(error) => {
                    tracing::warn!(%error, "no sound output; the game runs silent");
                    Self::disconnected(opener, load, cached, playlist_state)
                }
            },
            Err(error) => {
                tracing::warn!(%error, "no sound output; the game runs silent");
                Self::disconnected(opener, load, cached, playlist_state)
            }
        }
    }

    fn from_opened<O: AudioOpener<Stream = S>>(
        opened: OpenedOutput<S>,
        opener: O,
        load: Loader,
        cached: Option<Arc<Library>>,
        playlist_state: PlaylistState,
    ) -> Self {
        let library = Arc::clone(&opened.library);
        let active = ActiveStream::from_opened(opened);
        let worker = ReopenWorker::spawn(opener, load, cached);
        Self {
            stream: Some(active),
            worker,
            library: Some(library),
            playlist_state,
            last_settings: None,
            last_scene: None,
            last_reopen_attempt: None,
            reopen_in_flight: false,
            idle_activity: false,
            silent_since: None,
        }
    }

    fn disconnected<O: AudioOpener<Stream = S>>(
        opener: O,
        load: Loader,
        cached: Option<Arc<Library>>,
        playlist_state: PlaylistState,
    ) -> Self {
        let library = cached.as_ref().map(Arc::clone);
        let worker = ReopenWorker::spawn(opener, load, cached);
        Self {
            stream: None,
            worker,
            library,
            playlist_state,
            last_settings: None,
            last_scene: None,
            last_reopen_attempt: None,
            reopen_in_flight: false,
            idle_activity: false,
            silent_since: None,
        }
    }

    pub fn configure(&mut self, settings: &Settings) {
        self.last_settings = Some(settings.clone());
        self.drop_if_failed();
        let Some(active) = &mut self.stream else {
            return;
        };
        let mix = active.library.mix(settings);
        active.sender.send(Command::Configure(mix));
        self.idle_activity = true;
        self.silent_since = None;
        if !active.resume_if_paused() {
            self.drop_active();
        }
    }

    pub fn scene(&mut self, tag: Option<&str>) {
        self.last_scene = tag.map(str::to_owned);
        self.drop_if_failed();
        let Some(active) = &mut self.stream else {
            return;
        };
        let resolved = tag.and_then(|name| active.library.tag(name));
        active.sender.send(Command::Scene(resolved));
        self.idle_activity = true;
        self.silent_since = None;
        if !active.resume_if_paused() {
            self.drop_active();
        }
    }

    pub fn play(&mut self, id: &str) {
        self.drop_if_failed();
        let Some(active) = &mut self.stream else {
            return;
        };
        let Some(key) = active.library.sound(id) else {
            return;
        };
        active.sender.send(Command::Play(key));
        self.idle_activity = true;
        self.silent_since = None;
        if !active.resume_if_paused() {
            self.drop_active();
        }
    }

    pub fn stop(&mut self, tag: &str) {
        self.drop_if_failed();
        let Some(active) = &mut self.stream else {
            return;
        };
        let Some(resolved) = active.library.tag(tag) else {
            return;
        };
        active.sender.send(Command::Stop(resolved));
        self.idle_activity = true;
        self.silent_since = None;
    }

    /// Checks stream health, collects completed background reopens, throttles new reopen attempts
    /// to every two seconds, and pauses an idle stream after five silent seconds.
    pub fn tick(&mut self, now: Instant) {
        self.drop_if_failed();
        if let Some(active) = &mut self.stream {
            active.log_transient_notices();
        }
        self.poll_worker();
        if self.stream.is_none() {
            self.maybe_start_reopen(now);
            return;
        }
        let keep = self.stream.as_mut().is_some_and(|active| {
            active.update_idle_pause(now, &mut self.idle_activity, &mut self.silent_since)
        });
        if !keep {
            self.drop_active();
        }
    }

    pub fn is_running(&self) -> bool {
        self.stream
            .as_ref()
            .is_some_and(|active| !active.shared.is_failed())
    }

    pub fn is_reopening(&self) -> bool {
        self.reopen_in_flight
    }

    pub fn is_paused(&self) -> bool {
        self.stream.as_ref().is_some_and(|active| active.paused)
    }

    pub fn library(&self) -> Option<&Arc<Library>> {
        self.library.as_ref()
    }

    pub fn has_style(&self, id: &str) -> bool {
        self.library.as_ref().is_some_and(|lib| lib.has_style(id))
    }

    fn poll_worker(&mut self) {
        let Some(result) = self.worker.try_recv() else {
            return;
        };
        self.reopen_in_flight = false;
        match result {
            Ok(opened) => self.attach_opened(opened),
            Err(error) => tracing::debug!(%error, "sound output reopen failed"),
        }
    }

    fn maybe_start_reopen(&mut self, now: Instant) {
        if self.reopen_in_flight {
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

    fn attach_opened(&mut self, opened: OpenedOutput<S>) {
        tracing::info!(sample_rate = opened.sample_rate, "sound output reopened");
        let library = Arc::clone(&opened.library);
        self.library = Some(Arc::clone(&library));
        let mut active = ActiveStream::from_opened(opened);
        if let Some(settings) = &self.last_settings {
            let mix = library.mix(settings);
            active.sender.send(Command::Configure(mix));
        }
        if let Some(scene_name) = &self.last_scene {
            let resolved = library.tag(scene_name);
            active.sender.send(Command::Scene(resolved));
        }
        if let Err(error) = active.stream.play() {
            let kind = error.notice_kind();
            if !kind.keeps_stream() {
                tracing::error!(?kind, %error, "the reopened sound output failed to start");
                return;
            }
        }
        self.stream = Some(active);
        self.idle_activity = true;
        self.silent_since = None;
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
            let kind = active.shared.fatal_kind().unwrap_or(NoticeKind::Other);
            tracing::error!(?kind, "the sound output stopped; the game runs silent");
        }
        self.drop_active();
    }

    fn drop_active(&mut self) {
        if let Some(active) = self.stream.take() {
            let shared = active.shared;
            drop(active.stream);
            self.playlist_state = shared.playlist_state();
        }
        self.silent_since = None;
        self.idle_activity = false;
    }
}

fn map_start_error(error: StreamOpError) -> PlayerError {
    match error {
        StreamOpError::Cpal(cpal_err) => PlayerError::Start(cpal_err),
        StreamOpError::Unsupported | StreamOpError::Notice(_) => PlayerError::NoDevice,
    }
}
