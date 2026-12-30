//! Real-time device playback via `cpal`, bounded non-blocking command delivery, background
//! device reopening and idle stream pause.

mod active;
pub mod device;
mod loss;
mod queue;
mod reopen;
pub mod shared;
mod worker;

#[cfg(test)]
mod audition_tests;
#[cfg(test)]
mod fake_device_tests;
#[cfg(test)]
mod lifecycle_tests;
#[cfg(test)]
mod listen_tests;
#[cfg(test)]
mod log_capture_tests;
#[cfg(test)]
mod queue_tests;
#[cfg(test)]
mod tests;

use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

use active::ActiveStream;
pub use device::{AudioOpener, AudioStream, CpalOpener, CpalStream, PlayerError, StreamOpError};
use loss::{Loss, LossLog};
use oxysol_music::{DEFAULT_SPEED_PERCENT, clamp_speed_percent};
pub use worker::Loader;
use worker::ReopenWorker;

use crate::engine::{
    Audition, Command, Listen, ListenPlan, MAX_CLIPS, PlaylistState, SeekAudition,
};
use crate::library::Library;
use crate::settings::Settings;

/// An output that lasts this long has worked, so its next loss counts as a new one.
const STABLE_OUTPUT_DURATION: Duration = Duration::from_secs(5);

/// Interface-thread handle owning the output stream, command channel and background reopener.
pub struct Player<S: AudioStream = CpalStream> {
    stream: Option<ActiveStream<S>>,
    worker: Option<ReopenWorker<S>>,
    library: Option<Arc<Library>>,
    library_failed: bool,
    playlist_state: PlaylistState,
    last_settings: Option<Settings>,
    last_scene: Option<String>,
    music_held: bool,
    audition_speed: u8,
    last_reopen_attempt: Option<Instant>,
    reopen_in_flight: bool,
    losses: LossLog,
}

impl Player<CpalStream> {
    /// Attempts to open the default `cpal` output device; if no device is available, starts silent
    /// and reopens later in [`Player::tick`].
    pub fn start(load: Loader, music_seed: u64) -> Self {
        Self::start_with(CpalOpener, load, music_seed)
    }
}

impl<S: AudioStream + 'static> Player<S> {
    /// Attempts to open an output stream through `opener`; on failure logs once and starts in the
    /// disconnected state so [`Player::tick`] can reopen later unless library loading failed.
    pub fn start_with<O: AudioOpener<Stream = S>>(
        mut opener: O,
        mut load: Loader,
        music_seed: u64,
    ) -> Self {
        let playlist_state = PlaylistState::new(music_seed);
        let mut cached = None;
        let first = worker::open_with_cache(&mut opener, &mut load, &mut cached, playlist_state);
        let mut player = Self {
            stream: None,
            worker: None,
            library: None,
            library_failed: false,
            playlist_state,
            last_settings: None,
            last_scene: None,
            music_held: false,
            audition_speed: DEFAULT_SPEED_PERCENT,
            last_reopen_attempt: None,
            reopen_in_flight: false,
            losses: LossLog::default(),
        };
        let library_failed = matches!(first, Err(PlayerError::Library(_)));
        match first {
            Ok(opened) => {
                player.attach(opened);
            }
            Err(PlayerError::Library(error)) => player.fail_library(&error),
            Err(error) => {
                tracing::warn!(kind = ?error.notice_kind(), "no sound output");
                tracing::debug!(error = &error as &dyn Error, "no sound output");
            }
        }
        if !library_failed {
            player.worker = Some(ReopenWorker::spawn(opener, load, cached));
        }
        player
    }

    pub fn configure(&mut self, settings: &Settings) {
        self.last_settings = Some(settings.clone());
        self.deliver(|active| {
            active.mix = active.library.mix(settings);
            let resume = active.library.is_mix_audible(&active.mix);
            Some((Command::Configure(active.mix), resume))
        });
    }

    pub fn scene(&mut self, tag: Option<&str>) {
        self.last_scene = tag.map(str::to_owned);
        self.deliver(|active| {
            let resolved = tag.and_then(|name| active.library.tag(name));
            let resume = active.library.is_scene_audible(resolved, &active.mix);
            Some((Command::Scene(resolved), resume))
        });
    }

    /// Plays the sound `id`. A sound the current settings make inaudible is dropped, so it neither
    /// wakes a paused stream nor is heard later.
    pub fn play(&mut self, id: &str) {
        self.deliver(|active| {
            let key = active.library.sound(id)?;
            active
                .library
                .is_sound_audible(key, &active.mix)
                .then_some((Command::Play(key), true))
        });
    }

    /// Holds the scene's music silent in place, or releases it to fade back in where it stopped.
    /// Releasing wakes a paused stream when the scene's music can be heard.
    pub fn hold_music(&mut self, held: bool) {
        self.music_held = held;
        let scene = self.last_scene.clone();
        self.deliver(|active| {
            let resume = !held
                && active.library.is_scene_audible(
                    scene.as_deref().and_then(|name| active.library.tag(name)),
                    &active.mix,
                );
            Some((Command::HoldMusic(held), resume))
        });
    }

    pub fn stop(&mut self, tag: &str) {
        self.deliver(|active| {
            let resolved = active.library.tag(tag)?;
            Some((Command::Stop(resolved), false))
        });
    }

    /// Plays `clips`, at most [`MAX_CLIPS`] of them, one after another in place of a running
    /// audition, each no longer than its time. Switches are ignored, levels are followed, and the
    /// music waits until the end. An unknown sound is left out.
    pub fn audition(&mut self, clips: &[(&str, Duration)]) {
        self.deliver(|active| {
            let mut resolved = [None; MAX_CLIPS];
            let known = clips
                .iter()
                .filter_map(|&(id, longest)| active.library.clip(id, longest));
            for (slot, clip) in resolved.iter_mut().zip(known) {
                *slot = Some(clip);
            }
            let audition = Audition {
                id: active.begin_audition(),
                clips: resolved,
            };
            Some((Command::Audition(audition), true))
        });
    }

    /// Moves the playing audition to `position`. A position at or past its end finishes it as if
    /// it had played to its end.
    pub fn seek_audition(&mut self, position: Duration) {
        self.deliver(|active| {
            let id = active.current_audition()?;
            let seek = SeekAudition {
                id,
                position: u64::from(active.library.frames(position)),
            };
            Some((Command::SeekAudition(seek), false))
        });
    }

    /// Sets playback speed in percent (`50..=150`) for auditions only; game music, wins and effects
    /// always play at 100 %.
    pub fn set_audition_speed(&mut self, percent: u8) {
        let clamped = clamp_speed_percent(percent);
        self.audition_speed = clamped;
        self.deliver(|_| Some((Command::AuditionSpeed(clamped), false)));
    }

    /// Plays the listen of `plan` in place of a running audition or listen. An unknown sound leaves
    /// nothing to play.
    pub fn listen(&mut self, plan: &ListenPlan<'_>) {
        self.deliver(|active| {
            let music = active.library.sound(plan.music)?;
            let win = active.library.sound(plan.win)?;
            let listen = Listen {
                id: active.begin_audition(),
                music,
                win,
                lead: active.library.frames(plan.lead),
                win_frames: active.library.frames(plan.win_for),
                tail: active.library.frames(plan.tail),
            };
            Some((Command::Listen(listen), true))
        });
    }

    pub fn end_audition(&mut self) {
        self.deliver(|active| {
            active
                .forget_audition()
                .then_some((Command::EndAudition, false))
        });
    }

    /// Whether an audition is waiting to start or playing. It ends by itself, with
    /// [`Player::end_audition`], or with its output: a reopened one does not take it up again.
    pub fn is_auditioning(&self) -> bool {
        self.is_running()
            && self
                .stream
                .as_ref()
                .is_some_and(ActiveStream::is_auditioning)
    }

    /// Call regularly: delivers waiting commands, drops a lost output and reopens it, and pauses an
    /// idle one.
    pub fn tick(&mut self, now: Instant) {
        self.drop_if_failed();
        if let Some(active) = &mut self.stream {
            active.log_transient_notices();
            if active.sender.flush().is_err() {
                self.lose(Loss::channel_closed());
            }
        }
        self.poll_worker();
        let Some(active) = &mut self.stream else {
            self.maybe_start_reopen(now);
            return;
        };
        if active.has_worked_for(now, STABLE_OUTPUT_DURATION) {
            self.losses.recovered();
        }
        if let Some(loss) = active.tick_idle(now) {
            self.lose(loss);
        }
    }

    pub fn is_running(&self) -> bool {
        self.stream
            .as_ref()
            .is_some_and(|active| !active.shared.is_failed())
    }

    /// True once the library has failed to load; the output then stays silent for good.
    pub fn is_library_failed(&self) -> bool {
        self.library_failed
    }

    pub fn library(&self) -> Option<&Arc<Library>> {
        self.library.as_ref()
    }

    pub fn has_style(&self, id: &str) -> bool {
        self.library.as_ref().is_some_and(|lib| lib.has_style(id))
    }

    #[cfg(test)]
    fn is_reopening(&self) -> bool {
        self.reopen_in_flight
    }

    #[cfg(test)]
    fn is_paused(&self) -> bool {
        self.stream.as_ref().is_some_and(|active| active.paused)
    }

    /// `prepare` names the command and whether it must wake a paused stream.
    fn deliver(&mut self, prepare: impl FnOnce(&mut ActiveStream<S>) -> Option<(Command, bool)>) {
        self.drop_if_failed();
        let Some(active) = &mut self.stream else {
            return;
        };
        let Some((command, resume)) = prepare(active) else {
            return;
        };
        let loss = if active.sender.send(command).is_err() {
            Some(Loss::channel_closed())
        } else if resume {
            active.wake()
        } else {
            None
        };
        if let Some(loss) = loss {
            self.lose(loss);
        }
    }

    fn drop_if_failed(&mut self) {
        let Some(active) = &self.stream else {
            return;
        };
        if !active.shared.is_failed() {
            return;
        }
        let (kind, message) = active.shared.fatal_error();
        self.lose(Loss {
            kind: Some(kind),
            message,
        });
    }

    fn lose(&mut self, loss: Loss) {
        self.losses.lost(loss);
        if let Some(active) = self.stream.take() {
            drop(active.stream);
            self.playlist_state = active.shared.playlist_state();
        }
    }
}
