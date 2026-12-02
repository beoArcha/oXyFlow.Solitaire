//! Sound for the TUI: sequencing and synthesis live in `oxysol_music` (`sequence`, `synth`),
//! paired here with the `style.toml` and music catalog schema (`style`), the embedded sound
//! styles (`bank`), the mixer, and the device output that implements the TUI's `Audio` trait.
//! Without the `audio` feature, on a remote session or without a device, [`NullAudio`] keeps the
//! game silent and reports why in its `AudioStatus`.

pub mod bank;
pub mod mixer;
pub mod style;
pub use oxysol_music::{sequence, synth};

#[cfg(feature = "audio")]
pub mod output;

#[cfg(test)]
mod test_support;

#[cfg(feature = "audio")]
use std::time::{Duration, Instant};

use oxysol_tui::caps::TerminalCaps;
use oxysol_tui::{Audio, AudioStatus, NullAudio};

#[cfg(feature = "audio")]
use bank::{Bank, MusicCatalog, WinSounds};
#[cfg(feature = "audio")]
use mixer::Mixer;
#[cfg(feature = "audio")]
use oxysol_tui::{AudioSettings, SoundCue, audio::AudioChannel};

/// The audio for this session, seeded with `0` for the playlist RNG. A remote session never opens
/// a device (T-17), and a build without the `audio` feature has no device to open.
pub fn create(caps: &TerminalCaps) -> Box<dyn Audio> {
    create_with_seed(caps, 0)
}

/// The audio for this session with an injected `music_seed` for the playlist RNG, separate from
/// deal seeds (T-54).
pub fn create_with_seed(caps: &TerminalCaps, music_seed: u64) -> Box<dyn Audio> {
    if caps.remote {
        return silent(AudioStatus::RemoteSession);
    }
    open_device(music_seed)
}

fn silent(status: AudioStatus) -> Box<dyn Audio> {
    Box::new(NullAudio::new(status))
}

#[cfg(feature = "audio")]
const REOPEN_INTERVAL: Duration = Duration::from_secs(2);

#[cfg(feature = "audio")]
fn open_device(music_seed: u64) -> Box<dyn Audio> {
    with_opener(output::Output::open, music_seed)
}

#[cfg(not(feature = "audio"))]
fn open_device(_music_seed: u64) -> Box<dyn Audio> {
    silent(AudioStatus::NotBuilt)
}

/// Device audio using `opener` at start-up and to reopen the device after a fatal stream error.
#[cfg(feature = "audio")]
pub fn with_opener<O, F>(mut opener: F, music_seed: u64) -> Box<dyn Audio>
where
    O: output::SoundOutput + 'static,
    F: FnMut() -> Result<O, output::OutputError> + 'static,
{
    let initial = match opener() {
        Ok(output) => Some(output),
        Err(error) => {
            tracing::warn!(%error, "no sound output; the game runs silent");
            None
        }
    };
    Box::new(DeviceAudio::new(initial, opener, music_seed))
}

/// Device audio, or silence when the device could not be opened. The failure is logged here, once.
#[cfg(feature = "audio")]
pub fn device_or_silence(opened: Result<output::Output, output::OutputError>) -> Box<dyn Audio> {
    device_or_silence_with_seed(opened, 0)
}

/// Device audio with an injected `music_seed`, or silence when the device could not be opened.
#[cfg(feature = "audio")]
pub fn device_or_silence_with_seed(
    opened: Result<output::Output, output::OutputError>,
    music_seed: u64,
) -> Box<dyn Audio> {
    match opened {
        Ok(output) => Box::new(DeviceAudio::new(
            Some(output),
            output::Output::open,
            music_seed,
        )),
        Err(error) => {
            tracing::warn!(%error, "no sound output; the game runs silent");
            silent(AudioStatus::NoDevice)
        }
    }
}

/// The status of a device output. A stopped stream means no working device, which takes precedence over
/// a style that failed to load; a working device with a failed style is `StyleFailed`.
#[cfg(feature = "audio")]
const fn device_status(device_running: bool, style_ready: bool) -> AudioStatus {
    match (device_running, style_ready) {
        (false, _) => AudioStatus::NoDevice,
        (true, false) => AudioStatus::StyleFailed,
        (true, true) => AudioStatus::Ready,
    }
}

#[cfg(feature = "audio")]
struct StyleSwitcher {
    catalog: MusicCatalog,
    win_sounds: WinSounds,
    music_seed: u64,
    last_piece: Option<usize>,
    style: Option<String>,
    style_ready: bool,
    in_game: bool,
}

#[cfg(feature = "audio")]
impl StyleSwitcher {
    fn new(catalog: MusicCatalog, win_sounds: WinSounds, music_seed: u64) -> Self {
        Self {
            catalog,
            win_sounds,
            music_seed,
            last_piece: None,
            style: None,
            style_ready: false,
            in_game: false,
        }
    }

    fn prepare_mixer(&self, bank: Option<Bank>, sample_rate: u32) -> Mixer {
        match bank {
            Some(bank) => Mixer::with_assets(
                sample_rate,
                bank,
                self.catalog.clone(),
                self.win_sounds.clone(),
                self.music_seed,
            ),
            None => Mixer::new(sample_rate, Bank::default()),
        }
    }

    fn finish_swap(
        &mut self,
        style: &str,
        style_ready: bool,
        previous: &Mixer,
        next: &mut Mixer,
    ) -> Result<(), synth::SynthError> {
        if self.style_ready {
            self.music_seed = previous.rng_state();
            self.last_piece = previous.current_piece_index();
        }
        self.style_ready = style_ready;
        self.style = Some(style.to_owned());
        if style_ready {
            next.resume_playlist(self.music_seed, self.last_piece);
            next.set_in_game(self.in_game)?;
        }
        Ok(())
    }
}

#[cfg(feature = "audio")]
struct DeviceAudio<O, F> {
    output: Option<O>,
    opener: F,
    switcher: StyleSwitcher,
    loaded_sample_rate: Option<u32>,
    last_settings: Option<AudioSettings>,
    last_reopen_attempt: Option<Instant>,
}

#[cfg(feature = "audio")]
impl<O, F> DeviceAudio<O, F>
where
    O: output::SoundOutput,
    F: FnMut() -> Result<O, output::OutputError>,
{
    fn new(output: Option<O>, opener: F, music_seed: u64) -> Self {
        let (catalog, win_sounds, loaded_sample_rate) = match &output {
            Some(stream) => {
                let sample_rate = stream.sample_rate();
                (
                    load_catalog(sample_rate),
                    load_win_sounds(sample_rate),
                    Some(sample_rate),
                )
            }
            None => (MusicCatalog::default(), WinSounds::default(), None),
        };
        Self {
            output,
            opener,
            switcher: StyleSwitcher::new(catalog, win_sounds, music_seed),
            loaded_sample_rate,
            last_settings: None,
            last_reopen_attempt: None,
        }
    }

    fn drop_if_failed(&mut self) {
        if self
            .output
            .as_ref()
            .is_some_and(|stream| !stream.is_running())
            && let Some(stream) = self.output.take()
            && self.switcher.style_ready
        {
            let (seed, piece) =
                stream.with_mixer(|mixer| (mixer.rng_state(), mixer.current_piece_index()));
            self.switcher.music_seed = seed;
            self.switcher.last_piece = piece;
        }
    }

    fn attach_reopened(&mut self, output: O) {
        let sample_rate = output.sample_rate();
        tracing::info!(sample_rate, "sound output reopened");
        if self.loaded_sample_rate != Some(sample_rate) {
            self.switcher.catalog = load_catalog(sample_rate);
            self.switcher.win_sounds = load_win_sounds(sample_rate);
            self.loaded_sample_rate = Some(sample_rate);
        }
        if let Some(settings) = self.last_settings.clone() {
            self.restore_settings(&output, &settings, sample_rate);
        }
        self.output = Some(output);
    }

    fn restore_settings(&mut self, output: &O, settings: &AudioSettings, sample_rate: u32) {
        let loaded = load_bank(&settings.style, sample_rate);
        let style_ready = loaded.is_some();
        let mut next = self.switcher.prepare_mixer(loaded, sample_rate);
        self.switcher.style_ready = style_ready;
        self.switcher.style = Some(settings.style.clone());
        if style_ready {
            next.resume_playlist(self.switcher.music_seed, self.switcher.last_piece);
            if let Err(error) = next.set_in_game(self.switcher.in_game) {
                tracing::error!(%error, "the music cannot start");
            }
        }
        if let Err(error) = next.configure(&settings.audio) {
            tracing::error!(%error, "the music cannot start");
        }
        drop(output.replace_mixer(next));
    }

    /// Loads `style` and swaps it into the output. The new mixer is built before the output's lock is
    /// taken, and the one it replaces is dropped after the lock is released.
    fn select_style(&mut self, style: &str) {
        let Some(output) = &self.output else {
            return;
        };
        let sample_rate = output.sample_rate();
        let loaded = load_bank(style, sample_rate);
        let style_ready = loaded.is_some();
        let next = self.switcher.prepare_mixer(loaded, sample_rate);
        let previous = output.replace_mixer(next);
        let result = output.with_mixer(|current| {
            self.switcher
                .finish_swap(style, style_ready, &previous, current)
        });
        if let Err(error) = result {
            tracing::error!(%error, "the music cannot start");
        }
    }
}

#[cfg(feature = "audio")]
impl<O, F> Audio for DeviceAudio<O, F>
where
    O: output::SoundOutput,
    F: FnMut() -> Result<O, output::OutputError>,
{
    fn status(&self) -> AudioStatus {
        let running = self
            .output
            .as_ref()
            .is_some_and(output::SoundOutput::is_running);
        device_status(running, self.switcher.style_ready)
    }

    fn configure(&mut self, settings: &AudioSettings) {
        self.last_settings = Some(settings.clone());
        self.drop_if_failed();
        if self.output.is_none() {
            return;
        }
        if self.switcher.style.as_deref() != Some(settings.style.as_str()) {
            self.select_style(&settings.style);
        }
        if let Some(output) = &self.output
            && let Err(error) = output.with_mixer(|mixer| mixer.configure(&settings.audio))
        {
            tracing::error!(%error, "the music cannot start");
        }
    }

    fn play(&mut self, cue: SoundCue) {
        self.drop_if_failed();
        if let Some(output) = &self.output
            && let Err(error) = output.try_play(cue)
        {
            tracing::error!(%error, "a sound cue cannot start");
        }
    }

    fn stop(&mut self, channel: AudioChannel) {
        self.drop_if_failed();
        if let Some(output) = &self.output {
            output.with_mixer(|mixer| mixer.stop(channel));
        }
    }

    fn set_in_game(&mut self, in_game: bool) {
        self.switcher.in_game = in_game;
        self.drop_if_failed();
        if let Some(output) = &self.output
            && let Err(error) = output.with_mixer(|mixer| mixer.set_in_game(in_game))
        {
            tracing::error!(%error, "the music cannot start");
        }
    }

    fn tick(&mut self, now: Instant) {
        self.drop_if_failed();
        if self.output.is_some() {
            return;
        }
        if let Some(last) = self.last_reopen_attempt
            && now.saturating_duration_since(last) < REOPEN_INTERVAL
        {
            return;
        }
        self.last_reopen_attempt = Some(now);
        match (self.opener)() {
            Ok(output) => self.attach_reopened(output),
            Err(error) => tracing::debug!(%error, "sound output reopen failed"),
        }
    }
}

#[cfg(feature = "audio")]
fn load_bank(style: &str, sample_rate: u32) -> Option<Bank> {
    match Bank::load(style, sample_rate) {
        Ok(bank) => Some(bank),
        Err(error) => {
            tracing::warn!(%error, "the sound style cannot be used; the game runs silent");
            None
        }
    }
}

#[cfg(feature = "audio")]
fn load_catalog(sample_rate: u32) -> MusicCatalog {
    match MusicCatalog::load(sample_rate) {
        Ok(catalog) => catalog,
        Err(error) => {
            tracing::warn!(%error, "the music catalog cannot be loaded; music stays silent");
            MusicCatalog::default()
        }
    }
}

#[cfg(feature = "audio")]
fn load_win_sounds(sample_rate: u32) -> WinSounds {
    match WinSounds::load(sample_rate) {
        Ok(sounds) => sounds,
        Err(error) => {
            tracing::warn!(%error, "the win celebration sounds cannot be loaded; win celebrations stay silent");
            WinSounds::default()
        }
    }
}

#[cfg(test)]
mod tests;
