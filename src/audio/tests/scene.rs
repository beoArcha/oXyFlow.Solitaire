use super::*;

#[test]
fn electro_switch_controls_the_electro_piece() {
    let lib = Arc::new(Library::load(assets::embedded(), RATE).expect("embedded assets load"));

    let mut only_electro = AudioOptions {
        master: 100,
        genres: MusicGenres {
            electro: true,
            ..MusicGenres::NONE
        },
        ..AudioOptions::default()
    };
    only_electro.game_music.enabled = true;
    let mut electro_eng = configured_engine(&lib, "default", only_electro, 1);
    electro_eng.apply(Command::Scene(lib.tag("in-game")));
    let electro_piece = electro_eng.current_music().expect("an electro piece plays");
    assert!(lib.music_with_tag("electro").contains(&electro_piece));

    let mut only_calm = only_electro;
    only_calm.genres = MusicGenres {
        calm: true,
        ..MusicGenres::NONE
    };
    let mut calm_eng = configured_engine(&lib, "default", only_calm, 1);
    calm_eng.apply(Command::Scene(lib.tag("in-game")));
    let calm_piece = calm_eng.current_music().expect("a calm piece plays");
    assert!(lib.music_with_tag("calm").contains(&calm_piece));
}

#[cfg(feature = "audio")]
pub(super) mod runner_scene_tests {
    use std::collections::BTreeSet;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, PoisonError};

    use oxysol_audio::player::device::{
        AudioOpener, AudioStream, ErrorCallback, RenderCallback, StreamOpError,
    };
    use oxysol_audio::{Assets, FileAsset, PlayerError, StyleAsset};
    use oxysol_tui::settings::CelebrationFamilies;

    use super::*;

    pub(in crate::audio::tests) struct DummyStream;
    impl AudioStream for DummyStream {
        fn play(&self) -> Result<(), StreamOpError> {
            Ok(())
        }
        fn pause(&self) -> Result<(), StreamOpError> {
            Ok(())
        }
    }

    pub(in crate::audio::tests) struct CaptureOpener {
        pub(in crate::audio::tests) render: Arc<Mutex<Option<RenderCallback>>>,
    }

    impl AudioOpener for CaptureOpener {
        type Stream = DummyStream;
        fn open(
            &mut self,
            prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
            _on_error: ErrorCallback,
        ) -> Result<(u32, Self::Stream), PlayerError> {
            let cb = prepare(RATE)?;
            *self.render.lock().unwrap_or_else(PoisonError::into_inner) = Some(cb);
            Ok((RATE, DummyStream))
        }
    }

    pub(in crate::audio::tests) fn pull(
        slot: &Arc<Mutex<Option<RenderCallback>>>,
        samples: usize,
    ) -> Vec<f32> {
        let mut out = vec![0.0_f32; samples];
        if let Some(cb) = slot.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
            cb(&mut out);
        }
        out
    }

    const DEFAULT_TOML: &str = include_str!("../../../assets/audio/default/style.toml");
    const CALM_MID: &[u8] = include_bytes!("../../../assets/audio/music/calm_001.mid");
    const STYLES: [StyleAsset<'static>; 1] = [StyleAsset {
        id: "default",
        toml: DEFAULT_TOML,
    }];

    #[test]
    fn without_main_menu_piece_everywhere_plays_in_game_uninterrupted_between_menu_and_board() {
        const NO_MENU_MANIFEST: &str = concat!(
            "version = 1\n",
            "[[sound]]\nid = \"game_1\"\nkind = \"music\"\ntitle = \"G\"\ntags = [\"in-game\", \"calm\"]\nfile = \"music/calm_001.mid\"\n",
        );
        const FILES: [FileAsset<'static>; 1] = [FileAsset {
            path: "music/calm_001.mid",
            bytes: CALM_MID,
        }];
        const ASSETS: Assets<'static> = Assets {
            manifest: NO_MENU_MANIFEST,
            styles: &STYLES,
            files: &FILES,
        };

        let slot = Arc::new(Mutex::new(None));
        let mut runner = RunnerAudio::new(
            Player::start_with(
                CaptureOpener {
                    render: Arc::clone(&slot),
                },
                Box::new(|rate| Library::load(&ASSETS, rate)),
                7,
            ),
            0,
        );
        let mut opts = settings();
        opts.audio.master = 100;
        opts.audio.game_music.enabled = true;
        opts.audio.menu_music.enabled = true;
        runner.configure(&opts);
        let first = pull(&slot, SECOND / 2);
        assert!(peak(&first) > 1e-4);

        runner.set_in_game(true);
        let second = pull(&slot, SECOND / 2);
        runner.set_in_game(false);
        let third = pull(&slot, SECOND / 2);

        let lib = Arc::new(Library::load(&ASSETS, RATE).expect("custom assets"));
        let mut ref_eng = configured_engine(&lib, "default", opts.audio, 7);
        ref_eng.apply(Command::Scene(lib.tag("in-game")));
        let ref_first = render_engine(&mut ref_eng, SECOND / 2);
        let ref_second = render_engine(&mut ref_eng, SECOND / 2);
        let ref_third = render_engine(&mut ref_eng, SECOND / 2);

        assert_eq!(first, ref_first);
        assert_eq!(second, ref_second);
        assert_eq!(third, ref_third);
    }

    #[test]
    fn with_main_menu_piece_outside_board_uses_main_menu_tag_and_board_uses_in_game() {
        const MENU_MANIFEST: &str = concat!(
            "version = 1\n",
            "[[sound]]\nid = \"game_1\"\nkind = \"music\"\ntitle = \"G\"\ntags = [\"in-game\", \"calm\"]\nfile = \"music/calm_001.mid\"\n",
            "[[sound]]\nid = \"menu_001\"\nkind = \"music\"\ntitle = \"M\"\ntags = [\"main-menu\"]\nfile = \"music/menu_001.mid\"\n",
        );
        const MENU_MID: &[u8] = include_bytes!("../../../assets/audio/music/menu_001.mid");
        const FILES: [FileAsset<'static>; 2] = [
            FileAsset {
                path: "music/calm_001.mid",
                bytes: CALM_MID,
            },
            FileAsset {
                path: "music/menu_001.mid",
                bytes: MENU_MID,
            },
        ];
        const ASSETS: Assets<'static> = Assets {
            manifest: MENU_MANIFEST,
            styles: &STYLES,
            files: &FILES,
        };

        let slot = Arc::new(Mutex::new(None));
        let mut runner = RunnerAudio::new(
            Player::start_with(
                CaptureOpener {
                    render: Arc::clone(&slot),
                },
                Box::new(|rate| Library::load(&ASSETS, rate)),
                1,
            ),
            0,
        );
        let mut opts = settings();
        opts.audio.master = 100;
        opts.audio.game_music.enabled = true;
        opts.audio.menu_music.enabled = true;
        runner.configure(&opts);

        let lib = Arc::new(Library::load(&ASSETS, RATE).expect("custom assets"));
        let mut ref_eng = configured_engine(&lib, "default", opts.audio, 1);
        ref_eng.apply(Command::Scene(lib.tag("main-menu")));
        let expected_menu = render_engine(&mut ref_eng, SECOND / 4);
        assert_eq!(pull(&slot, SECOND / 4), expected_menu);

        runner.set_in_game(true);
        ref_eng.apply(Command::Scene(lib.tag("in-game")));
        let expected_game = render_engine(&mut ref_eng, SECOND / 4);
        let board_audio = pull(&slot, SECOND / 4);
        assert_eq!(board_audio, expected_game);
        assert_ne!(board_audio, expected_menu);

        runner.set_in_game(false);
        opts.audio.menu_music.enabled = false;
        runner.configure(&opts);
        drop(pull(&slot, SECOND / 4));
        assert!(pull(&slot, SECOND / 4).iter().all(|s| *s == 0.0));
    }

    #[test]
    fn a_sample_interrupts_the_music_and_follows_the_levels_without_a_restart() {
        let slot = Arc::new(Mutex::new(None));
        let player = Player::start_with(
            CaptureOpener {
                render: Arc::clone(&slot),
            },
            loader(),
            7,
        );
        let mut runner = RunnerAudio::new(player, 0);
        let mut opts = settings();
        opts.audio.master = 100;
        opts.audio.menu_music.enabled = true;
        runner.configure(&opts);
        assert!(peak(&pull(&slot, 2 * SECOND)) > 1e-4);
        assert!(!runner.sample_playing());

        opts.audio.effects.enabled = false;
        runner.configure(&opts);
        runner.start_sample(SoundSample::Win(CelebrationFamilies::CLASSIC));
        assert!(runner.sample_playing());
        pull(&slot, SECOND);
        opts.audio.win_music.level = 0;
        runner.configure(&opts);
        runner.play(SoundCue::MenuStep(AudioChannel::WinMusic));
        pull(&slot, SECOND / 10);
        assert!(runner.sample_playing());
        assert_eq!(peak(&pull(&slot, SECOND)), 0.0);

        runner.stop_sample();
        assert!(!runner.sample_playing());
        assert!(peak(&pull(&slot, 2 * SECOND)) > 1e-4);

        runner.start_sample(SoundSample::Win(CelebrationFamilies::CLASSIC));
        pull(&slot, SECOND);
        assert!(runner.sample_playing());
        runner.stop_sample();
        assert!(!runner.sample_playing());
    }

    #[test]
    fn the_runner_lists_every_piece_and_names_the_piece_of_the_sample() {
        let slot = Arc::new(Mutex::new(None));
        let player = Player::start_with(
            CaptureOpener {
                render: Arc::clone(&slot),
            },
            loader(),
            3,
        );
        let mut runner = RunnerAudio::new(player, 0);
        let mut opts = settings();
        opts.audio.master = 100;
        runner.configure(&opts);
        assert!(!runner.pieces().is_empty());
        assert!(
            runner
                .pieces()
                .iter()
                .all(|piece| !piece.title.trim().is_empty() && !piece.length.is_zero())
        );
        assert_eq!(runner.playing_piece(), None);

        runner.start_sample(SoundSample::Music(MusicGenres::ALL));
        assert!(runner.sample_playing());
        let Some(id) = runner.playing_piece().map(str::to_owned) else {
            panic!("the music sample names a piece");
        };
        assert!(
            runner
                .pieces()
                .iter()
                .any(|piece| piece.id == id && piece.tags.iter().any(|tag| tag == "music")),
            "music sample named {id}"
        );
        runner.stop_sample();
        assert!(!runner.sample_playing());
        assert_eq!(runner.playing_piece(), None);

        runner.start_sample(SoundSample::Win(CelebrationFamilies::CLASSIC));
        assert!(runner.sample_playing());
        let Some(id) = runner.playing_piece().map(str::to_owned) else {
            panic!("the win sample names a piece");
        };
        assert!(
            runner
                .pieces()
                .iter()
                .any(|piece| piece.id == id && piece.tags.iter().any(|tag| tag == "win")),
            "win sample named {id}"
        );
        runner.stop_sample();

        runner.start_sample(SoundSample::Overall);
        assert!(runner.sample_playing());
        assert_eq!(runner.playing_piece(), None, "Overall names no piece");
    }

    #[test]
    fn switching_between_two_genre_rows_plays_every_piece_of_both() {
        let slot = Arc::new(Mutex::new(None));
        let player = Player::start_with(
            CaptureOpener {
                render: Arc::clone(&slot),
            },
            loader(),
            3,
        );
        let mut runner = RunnerAudio::new(player, 0);
        let mut opts = settings();
        opts.audio.master = 100;
        runner.configure(&opts);
        let genres = [MusicGenre::Jazz, MusicGenre::Pop];
        let expected: [BTreeSet<String>; 2] = genres.map(|genre| {
            runner
                .pieces()
                .iter()
                .filter(|piece| piece.tags.iter().any(|tag| tag == genre.id()))
                .map(|piece| piece.id.clone())
                .collect()
        });
        let steps = genres.len() * expected.iter().map(BTreeSet::len).max().unwrap_or(0);
        let mut heard: [BTreeSet<String>; 2] = [BTreeSet::new(), BTreeSet::new()];
        for step in 0..steps {
            let index = step % genres.len();
            let sample = SoundSample::Genre(genres[index]);
            runner.start_sample(sample);
            let Some(id) = runner.playing_piece().map(str::to_owned) else {
                panic!("{sample:?} names a piece");
            };
            heard[index].insert(id);
        }
        for (index, genre) in genres.into_iter().enumerate() {
            assert!(!expected[index].is_empty());
            assert_eq!(heard[index], expected[index], "{genre:?}");
        }
    }

    struct FailOnceOpener {
        attempts: Arc<AtomicUsize>,
        render: Arc<Mutex<Option<RenderCallback>>>,
    }

    impl AudioOpener for FailOnceOpener {
        type Stream = DummyStream;
        fn open(
            &mut self,
            prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
            _on_error: ErrorCallback,
        ) -> Result<(u32, Self::Stream), PlayerError> {
            if self.attempts.fetch_add(1, Ordering::Relaxed) == 0 {
                return Err(PlayerError::NoDevice);
            }
            let cb = prepare(RATE)?;
            *self.render.lock().unwrap_or_else(PoisonError::into_inner) = Some(cb);
            Ok((RATE, DummyStream))
        }
    }

    #[test]
    fn pieces_are_kept_across_ticks_until_the_library_changes_and_appear_when_it_loads() {
        let slot = Arc::new(Mutex::new(None));
        let player = Player::start_with(
            CaptureOpener {
                render: Arc::clone(&slot),
            },
            loader(),
            3,
        );
        let mut runner = RunnerAudio::new(player, 0);
        let expected = runner.pieces().to_vec();
        let pointer = runner.pieces().as_ptr();
        assert!(!expected.is_empty());
        for _ in 0..50 {
            runner.tick(std::time::Instant::now());
        }
        assert_eq!(runner.pieces(), expected.as_slice());
        assert_eq!(runner.pieces().as_ptr(), pointer, "the list was rebuilt");

        let attempts = Arc::new(AtomicUsize::new(0));
        let delayed_slot = Arc::new(Mutex::new(None));
        let player = Player::start_with(
            FailOnceOpener {
                attempts: Arc::clone(&attempts),
                render: Arc::clone(&delayed_slot),
            },
            loader(),
            3,
        );
        let mut runner = RunnerAudio::new(player, 0);
        assert!(runner.pieces().is_empty());
        for _ in 0..5000 {
            runner.tick(std::time::Instant::now());
            if !runner.pieces().is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(attempts.load(Ordering::Relaxed) >= 2);
        assert!(!runner.pieces().is_empty());
        assert!(
            runner
                .pieces()
                .iter()
                .all(|piece| !piece.title.trim().is_empty() && !piece.length.is_zero())
        );
    }
}
