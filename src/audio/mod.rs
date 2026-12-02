//! Sound for the TUI: sequencing and synthesis as pure code (`sequence`, `style`, `synth`), the embedded
//! sound styles (`bank`), the mixer, and the device output that implements the TUI's `Audio` trait.
//! Without the `audio` feature, on a remote session or without a device, [`NullAudio`] keeps the game
//! silent and reports why in its `AudioStatus`.

pub mod bank;
pub mod mixer;
pub mod sequence;
pub mod style;
pub mod synth;

#[cfg(feature = "audio")]
pub mod output;

#[cfg(test)]
mod test_support;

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
fn open_device(music_seed: u64) -> Box<dyn Audio> {
    device_or_silence_with_seed(output::Output::open(), music_seed)
}

#[cfg(not(feature = "audio"))]
fn open_device(_music_seed: u64) -> Box<dyn Audio> {
    silent(AudioStatus::NotBuilt)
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
        Ok(output) => Box::new(DeviceAudio::new(output, music_seed)),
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
struct DeviceAudio {
    output: output::Output,
    switcher: StyleSwitcher,
}

#[cfg(feature = "audio")]
impl DeviceAudio {
    fn new(output: output::Output, music_seed: u64) -> Self {
        let sample_rate = output.sample_rate();
        let catalog = load_catalog(sample_rate);
        let win_sounds = load_win_sounds(sample_rate);
        Self {
            output,
            switcher: StyleSwitcher::new(catalog, win_sounds, music_seed),
        }
    }

    /// Loads `style` and swaps it into the output. The new mixer is built before the output's lock is
    /// taken, and the one it replaces is dropped after the lock is released.
    fn select_style(&mut self, style: &str) {
        let sample_rate = self.output.sample_rate();
        let loaded = load_bank(style, sample_rate);
        let style_ready = loaded.is_some();
        let next = self.switcher.prepare_mixer(loaded, sample_rate);
        let previous = self.output.replace_mixer(next);
        let result = self.output.with_mixer(|current| {
            self.switcher
                .finish_swap(style, style_ready, &previous, current)
        });
        if let Err(error) = result {
            tracing::error!(%error, "the music cannot start");
        }
    }
}

#[cfg(feature = "audio")]
impl Audio for DeviceAudio {
    fn status(&self) -> AudioStatus {
        device_status(self.output.is_running(), self.switcher.style_ready)
    }

    fn configure(&mut self, settings: &AudioSettings) {
        if self.switcher.style.as_deref() != Some(settings.style.as_str()) {
            self.select_style(&settings.style);
        }
        let result = self
            .output
            .with_mixer(|mixer| mixer.configure(&settings.audio));
        if let Err(error) = result {
            tracing::error!(%error, "the music cannot start");
        }
    }

    fn play(&mut self, cue: SoundCue) {
        if let Err(error) = self.output.try_play(cue) {
            tracing::error!(%error, "a sound cue cannot start");
        }
    }

    fn stop(&mut self, channel: AudioChannel) {
        self.output.with_mixer(|mixer| mixer.stop(channel));
    }

    fn set_in_game(&mut self, in_game: bool) {
        self.switcher.in_game = in_game;
        let result = self.output.with_mixer(|mixer| mixer.set_in_game(in_game));
        if let Err(error) = result {
            tracing::error!(%error, "the music cannot start");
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
            tracing::warn!(%error, "the win celebration sounds cannot be loaded; falling back to style cue");
            WinSounds::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use oxysol_tui::audio::AudioOptions;
    use oxysol_tui::caps::{ColorDepth, TerminalCaps};
    use oxysol_tui::{AudioSettings, SoundCue};

    use super::*;

    const REMOTE: TerminalCaps = TerminalCaps {
        color: ColorDepth::Ansi16,
        unicode: false,
        remote: true,
    };

    fn settings() -> AudioSettings {
        let mut options = AudioOptions::default();
        options.music.enabled = true;
        AudioSettings {
            style: "default".to_owned(),
            audio: options,
        }
    }

    #[test]
    fn a_remote_session_is_silent_and_says_so() {
        let mut audio = create(&REMOTE);
        audio.configure(&settings());
        audio.play(SoundCue::Win);
        assert_eq!(audio.status(), AudioStatus::RemoteSession);
        assert!(!audio.available());
    }

    #[cfg(feature = "audio")]
    #[test]
    fn a_failing_device_is_silent_and_reports_no_device() {
        let mut audio = device_or_silence_with_seed(Err(output::OutputError::NoDevice), 42);
        audio.set_in_game(true);
        audio.configure(&settings());
        audio.play(SoundCue::Win);
        assert_eq!(audio.status(), AudioStatus::NoDevice);
        assert!(!audio.available());
    }

    #[cfg(feature = "audio")]
    #[test]
    fn the_device_reasons_are_checked_in_order() {
        assert_eq!(device_status(false, false), AudioStatus::NoDevice);
        assert_eq!(device_status(false, true), AudioStatus::NoDevice);
        assert_eq!(device_status(true, false), AudioStatus::StyleFailed);
        assert_eq!(device_status(true, true), AudioStatus::Ready);
    }

    #[cfg(feature = "audio")]
    fn music_on_options() -> AudioOptions {
        let mut options = AudioOptions {
            master: 100,
            music_place: oxysol_tui::audio::MusicPlace::Everywhere,
            ..AudioOptions::default()
        };
        options.music.enabled = true;
        options
    }

    #[cfg(feature = "audio")]
    fn three_piece_catalog() -> MusicCatalog {
        use test_support::{Item, RATE, smf_bytes};

        let note = |pitch| {
            smf_bytes(&[
                (0, Item::On(pitch)),
                (480, Item::Off(pitch)),
                (0, Item::End),
            ])
        };
        let manifest = concat!(
            "[[piece]]\nid = \"p_calm\"\nfile = \"c.mid\"\ngenre = \"calm\"\n",
            "[[piece]]\nid = \"p_jazz\"\nfile = \"j.mid\"\ngenre = \"jazz\"\n",
            "[[piece]]\nid = \"p_retro\"\nfile = \"r.mid\"\ngenre = \"retro\"\n",
        );
        let files = std::collections::HashMap::from([
            ("c.mid", note(48)),
            ("j.mid", note(55)),
            ("r.mid", note(62)),
        ]);
        MusicCatalog::build(manifest, |name| files.get(name).map(Vec::as_slice), RATE)
            .expect("test catalog builds")
    }

    #[cfg(feature = "audio")]
    fn advance_one_piece(mixer: &mut Mixer) -> String {
        let mut block = [0.0f32; mixer::BLOCK_FRAMES];
        let initial = mixer
            .current_piece_id()
            .expect("piece is playing")
            .to_owned();
        while mixer.current_piece_id() == Some(initial.as_str()) {
            mixer.fill(&mut block);
        }
        mixer
            .current_piece_id()
            .expect("next piece started")
            .to_owned()
    }

    #[cfg(feature = "audio")]
    #[test]
    fn failed_style_silences_all_channels_including_music() {
        use test_support::RATE;

        let catalog = MusicCatalog::load(RATE).expect("embedded catalog loads");
        let mut switcher = StyleSwitcher::new(catalog, WinSounds::default(), 12_345);
        switcher.in_game = true;
        let initial = Mixer::new(RATE, Bank::default());
        let loaded = load_bank("no-such-style", RATE);
        assert!(loaded.is_none());
        let mut mixer = switcher.prepare_mixer(loaded, RATE);
        switcher
            .finish_swap("no-such-style", false, &initial, &mut mixer)
            .expect("failed swap succeeds");
        assert_eq!(
            device_status(true, switcher.style_ready),
            AudioStatus::StyleFailed
        );

        let opts = music_on_options();
        mixer.configure(&opts).expect("configure succeeds");
        mixer.play(SoundCue::CardPick).expect("play cue");
        mixer.play(SoundCue::Win).expect("play win");
        assert_eq!(mixer.current_piece_id(), None);

        let mut out = vec![0.0f32; RATE as usize];
        mixer.fill(&mut out);
        assert!(out.iter().all(|sample| *sample == 0.0));
    }

    #[cfg(feature = "audio")]
    #[test]
    fn style_swap_carries_rng_state_and_avoids_repeating_the_outgoing_piece() {
        use test_support::RATE;

        let catalog = three_piece_catalog();
        let opts = music_on_options();
        let seed = 99_001;

        let mut reference = Mixer::with_catalog(
            RATE,
            Bank::load("default", RATE).unwrap(),
            catalog.clone(),
            seed,
        );
        reference.configure(&opts).unwrap();
        let mut expected = vec![reference.current_piece_id().unwrap().to_owned()];
        for _ in 0..4 {
            expected.push(advance_one_piece(&mut reference));
        }

        let mut switcher = StyleSwitcher::new(catalog, WinSounds::default(), seed);
        let placeholder = Mixer::new(RATE, Bank::default());
        let default_bank = load_bank("default", RATE);
        let mut first = switcher.prepare_mixer(default_bank, RATE);
        switcher
            .finish_swap("default", true, &placeholder, &mut first)
            .unwrap();
        first.configure(&opts).unwrap();
        let p0 = first.current_piece_id().unwrap().to_owned();
        let p1 = advance_one_piece(&mut first);

        let retro_bank = load_bank("retro", RATE);
        let mut second = switcher.prepare_mixer(retro_bank, RATE);
        switcher
            .finish_swap("retro", true, &first, &mut second)
            .unwrap();
        second.configure(&opts).unwrap();
        let p2 = second.current_piece_id().unwrap().to_owned();
        let p3 = advance_one_piece(&mut second);

        let mut failed = switcher.prepare_mixer(None, RATE);
        switcher
            .finish_swap("broken", false, &second, &mut failed)
            .unwrap();
        failed.configure(&opts).unwrap();
        assert_eq!(failed.current_piece_id(), None);

        let default_again = load_bank("default", RATE);
        let mut third = switcher.prepare_mixer(default_again, RATE);
        switcher
            .finish_swap("default", true, &failed, &mut third)
            .unwrap();
        third.configure(&opts).unwrap();
        let p4 = third.current_piece_id().unwrap().to_owned();

        assert_ne!(p2, p1);
        assert_ne!(p4, p3);
        assert_eq!(vec![p0, p1, p2, p3, p4], expected);
    }

    #[cfg(not(feature = "audio"))]
    #[test]
    fn without_the_feature_sound_is_not_built() {
        let local = TerminalCaps {
            remote: false,
            ..REMOTE
        };
        let mut audio = create(&local);
        audio.configure(&settings());
        audio.play(SoundCue::Win);
        assert_eq!(audio.status(), AudioStatus::NotBuilt);
        assert!(!audio.available());
    }

    #[cfg(not(feature = "audio"))]
    #[test]
    fn remote_is_reported_before_not_built() {
        assert_eq!(create(&REMOTE).status(), AudioStatus::RemoteSession);
    }
}
