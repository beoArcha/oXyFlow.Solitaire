//! Sound at the application boundary. A session without sound, or with a device that fails to open, is
//! still a working game; the sound options report themselves as unavailable.

use std::time::Instant;

use oxysol::audio::{self, style_list};
use oxysol_tui::Settings;
use oxysol_tui::app::DisplayDeps;
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use oxysol_tui::storage::memory::MemoryStorage;
use oxysol_tui::theme::UserTheme;
use oxysol_tui::{App, Audio, AudioStatus, Deps, Input, NullClipboard, NullSolver, Zone};

const LOCAL: TerminalCaps = TerminalCaps {
    color: ColorDepth::TrueColor,
    unicode: true,
    remote: false,
};
const REMOTE: TerminalCaps = TerminalCaps {
    remote: true,
    ..LOCAL
};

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
        sound_styles: style_list(),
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
    press(app, KeyCode::Left);
    press(app, KeyCode::Enter);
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
mod device_tests {
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::{Duration, Instant};

    use oxysol::audio::{self, assets, to_runner_settings};
    use oxysol_audio::player::device::{
        AudioOpener, AudioStream, ErrorCallback, RenderCallback, StreamOpError,
    };
    use oxysol_audio::player::shared::NoticeKind;
    use oxysol_audio::{Command, Engine, Library, PlayerError};
    use oxysol_tui::audio::{
        AudioChannel, AudioOptions, ChannelSettings, MusicGenre, MusicGenres, MusicPlace,
    };
    use oxysol_tui::crossterm::event::KeyCode;
    use oxysol_tui::{AudioSettings, AudioStatus, CelebrationId, Input, SoundCue};

    use super::{LOCAL, app_with, play_menu_and_quit, press};

    const BLOCK_FRAMES: usize = 512;

    fn settings() -> AudioSettings {
        AudioSettings {
            style: "default".to_owned(),
            audio: AudioOptions::default(),
        }
    }

    #[derive(Clone)]
    struct FakeHandle {
        render: Arc<Mutex<RenderCallback>>,
        on_error: Arc<ErrorCallback>,
        dropped: Arc<AtomicBool>,
    }

    impl FakeHandle {
        fn fill(&self, out: &mut [f32]) {
            (self.render.lock().unwrap_or_else(PoisonError::into_inner))(out);
        }
        fn pull(&self, samples: usize) -> Vec<f32> {
            let mut out = vec![0.0_f32; samples];
            self.fill(&mut out);
            out
        }
        fn fail(&self) {
            (self.on_error)(NoticeKind::DeviceNotAvailable, Some("device lost"));
        }
        fn is_dropped(&self) -> bool {
            self.dropped.load(Ordering::Relaxed)
        }
    }

    struct FakeStream {
        dropped: Arc<AtomicBool>,
        started: Arc<AtomicUsize>,
    }
    impl Drop for FakeStream {
        fn drop(&mut self) {
            self.dropped.store(true, Ordering::Relaxed);
        }
    }
    impl AudioStream for FakeStream {
        fn play(&self) -> Result<(), StreamOpError> {
            self.started.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
        fn pause(&self) -> Result<(), StreamOpError> {
            Ok(())
        }
    }

    #[derive(Clone, Default)]
    struct FakeScript {
        results: Arc<Mutex<VecDeque<Result<u32, ()>>>>,
        attempts: Arc<AtomicUsize>,
        failed: Arc<AtomicUsize>,
        started: Arc<AtomicUsize>,
        handles: Arc<Mutex<Vec<FakeHandle>>>,
    }

    impl FakeScript {
        fn opener(&self) -> ScriptOpener {
            ScriptOpener(self.clone())
        }
        fn push_ok(&self, rate: u32) {
            self.results
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push_back(Ok(rate));
        }
        fn push_err(&self) {
            self.results
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push_back(Err(()));
        }
        fn attempts(&self) -> usize {
            self.attempts.load(Ordering::Relaxed)
        }
        fn failed(&self) -> usize {
            self.failed.load(Ordering::Relaxed)
        }
        fn started(&self) -> usize {
            self.started.load(Ordering::Relaxed)
        }
        fn handle(&self, i: usize) -> FakeHandle {
            self.handles.lock().unwrap_or_else(PoisonError::into_inner)[i].clone()
        }
    }

    struct ScriptOpener(FakeScript);
    impl AudioOpener for ScriptOpener {
        type Stream = FakeStream;
        fn open(
            &mut self,
            prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
            on_error: ErrorCallback,
        ) -> Result<(u32, Self::Stream), PlayerError> {
            self.0.attempts.fetch_add(1, Ordering::Relaxed);
            let next = self
                .0
                .results
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .pop_front()
                .unwrap_or(Err(()));
            let Ok(rate) = next else {
                self.0.failed.fetch_add(1, Ordering::Relaxed);
                return Err(PlayerError::NoDevice);
            };
            let render = prepare(rate)?;
            let dropped = Arc::new(AtomicBool::new(false));
            self.0
                .handles
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(FakeHandle {
                    render: Arc::new(Mutex::new(render)),
                    on_error: Arc::new(on_error),
                    dropped: Arc::clone(&dropped),
                });
            let started = Arc::clone(&self.0.started);
            Ok((rate, FakeStream { dropped, started }))
        }
    }

    /// The worker sends its result after the opener returns, so the interface keeps ticking until
    /// `done`: a collected output has been started, and a failed open is collected by a later tick.
    fn tick_until(done: impl Fn() -> bool, tick: &mut dyn FnMut()) {
        let deadline = Instant::now() + Duration::from_secs(2);
        while !done() && Instant::now() < deadline {
            tick();
            std::thread::yield_now();
        }
        assert!(done(), "reopen timed out");
    }

    fn active_blocks(mut pull: impl FnMut(&mut [f32]), max: usize) -> usize {
        let mut block = [0.0_f32; BLOCK_FRAMES];
        let mut last = 0;
        for idx in 1..=max {
            pull(&mut block);
            if block.iter().any(|s| s.abs() > 1e-6) {
                last = idx;
            }
        }
        last
    }

    #[test]
    fn a_failing_device_runs_without_sound() {
        let script = FakeScript::default();
        script.push_err();
        let audio = audio::with_opener(script.opener(), 0);
        assert_eq!(audio.status(), AudioStatus::NoDevice);
        assert!(!audio.available());
        let mut app = app_with(audio);
        play_menu_and_quit(&mut app);
    }

    #[test]
    fn a_failing_device_accepts_settings_and_cues() {
        let script = FakeScript::default();
        script.push_err();
        let mut audio = audio::with_opener(script.opener(), 0);
        audio.configure(&settings());
        audio.play(SoundCue::CardPick);
        audio.stop(AudioChannel::Win);
        assert!(!audio.available());
    }

    #[test]
    #[ignore = "plays the default sound style on the default sound device; run by hand with --ignored"]
    fn the_default_style_plays_on_the_default_device() {
        let mut audio = audio::create(&LOCAL);
        audio.configure(&settings());
        assert!(audio.available());
        audio.play(SoundCue::CardPick);
        std::thread::sleep(Duration::from_millis(800));
        audio.play(SoundCue::Celebration(CelebrationId::DrumRoll1));
        std::thread::sleep(Duration::from_millis(2_000));
        assert!(audio.available());
    }

    #[test]
    fn fatal_loss_drops_stream_throttles_reopen_to_two_seconds_and_recovers() {
        let script = FakeScript::default();
        script.push_ok(44_100);
        let mut audio = audio::with_opener(script.opener(), 11);
        let mut opts = settings();
        opts.audio.music.enabled = true;
        opts.audio.music_place = MusicPlace::Everywhere;
        audio.set_in_game(true);
        audio.configure(&opts);
        assert_eq!(audio.status(), AudioStatus::Ready);
        let first = script.handle(0);
        let first_samples = first.pull(22_050);
        assert!(first_samples.iter().any(|s| s.abs() > 1e-4));

        let t0 = Instant::now();
        first.fail();
        assert_eq!(audio.status(), AudioStatus::NoDevice);
        script.push_err();
        audio.tick(t0);
        tick_until(|| script.failed() == 1, &mut || audio.tick(t0));
        assert!(first.is_dropped());
        assert_eq!(script.attempts(), 2);

        audio.tick(t0 + Duration::from_millis(1_999));
        assert_eq!(script.attempts(), 2);

        script.push_ok(44_100);
        let t1 = t0 + Duration::from_millis(2_000);
        audio.tick(t1);
        tick_until(|| script.started() == 2, &mut || audio.tick(t1));
        assert_eq!(audio.status(), AudioStatus::Ready);
        let second_samples = script.handle(1).pull(22_050);
        assert!(second_samples.iter().any(|s| s.abs() > 1e-4));
        assert_ne!(second_samples, first_samples);
    }

    #[test]
    fn reopening_at_a_new_sample_rate_reloads_assets_and_preserves_settings_and_state() {
        let script = FakeScript::default();
        script.push_ok(44_100);
        let mut audio = audio::with_opener(script.opener(), 77);
        let mut genres = MusicGenres::NONE;
        genres.set(MusicGenre::Electro, true);
        let mut opts = AudioOptions {
            master: 75,
            genres,
            music_place: MusicPlace::InGameOnly,
            ..AudioOptions::default()
        };
        opts.music = ChannelSettings {
            enabled: true,
            level: 80,
        };
        opts.game = ChannelSettings {
            enabled: false,
            level: 40,
        };
        opts.win = ChannelSettings {
            enabled: true,
            level: 90,
        };
        opts.menu = ChannelSettings {
            enabled: false,
            level: 20,
        };
        let chosen = AudioSettings {
            style: "retro".to_owned(),
            audio: opts,
        };

        audio.set_in_game(true);
        audio.configure(&chosen);
        assert!(script.handle(0).pull(4_096).iter().any(|s| s.abs() > 1e-6));

        script.handle(0).fail();
        script.push_ok(88_200);
        let now = Instant::now();
        audio.tick(now);
        tick_until(|| script.started() == 2, &mut || audio.tick(now));
        assert_eq!(audio.status(), AudioStatus::Ready);
        let second = script.handle(1);
        assert!(second.pull(BLOCK_FRAMES).iter().any(|s| s.abs() > 1e-6));

        audio.set_in_game(false);
        drop(second.pull(88_200));
        assert!(second.pull(BLOCK_FRAMES * 4).iter().all(|s| *s == 0.0));
        audio.play(SoundCue::CardPick);
        assert!(second.pull(BLOCK_FRAMES * 4).iter().all(|s| *s == 0.0));

        let lib_44k = Arc::new(
            Library::load(assets::embedded(), 44_100).expect("embedded 44.1k library loads"),
        );
        let mut ref_win = Engine::new(Arc::clone(&lib_44k), 0);
        ref_win.apply(Command::Configure(
            lib_44k.mix(&to_runner_settings(&chosen)),
        ));
        ref_win.apply(Command::Play(
            lib_44k.sound("drum_roll_1").expect("drum_roll_1 resolves"),
        ));
        let blocks_44k = active_blocks(|out| ref_win.fill(out), 1_300);
        audio.play(SoundCue::Celebration(CelebrationId::DrumRoll1));
        let blocks_88k = active_blocks(|out| second.fill(out), 2_600);
        assert!(blocks_44k > 0 && (blocks_44k * 2 - 2..=blocks_44k * 2 + 2).contains(&blocks_88k));

        let mut cue_opts = opts;
        cue_opts.game.enabled = true;
        let updated = AudioSettings {
            style: "retro".to_owned(),
            audio: cue_opts,
        };
        let mut ref_cue = Engine::new(Arc::clone(&lib_44k), 0);
        ref_cue.apply(Command::Configure(
            lib_44k.mix(&to_runner_settings(&updated)),
        ));
        ref_cue.apply(Command::Play(
            lib_44k.sound("card_pick").expect("card_pick resolves"),
        ));
        let cue_44k = active_blocks(|out| ref_cue.fill(out), 200);
        audio.configure(&updated);
        audio.play(SoundCue::CardPick);
        let cue_88k = active_blocks(|out| second.fill(out), 400);
        assert!(cue_44k > 0 && (cue_44k * 2 - 2..=cue_44k * 2 + 2).contains(&cue_88k));

        audio.set_in_game(true);
        assert!(second.pull(BLOCK_FRAMES * 8).iter().any(|s| s.abs() > 1e-6));
    }

    #[test]
    fn app_tick_reopens_device_and_settings_reflect_every_state() {
        let script = FakeScript::default();
        script.push_ok(44_100);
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
        script.push_err();
        app.handle(Input::Tick, t0);
        tick_until(|| script.failed() == 1, &mut || {
            app.handle(Input::Tick, t0);
        });
        assert_eq!(script.attempts(), 2);
        press(&mut app, KeyCode::Right);
        assert_eq!(app.settings().sound_style, "retro");

        app.handle(Input::Tick, t0 + Duration::from_secs(1));
        assert_eq!(script.attempts(), 2);
        press(&mut app, KeyCode::Right);
        assert_eq!(app.settings().sound_style, "retro");

        script.push_ok(48_000);
        let t2 = t0 + Duration::from_secs(2);
        app.handle(Input::Tick, t2);
        tick_until(|| script.started() == 2, &mut || {
            app.handle(Input::Tick, t2);
        });
        assert_eq!(script.attempts(), 3);
        press(&mut app, KeyCode::Right);
        assert_eq!(app.settings().sound_style, "default");
    }
}
