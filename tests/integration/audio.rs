//! Sound at the application boundary. A session without sound, or with a device that fails to open, is
//! still a working game; the sound options report themselves as unavailable.

#[cfg(feature = "audio")]
use std::collections::VecDeque;
#[cfg(feature = "audio")]
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
#[cfg(feature = "audio")]
use std::sync::{Arc, Mutex, PoisonError};
#[cfg(feature = "audio")]
use std::time::Duration;
use std::time::Instant;

use oxysol::audio;
#[cfg(feature = "audio")]
use oxysol::audio::bank::{Bank, MusicCatalog, WinSounds};
#[cfg(feature = "audio")]
use oxysol::audio::mixer::{BLOCK_FRAMES, Mixer};
#[cfg(feature = "audio")]
use oxysol::audio::output::{OutputError, SoundOutput};
use oxysol_tui::Settings;
use oxysol_tui::app::DisplayDeps;
#[cfg(feature = "audio")]
use oxysol_tui::audio::{AudioChannel, AudioOptions, MusicGenre, MusicGenres, MusicPlace};
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use oxysol_tui::storage::memory::MemoryStorage;
use oxysol_tui::theme::UserTheme;
use oxysol_tui::{App, Audio, AudioStatus, Deps, Input, NullClipboard, NullSolver, Zone};
#[cfg(feature = "audio")]
use oxysol_tui::{AudioSettings, CelebrationId, SoundCue};

const LOCAL: TerminalCaps = TerminalCaps {
    color: ColorDepth::TrueColor,
    unicode: true,
    remote: false,
};
const REMOTE: TerminalCaps = TerminalCaps {
    remote: true,
    ..LOCAL
};

#[cfg(feature = "audio")]
fn settings() -> AudioSettings {
    AudioSettings {
        style: "default".to_owned(),
        audio: AudioOptions::default(),
    }
}

#[test]
fn old_json_settings_keep_the_same_audible_result() {
    let old: Settings =
        serde_json::from_str(r#"{"volume":35,"cues":false,"music":true,"sound_style":"retro"}"#)
            .expect("the old JSON settings parse");
    let audio = old.audio();
    assert_eq!(audio.style, "retro");
    assert_eq!(audio.audio.master, 35);
    assert!(audio.audio.music.enabled);
    assert!(!audio.audio.game.enabled);
    assert!(!audio.audio.win.enabled);
    assert!(!audio.audio.menu.enabled);
    for channel in oxysol_tui::audio::AudioChannel::ALL {
        assert_eq!(audio.audio.channel(channel).level, 100);
    }
}

fn app_with(audio: Box<dyn Audio>) -> App {
    App::new(Deps {
        storage: Box::new(MemoryStorage::new()),
        audio,
        clipboard: Box::new(NullClipboard),
        caps: LOCAL,
        seeds: Box::new(|| 7),
        celebration_seed: 0,
        start_seed: None,
        sound_styles: audio::bank::style_list(),
        user_theme: UserTheme::Missing,
        solver: Box::new(NullSolver::default()),
        display: DisplayDeps::none(),
        version: "0.0.0-test",
        zone: Zone::Utc,
    })
}

fn press(app: &mut App, code: KeyCode) {
    app.handle(
        Input::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Instant::now(),
    );
}

fn play_menu_and_quit(app: &mut App) {
    press(app, KeyCode::Down);
    press(app, KeyCode::Up);
    press(app, KeyCode::Char('q'));
    assert!(app.should_quit());
}

#[test]
fn a_remote_session_runs_without_sound() {
    let audio = audio::create(&REMOTE);
    assert_eq!(audio.status(), AudioStatus::RemoteSession);
    assert!(!audio.available());
    let mut app = app_with(audio);
    play_menu_and_quit(&mut app);
}

#[cfg(feature = "audio")]
#[test]
fn a_failing_device_runs_without_sound() {
    let audio = audio::device_or_silence(Err(OutputError::NoDevice));
    assert_eq!(audio.status(), AudioStatus::NoDevice);
    assert!(!audio.available());
    let mut app = app_with(audio);
    play_menu_and_quit(&mut app);
}

#[cfg(feature = "audio")]
#[test]
fn a_failing_device_accepts_settings_and_cues() {
    let mut audio = audio::device_or_silence(Err(OutputError::NoDevice));
    audio.configure(&settings());
    audio.play(SoundCue::CardPick);
    audio.stop(AudioChannel::Win);
    assert!(!audio.available());
}

#[cfg(feature = "audio")]
#[test]
#[ignore = "plays the default sound style on the default sound device; run by hand with --ignored"]
fn the_default_style_plays_on_the_default_device() {
    let mut audio = audio::create(&LOCAL);
    audio.configure(&settings());
    assert!(audio.available());
    audio.play(SoundCue::CardPick);
    std::thread::sleep(std::time::Duration::from_millis(800));
    audio.play(SoundCue::Celebration(CelebrationId::Fireworks1));
    std::thread::sleep(std::time::Duration::from_millis(2_000));
    assert!(audio.available());
}

#[test]
fn a_remote_session_never_reopens_on_tick() {
    let mut audio = audio::create(&REMOTE);
    let start = Instant::now();
    audio.tick(start);
    audio.tick(start + std::time::Duration::from_secs(5));
    assert_eq!(audio.status(), AudioStatus::RemoteSession);

    let mut app = app_with(audio::create(&REMOTE));
    app.handle(Input::Tick, start);
    app.handle(Input::Tick, start + std::time::Duration::from_secs(5));
    assert!(!app.should_quit());
}

#[cfg(feature = "audio")]
#[derive(Clone)]
struct FakeHandle {
    running: Arc<AtomicBool>,
    dropped: Arc<AtomicBool>,
    mixer: Arc<Mutex<Mixer>>,
}

#[cfg(feature = "audio")]
impl FakeHandle {
    fn fail(&self) {
        self.running.store(false, Ordering::Relaxed);
    }

    fn is_dropped(&self) -> bool {
        self.dropped.load(Ordering::Relaxed)
    }

    fn current_piece_id(&self) -> Option<String> {
        self.mixer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .current_piece_id()
            .map(str::to_owned)
    }

    fn fill(&self, out: &mut [f32]) {
        self.mixer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .fill(out);
    }

    fn with_mixer<R>(&self, update: impl FnOnce(&mut Mixer) -> R) -> R {
        let mut mixer = self.mixer.lock().unwrap_or_else(PoisonError::into_inner);
        update(&mut mixer)
    }
}

#[cfg(feature = "audio")]
struct FakeOutput {
    sample_rate: u32,
    running: Arc<AtomicBool>,
    dropped: Arc<AtomicBool>,
    mixer: Arc<Mutex<Mixer>>,
}

#[cfg(feature = "audio")]
impl Drop for FakeOutput {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::Relaxed);
    }
}

#[cfg(feature = "audio")]
impl SoundOutput for FakeOutput {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    fn with_mixer<R>(&self, update: impl FnOnce(&mut Mixer) -> R) -> R {
        let mut mixer = self.mixer.lock().unwrap_or_else(PoisonError::into_inner);
        update(&mut mixer)
    }

    fn replace_mixer(&self, mixer: Mixer) -> Mixer {
        let mut current = self.mixer.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::replace(&mut *current, mixer)
    }

    fn try_play(&self, cue: SoundCue) -> Result<(), oxysol::audio::synth::SynthError> {
        self.mixer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .play(cue)
    }
}

#[cfg(feature = "audio")]
#[derive(Clone, Default)]
struct FakeScript {
    attempts: Arc<AtomicUsize>,
    results: Arc<Mutex<VecDeque<Result<u32, OutputError>>>>,
    handles: Arc<Mutex<Vec<FakeHandle>>>,
}

#[cfg(feature = "audio")]
impl FakeScript {
    fn push(&self, result: Result<u32, OutputError>) {
        self.results
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(result);
    }

    fn attempts(&self) -> usize {
        self.attempts.load(Ordering::Relaxed)
    }

    fn handle(&self, index: usize) -> FakeHandle {
        self.handles.lock().unwrap_or_else(PoisonError::into_inner)[index].clone()
    }

    fn opener(&self) -> impl FnMut() -> Result<FakeOutput, OutputError> + 'static {
        let attempts = Arc::clone(&self.attempts);
        let results = Arc::clone(&self.results);
        let handles = Arc::clone(&self.handles);
        move || {
            attempts.fetch_add(1, Ordering::Relaxed);
            let next = results
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .pop_front()
                .unwrap_or(Err(OutputError::NoDevice));
            let sample_rate = next?;
            let running = Arc::new(AtomicBool::new(true));
            let dropped = Arc::new(AtomicBool::new(false));
            let mixer = Arc::new(Mutex::new(Mixer::new(sample_rate, Bank::default())));
            handles
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(FakeHandle {
                    running: Arc::clone(&running),
                    dropped: Arc::clone(&dropped),
                    mixer: Arc::clone(&mixer),
                });
            Ok(FakeOutput {
                sample_rate,
                running,
                dropped,
                mixer,
            })
        }
    }
}

#[cfg(feature = "audio")]
fn sound_len_in_blocks(mixer: &mut Mixer, max_blocks: usize) -> usize {
    let mut block = [0.0f32; BLOCK_FRAMES];
    let mut last_nonzero = 0;
    for index in 1..=max_blocks {
        mixer.fill(&mut block);
        if block.iter().any(|sample| sample.abs() > 1e-6) {
            last_nonzero = index;
        }
    }
    last_nonzero
}

#[cfg(feature = "audio")]
#[test]
fn fatal_loss_drops_stream_throttles_reopen_to_two_seconds_and_recovers() {
    let script = FakeScript::default();
    script.push(Ok(44_100));
    let mut audio = audio::with_opener(script.opener(), 11);
    let mut opts = settings();
    opts.audio.music.enabled = true;
    opts.audio.music_place = MusicPlace::Everywhere;
    audio.configure(&opts);
    assert_eq!(audio.status(), AudioStatus::Ready);
    assert_eq!(script.attempts(), 1);
    let first = script.handle(0);
    assert!(!first.is_dropped());
    let first_piece = first.current_piece_id();
    assert!(first_piece.is_some());

    let t0 = Instant::now();
    audio.tick(t0);
    assert_eq!(script.attempts(), 1);

    first.fail();
    assert_eq!(audio.status(), AudioStatus::NoDevice);

    script.push(Err(OutputError::NoDevice));
    audio.tick(t0);
    assert!(first.is_dropped());
    assert_eq!(script.attempts(), 2);
    assert_eq!(audio.status(), AudioStatus::NoDevice);

    audio.tick(t0 + Duration::from_millis(1_999));
    assert_eq!(script.attempts(), 2);

    script.push(Ok(44_100));
    audio.tick(t0 + Duration::from_millis(2_000));
    assert_eq!(script.attempts(), 3);
    assert_eq!(audio.status(), AudioStatus::Ready);
    let second = script.handle(1);
    assert!(!second.is_dropped());
    let second_piece = second.current_piece_id();
    assert!(second_piece.is_some());
    assert_ne!(second_piece, first_piece);
}

#[cfg(feature = "audio")]
#[test]
fn reopening_at_a_new_sample_rate_reloads_assets_and_preserves_settings_and_state() {
    let script = FakeScript::default();
    script.push(Ok(44_100));
    let mut audio = audio::with_opener(script.opener(), 77);

    let mut genres = MusicGenres::NONE;
    genres.set(MusicGenre::Retro, true);
    genres.set(MusicGenre::Jazz, true);
    let mut opts = AudioOptions {
        master: 75,
        genres,
        music_place: MusicPlace::InGameOnly,
        ..AudioOptions::default()
    };
    opts.music.enabled = true;
    opts.music.level = 80;
    opts.game.enabled = false;
    opts.game.level = 40;
    opts.win.enabled = true;
    opts.win.level = 90;
    opts.menu.enabled = false;
    opts.menu.level = 20;
    let chosen = AudioSettings {
        style: "retro".to_owned(),
        audio: opts,
    };

    audio.set_in_game(true);
    audio.configure(&chosen);
    let first = script.handle(0);
    assert_eq!(first.current_piece_id().as_deref(), Some("retro"));

    first.fail();
    script.push(Ok(88_200));
    audio.tick(Instant::now());
    assert_eq!(audio.status(), AudioStatus::Ready);
    let second = script.handle(1);
    assert_eq!(second.current_piece_id().as_deref(), Some("retro"));

    let mut music_block = [0.0f32; BLOCK_FRAMES];
    second.fill(&mut music_block);
    assert!(music_block.iter().any(|sample| sample.abs() > 1e-6));

    audio.set_in_game(false);
    let mut release_tail = vec![0.0f32; 88_200];
    second.fill(&mut release_tail);
    let mut silent = vec![0.0f32; BLOCK_FRAMES * 4];
    second.fill(&mut silent);
    assert!(silent.iter().all(|sample| *sample == 0.0));

    audio.play(SoundCue::CardPick);
    second.fill(&mut silent);
    assert!(silent.iter().all(|sample| *sample == 0.0));

    let Ok(retro_44k) = Bank::load("retro", 44_100) else {
        std::process::abort();
    };
    let Ok(win_44k) = WinSounds::load(44_100) else {
        std::process::abort();
    };
    let mut ref_win_mixer =
        Mixer::with_assets(44_100, retro_44k, MusicCatalog::default(), win_44k, 0);
    assert!(ref_win_mixer.configure(&opts).is_ok());
    assert!(
        ref_win_mixer
            .play(SoundCue::Celebration(CelebrationId::Fireworks1))
            .is_ok()
    );
    let blocks_44k = sound_len_in_blocks(&mut ref_win_mixer, 400);

    audio.play(SoundCue::Celebration(CelebrationId::Fireworks1));
    let blocks_88k = second.with_mixer(|mixer| sound_len_in_blocks(mixer, 800));
    assert!(blocks_44k > 0);
    assert!(blocks_88k >= blocks_44k * 2 - 2 && blocks_88k <= blocks_44k * 2 + 2);

    let Ok(cue_bank_44k) = Bank::load("retro", 44_100) else {
        std::process::abort();
    };
    let mut ref_cue = Mixer::new(44_100, cue_bank_44k);
    let mut cue_opts = opts;
    cue_opts.game.enabled = true;
    assert!(ref_cue.configure(&cue_opts).is_ok());
    assert!(ref_cue.play(SoundCue::CardPick).is_ok());
    let cue_44k = sound_len_in_blocks(&mut ref_cue, 200);

    let updated = AudioSettings {
        style: "retro".to_owned(),
        audio: cue_opts,
    };
    audio.configure(&updated);
    audio.play(SoundCue::CardPick);
    let cue_88k = second.with_mixer(|mixer| sound_len_in_blocks(mixer, 400));
    assert!(cue_44k > 0);
    assert!(cue_88k >= cue_44k * 2 - 2 && cue_88k <= cue_44k * 2 + 2);

    audio.set_in_game(true);
    let mut resumed_music = [0.0f32; BLOCK_FRAMES * 8];
    second.fill(&mut resumed_music);
    assert!(resumed_music.iter().any(|sample| sample.abs() > 1e-6));
}

#[cfg(feature = "audio")]
#[test]
fn app_tick_reopens_device_and_settings_reflect_every_state() {
    let script = FakeScript::default();
    script.push(Ok(44_100));
    let mut app = app_with(audio::with_opener(script.opener(), 7));

    for _ in 0..3 {
        press(&mut app, KeyCode::Down);
    }
    press(&mut app, KeyCode::Enter);
    for _ in 0..3 {
        press(&mut app, KeyCode::Tab);
    }
    press(&mut app, KeyCode::Down);
    assert_eq!(app.settings().sound_style, "default");

    press(&mut app, KeyCode::Right);
    assert_eq!(app.settings().sound_style, "retro");

    let t0 = Instant::now();
    script.handle(0).fail();
    script.push(Err(OutputError::NoDevice));
    app.handle(Input::Tick, t0);
    assert_eq!(script.attempts(), 2);

    press(&mut app, KeyCode::Right);
    assert_eq!(app.settings().sound_style, "retro");

    app.handle(Input::Tick, t0 + Duration::from_secs(1));
    assert_eq!(script.attempts(), 2);
    press(&mut app, KeyCode::Right);
    assert_eq!(app.settings().sound_style, "retro");

    script.push(Ok(48_000));
    app.handle(Input::Tick, t0 + Duration::from_secs(2));
    assert_eq!(script.attempts(), 3);

    press(&mut app, KeyCode::Right);
    assert_eq!(app.settings().sound_style, "default");
}
