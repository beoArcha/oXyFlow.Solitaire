//! Sound for the TUI: embeds audio assets via `build.rs` and translates `oxysol-tui` settings,
//! cues and channels to `oxysol-audio::Player`. Without the `audio` feature, on a remote session,
//! or without a device, [`NullAudio`] or disconnected [`Player`] state keeps the game silent and
//! reports why in [`AudioStatus`].

pub mod assets;
#[cfg(feature = "audio")]
mod clock;
#[cfg(any(feature = "audio", test))]
mod sample;
#[cfg(any(feature = "audio", feature = "dev-bridge", test))]
mod step;

use std::collections::BTreeMap;
#[cfg(feature = "audio")]
use std::sync::Arc;
#[cfg(feature = "audio")]
use std::time::{Duration, Instant};

#[cfg(feature = "audio")]
use oxysol_audio::player::{AudioOpener, AudioStream, CpalStream};
#[cfg(feature = "audio")]
use oxysol_audio::{DEFAULT_SPEED_PERCENT, Loader, Player, clamp_speed_percent};
use oxysol_audio::{MAX_LEVEL, Rule, Settings};
#[cfg(any(feature = "audio", test))]
use oxysol_tui::SoundCue;
#[cfg(any(feature = "audio", test))]
use oxysol_tui::audio::AudioChannel;
use oxysol_tui::audio::MusicGenre;
#[cfg(any(feature = "audio", feature = "dev-bridge"))]
use oxysol_tui::audio::PieceInfo;
#[cfg(feature = "audio")]
use oxysol_tui::audio::SoundSample;
use oxysol_tui::caps::TerminalCaps;
use oxysol_tui::{Audio, AudioSettings, AudioStatus, NullAudio};

pub use assets::style_list;
#[cfg(feature = "audio")]
use clock::PieceClock;

#[cfg(feature = "audio")]
const DEFAULT_STYLE: &str = "default";
/// Time a whole piece may take beyond its length. An audition fades out just before its limit, so
/// the limit lies after the last note has died away.
#[cfg(feature = "audio")]
const PIECE_MARGIN: Duration = Duration::from_secs(1);
/// Sample rate in hertz used to load the embedded library when no device names one; piece lengths
/// do not depend on it.
#[cfg(feature = "dev-bridge")]
const SIMULATED_SAMPLE_RATE: u32 = 44_100;
const TAG_IN_GAME: &str = "in-game";
const TAG_MAIN_MENU: &str = "main-menu";
const TAG_WIN: &str = "win";
const TAG_EFFECT: &str = "effect";
const TAG_INTERFACE: &str = "interface";
/// Level percentage applied to menu cues inside the shared effects channel so the menu stays
/// quiet beside board cues.
const INTERFACE_LEVEL: u8 = 50;

/// The audio for this session, seeded with `0` for the playlist RNG.
pub fn create(caps: &TerminalCaps) -> Box<dyn Audio> {
    create_with_seed(caps, 0)
}

/// The audio for this session with an injected `music_seed` for the playlist RNG, kept separate
/// from deal seeds.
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
    Box::new(RunnerAudio::new(
        Player::start(loader(), music_seed),
        music_seed,
    ))
}

#[cfg(not(feature = "audio"))]
fn open_device(_music_seed: u64) -> Box<dyn Audio> {
    silent(AudioStatus::NotBuilt)
}

/// Device audio using a custom [`AudioOpener`] at start-up and on background reopen.
#[cfg(feature = "audio")]
pub fn with_opener<O>(opener: O, music_seed: u64) -> Box<dyn Audio>
where
    O: AudioOpener + 'static,
{
    Box::new(RunnerAudio::new(
        Player::start_with(opener, loader(), music_seed),
        music_seed,
    ))
}

#[cfg(feature = "audio")]
fn loader() -> Loader {
    Box::new(step::load_library)
}

/// The status of a device output. The library loads as a whole, so a failed load leaves the
/// selected style unloadable (`StyleFailed`) whatever the device does; otherwise a stopped stream
/// takes precedence over a style the library does not have.
#[cfg(any(feature = "audio", test))]
const fn device_status(library_failed: bool, running: bool, has_style: bool) -> AudioStatus {
    match (library_failed, running, has_style) {
        (true, _, _) | (false, true, false) => AudioStatus::StyleFailed,
        (false, false, _) => AudioStatus::NoDevice,
        (false, true, true) => AudioStatus::Ready,
    }
}

/// Translates TUI [`AudioSettings`] into tag-based `oxysol-audio` [`Settings`].
pub fn to_runner_settings(settings: &AudioSettings) -> Settings {
    let opts = &settings.audio;
    let master = if opts.enabled {
        opts.master.min(MAX_LEVEL)
    } else {
        0
    };
    let mut rules = BTreeMap::new();
    rules.insert(
        TAG_IN_GAME.to_owned(),
        Rule {
            on: opts.game_music.enabled,
            level: opts.game_music.level.min(MAX_LEVEL),
        },
    );
    rules.insert(
        TAG_MAIN_MENU.to_owned(),
        Rule {
            on: opts.menu_music.enabled,
            level: opts.menu_music.level.min(MAX_LEVEL),
        },
    );
    rules.insert(
        TAG_WIN.to_owned(),
        Rule {
            on: opts.win_music.enabled,
            level: opts.win_music.level.min(MAX_LEVEL),
        },
    );
    rules.insert(
        TAG_EFFECT.to_owned(),
        Rule {
            on: opts.effects.enabled,
            level: opts.effects.level.min(MAX_LEVEL),
        },
    );
    rules.insert(
        TAG_INTERFACE.to_owned(),
        Rule {
            on: true,
            level: INTERFACE_LEVEL,
        },
    );
    for genre in MusicGenre::ALL {
        rules.insert(
            genre.id().to_owned(),
            Rule {
                on: opts.genres.contains(genre),
                level: MAX_LEVEL,
            },
        );
    }
    Settings {
        style: settings.style.clone(),
        master,
        fades_on_win: opts.fades_on_win,
        equalizer: opts.equalizer.effective_bands(),
        rules,
    }
}

#[cfg(any(feature = "audio", test))]
pub(crate) const fn desired_scene(
    in_game: bool,
    menu_music_enabled: bool,
    has_main_menu: bool,
) -> Option<&'static str> {
    match (in_game, menu_music_enabled) {
        (true, _) => Some(TAG_IN_GAME),
        (false, true) if has_main_menu => Some(TAG_MAIN_MENU),
        (false, true) => Some(TAG_IN_GAME),
        (false, false) => None,
    }
}

#[cfg(any(feature = "audio", test))]
pub(crate) const fn channel_tag(channel: AudioChannel) -> &'static str {
    match channel {
        AudioChannel::GameMusic => TAG_IN_GAME,
        AudioChannel::MenuMusic => TAG_MAIN_MENU,
        AudioChannel::WinMusic => TAG_WIN,
        AudioChannel::Effects => TAG_EFFECT,
    }
}

#[cfg(any(feature = "audio", test))]
pub(crate) const fn cue_sound_id(cue: SoundCue) -> &'static str {
    match cue {
        SoundCue::CardPick => "card_pick",
        SoundCue::CardPlace => "card_place",
        SoundCue::CardFlip => "card_flip",
        SoundCue::StockDeal => "stock_deal",
        SoundCue::Illegal => "illegal",
        SoundCue::Undo => "undo",
        SoundCue::Hint => "hint",
        SoundCue::MenuMove => "menu_move",
        SoundCue::MenuSelect => "menu_select",
        SoundCue::MenuOpen => "menu_open",
        SoundCue::MenuBack => "menu_back",
        SoundCue::MenuToggle => "menu_toggle",
        SoundCue::MenuStep(channel) => step::sound_id(channel),
        SoundCue::MenuUnavailable => "menu_unavailable",
        SoundCue::Celebration(id) => id.id(),
    }
}

#[cfg(feature = "audio")]
struct RunnerAudio<S: AudioStream = CpalStream> {
    player: Player<S>,
    last_style: String,
    in_game: bool,
    menu_music_enabled: bool,
    sample_turns: sample::Turns,
    pieces: Vec<PieceInfo>,
    pieces_library: Option<Arc<oxysol_audio::Library>>,
    playing_piece: Option<String>,
    piece_clock: Option<PieceClock>,
    piece_speed: u8,
    music_held: bool,
}

/// The music and win pieces of the embedded library, for a session without an output device.
#[cfg(feature = "dev-bridge")]
pub fn embedded_pieces() -> Result<Vec<PieceInfo>, oxysol_audio::LibraryError> {
    step::load_library(SIMULATED_SAMPLE_RATE).map(|library| translate_pieces(&library))
}

#[cfg(any(feature = "audio", feature = "dev-bridge"))]
fn translate_pieces(library: &oxysol_audio::Library) -> Vec<PieceInfo> {
    library
        .pieces()
        .iter()
        .map(|piece| PieceInfo {
            id: piece.id.clone(),
            title: piece.title.clone(),
            tags: piece.tags.clone(),
            length: piece.length,
        })
        .collect()
}

#[cfg(feature = "audio")]
impl<S: AudioStream + 'static> RunnerAudio<S> {
    fn new(player: Player<S>, first_sample: u64) -> Self {
        let pieces_library = player.library().cloned();
        let pieces = pieces_library
            .as_deref()
            .map_or_else(Vec::new, translate_pieces);
        Self {
            player,
            last_style: DEFAULT_STYLE.to_owned(),
            in_game: false,
            menu_music_enabled: false,
            sample_turns: sample::Turns::new(first_sample),
            pieces,
            pieces_library,
            playing_piece: None,
            piece_clock: None,
            piece_speed: DEFAULT_SPEED_PERCENT,
            music_held: false,
        }
    }

    fn library_changed(&self) -> bool {
        match (&self.pieces_library, self.player.library()) {
            (Some(cached), Some(live)) => !Arc::ptr_eq(cached, live),
            (None, None) => false,
            _ => true,
        }
    }

    fn sync_pieces(&mut self) {
        if !self.library_changed() {
            return;
        }
        let library = self.player.library().cloned();
        self.pieces = library.as_deref().map_or_else(Vec::new, translate_pieces);
        self.pieces_library = library;
    }

    fn has_main_menu(&self) -> bool {
        self.player
            .library()
            .is_some_and(|lib| lib.tag(TAG_MAIN_MENU).is_some())
    }

    fn sync_scene(&mut self) {
        let scene = desired_scene(self.in_game, self.menu_music_enabled, self.has_main_menu());
        self.player.scene(scene);
    }
}

#[cfg(feature = "audio")]
impl<S: AudioStream + 'static> Audio for RunnerAudio<S> {
    fn status(&self) -> AudioStatus {
        device_status(
            self.player.is_library_failed(),
            self.player.is_running(),
            self.player.has_style(&self.last_style),
        )
    }

    fn configure(&mut self, settings: &AudioSettings) {
        self.last_style = settings.style.clone();
        self.menu_music_enabled = settings.audio.menu_music.enabled;
        self.player.configure(&to_runner_settings(settings));
        self.sync_scene();
        self.sync_pieces();
    }

    fn play(&mut self, cue: SoundCue) {
        self.player.play(cue_sound_id(cue));
    }

    fn stop(&mut self, channel: AudioChannel) {
        self.player.stop(channel_tag(channel));
    }

    fn start_sample(&mut self, sample: SoundSample) {
        self.piece_clock = None;
        self.player.set_audition_speed(DEFAULT_SPEED_PERCENT);
        let Some(library) = self.player.library().cloned() else {
            self.playing_piece = None;
            return;
        };
        let turn = self.sample_turns.next(sample);
        match sample {
            SoundSample::FadeOnWin { genres, families } => {
                match sample::listen_plan(genres, families, &library, turn) {
                    Some(choice) => {
                        self.playing_piece = Some(choice.piece.to_owned());
                        self.player.listen(&choice.plan);
                    }
                    None => {
                        self.playing_piece = None;
                        self.player.audition(&[]);
                    }
                }
            }
            other => {
                let chosen = sample::clips(other, &library, turn);
                self.playing_piece = chosen.piece.map(str::to_owned);
                self.player.audition(&chosen.clips);
            }
        }
    }

    fn play_piece(&mut self, id: &str) {
        let Some(piece) = self.pieces.iter().find(|piece| piece.id == id) else {
            return;
        };
        self.player.set_audition_speed(self.piece_speed);
        self.player.audition(&[(id, piece.length + PIECE_MARGIN)]);
        self.playing_piece = Some(id.to_owned());
        self.piece_clock = Some(PieceClock::new(piece.length, self.piece_speed));
    }

    fn set_piece_speed(&mut self, percent: u8) {
        let clamped = clamp_speed_percent(percent);
        self.piece_speed = clamped;
        if let Some(clock) = &mut self.piece_clock {
            clock.set_speed(clamped);
        }
        self.player.set_audition_speed(clamped);
    }

    fn seek_piece(&mut self, position: Duration) {
        let Some(clock) = self.piece_clock.as_mut() else {
            return;
        };
        if !self.player.is_auditioning() {
            return;
        }
        clock.seek(position.min(clock.length()));
        self.player.seek_audition(position);
    }

    fn piece_position(&self) -> Option<Duration> {
        self.piece_clock
            .as_ref()
            .filter(|_| self.sample_playing())
            .map(PieceClock::position)
    }

    fn hold_music(&mut self, held: bool) {
        if self.music_held != held {
            self.music_held = held;
            self.player.hold_music(held);
        }
    }

    fn stop_sample(&mut self) {
        self.playing_piece = None;
        self.piece_clock = None;
        self.player.end_audition();
    }

    fn sample_playing(&self) -> bool {
        self.player.is_auditioning()
    }

    fn pieces(&self) -> &[PieceInfo] {
        &self.pieces
    }

    fn playing_piece(&self) -> Option<&str> {
        if self.sample_playing() {
            self.playing_piece.as_deref()
        } else {
            None
        }
    }

    fn set_in_game(&mut self, in_game: bool) {
        self.in_game = in_game;
        self.sync_scene();
    }

    fn tick(&mut self, now: Instant) {
        let had_library = self.player.library().is_some();
        self.player.tick(now);
        if let Some(clock) = &mut self.piece_clock {
            clock.tick(now);
        }
        if !had_library && self.player.library().is_some() {
            self.sync_scene();
        }
        if self.library_changed() {
            self.sync_pieces();
        }
    }
}

#[cfg(test)]
mod tests;
