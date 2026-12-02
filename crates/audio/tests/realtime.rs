//! Proves `Engine::apply` and `Engine::fill` neither allocate nor free on the audio thread.

#[path = "support/counting_alloc.rs"]
mod counting_alloc;

use std::collections::BTreeMap;
use std::sync::Arc;

use counting_alloc::{CountingAllocator, measure};
use oxysol_audio::{
    Assets, Command, Engine, FileAsset, Library, LibraryError, Rule, Settings, StyleAsset,
};
use oxysol_music::{Hit, Role};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

const BLOCK_FRAMES: usize = 512;
const RATE: u32 = 44_100;
const LEAD_PROGRAM: u8 = 73;
const TICKS_PER_QUARTER: u16 = 480;

fn note_midi(pitch: u8, ticks: u32) -> Vec<u8> {
    let mut track = Vec::new();
    track.extend_from_slice(&[0x00, 0xC0, LEAD_PROGRAM]);
    track.extend_from_slice(&[0x00, 0x90, pitch, 100]);
    push_vlq(&mut track, ticks);
    track.extend_from_slice(&[0x80, pitch, 0x00]);
    track.extend_from_slice(&[0x00, 0xFF, 0x2F, 0x00]);

    let mut out = Vec::new();
    out.extend_from_slice(b"MThd");
    out.extend_from_slice(&6u32.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&TICKS_PER_QUARTER.to_be_bytes());
    out.extend_from_slice(b"MTrk");
    out.extend_from_slice(&(track.len() as u32).to_be_bytes());
    out.extend_from_slice(&track);
    out
}

fn push_vlq(out: &mut Vec<u8>, mut value: u32) {
    let mut buf = [0u8; 4];
    let mut count = 0;
    loop {
        buf[count] = (value & 0x7F) as u8;
        count += 1;
        value >>= 7;
        if value == 0 {
            break;
        }
    }
    for i in (0..count).rev() {
        let mut byte = buf[i];
        if i > 0 {
            byte |= 0x80;
        }
        out.push(byte);
    }
}

fn style_toml(waveform: &str) -> String {
    let mut out = String::new();
    for role in Role::PITCHED {
        out.push_str(&format!(
            "[role.{}]\nwaveform = \"{waveform}\"\nattack = 0.005\ndecay = 0.0\nsustain = 1.0\nrelease = 0.02\ngain = 0.3\n\n",
            role.name()
        ));
    }
    for hit in Hit::ALL {
        out.push_str(&format!(
            "[hit.{}]\nwaveform = \"noise\"\nattack = 0.001\ndecay = 0.05\nsustain = 0.0\nrelease = 0.02\ngain = 0.3\n\n",
            hit.name()
        ));
    }
    out
}

fn build_raw_test_library() -> Result<Library, LibraryError> {
    let default_toml = style_toml("sine");
    let retro_toml = style_toml("square");
    let jazz = note_midi(48, 240);
    let calm = note_midi(55, 240);
    let win = note_midi(72, 240);
    let pick_a = note_midi(76, 120);
    let pick_b = note_midi(79, 120);

    let manifest = concat!(
        "version = 1\n",
        "[[sound]]\nid = \"jazz_1\"\nkind = \"music\"\ntitle = \"J\"\ntags = [\"in-game\", \"jazz\"]\nfile = \"music/jazz.mid\"\n",
        "[[sound]]\nid = \"calm_1\"\nkind = \"music\"\ntitle = \"C\"\ntags = [\"in-game\", \"calm\"]\nfile = \"music/calm.mid\"\n",
        "[[sound]]\nid = \"win_1\"\nkind = \"win\"\ntitle = \"W\"\ntags = [\"drums\"]\nfile = \"win/win.mid\"\n",
        "[[sound]]\nid = \"pick\"\nstyle = \"default\"\nkind = \"effect\"\ntitle = \"P\"\ntags = [\"board\", \"move\"]\nfile = \"default/pick.mid\"\n",
        "[[sound]]\nid = \"pick\"\nstyle = \"retro\"\nkind = \"effect\"\ntitle = \"P\"\ntags = [\"board\", \"move\"]\nfile = \"retro/pick.mid\"\n",
    );
    let styles = [
        StyleAsset {
            id: "default",
            toml: &default_toml,
        },
        StyleAsset {
            id: "retro",
            toml: &retro_toml,
        },
    ];
    let files = [
        FileAsset {
            path: "music/jazz.mid",
            bytes: &jazz,
        },
        FileAsset {
            path: "music/calm.mid",
            bytes: &calm,
        },
        FileAsset {
            path: "win/win.mid",
            bytes: &win,
        },
        FileAsset {
            path: "default/pick.mid",
            bytes: &pick_a,
        },
        FileAsset {
            path: "retro/pick.mid",
            bytes: &pick_b,
        },
    ];
    Library::load(
        &Assets {
            manifest,
            styles: &styles,
            files: &files,
        },
        RATE,
    )
}

fn build_test_library() -> Result<Arc<Library>, LibraryError> {
    build_raw_test_library().map(Arc::new)
}

#[test]
fn apply_and_fill_do_not_allocate_or_free_across_transitions() {
    let (ctrl_allocs, ctrl_deallocs) = measure(|| {
        let mut vec = Vec::with_capacity(16);
        vec.push(1u8);
        drop(vec);
    });
    assert_eq!(ctrl_allocs, 1, "control must count one allocation");
    assert_eq!(ctrl_deallocs, 1, "control must count one free");

    let lib = build_test_library().expect("library loads");
    let in_game = lib.tag("in-game").unwrap();
    let board = lib.tag("board").unwrap();
    let win_tag = lib.tag("win").unwrap();
    let music_tag = lib.tag("music").unwrap();
    let win_key = lib.sound("win_1").unwrap();
    let pick_key = lib.sound("pick").unwrap();

    let default_mix = lib.mix(&Settings::default());
    let retro_mix = lib.mix(&Settings {
        style: "retro".to_owned(),
        master: 100,
        fades_on_win: true,
        rules: BTreeMap::new(),
    });
    let mut only_calm_rules = BTreeMap::new();
    only_calm_rules.insert(
        "jazz".to_owned(),
        Rule {
            on: false,
            level: 100,
        },
    );
    let calm_mix = lib.mix(&Settings {
        style: "retro".to_owned(),
        master: 100,
        fades_on_win: true,
        rules: only_calm_rules,
    });
    let unknown_mix = lib.mix(&Settings {
        style: "missing".to_owned(),
        master: 100,
        fades_on_win: true,
        rules: BTreeMap::new(),
    });

    let mut engine = Engine::new(Arc::clone(&lib), 42);
    let mut block = [0.0f32; BLOCK_FRAMES];

    let (allocs, deallocs) = measure(|| {
        let _ = engine.is_silent();
        let _ = engine.playlist_state();
        engine.apply(Command::Configure(default_mix));
        engine.apply(Command::Scene(Some(in_game)));
        for _ in 0..80 {
            engine.fill(&mut block);
        }

        engine.apply(Command::Play(win_key));
        for i in 0..25 {
            engine.apply(Command::Play(pick_key));
            if i == 10 {
                engine.apply(Command::Configure(retro_mix));
            }
            engine.fill(&mut block);
        }

        engine.apply(Command::Stop(win_tag));
        for _ in 0..20 {
            engine.fill(&mut block);
        }

        engine.apply(Command::Play(win_key));
        while engine.is_win_playing() {
            engine.fill(&mut block);
        }
        for _ in 0..20 {
            engine.fill(&mut block);
        }

        engine.apply(Command::Stop(music_tag));
        engine.fill(&mut block);

        engine.apply(Command::Configure(calm_mix));
        engine.apply(Command::Scene(None));
        engine.apply(Command::Scene(Some(in_game)));
        for _ in 0..10 {
            engine.fill(&mut block);
        }

        engine.apply(Command::Configure(unknown_mix));
        engine.fill(&mut block);
        engine.apply(Command::Configure(default_mix));
        engine.apply(Command::Stop(board));
        engine.apply(Command::Scene(None));
        engine.fill(&mut block);
    });

    assert_eq!(allocs, 0, "Engine::apply/fill allocated {allocs} times");
    assert_eq!(deallocs, 0, "Engine::apply/fill freed {deallocs} times");
}

#[cfg(feature = "device")]
#[test]
fn player_callback_does_not_allocate_or_free_including_overflow() {
    use oxysol_audio::player::device::{
        AudioOpener, AudioStream, ErrorCallback, RenderCallback, StreamOpError,
    };
    use oxysol_audio::{Loader, Player, PlayerError};
    use std::sync::{Mutex, PoisonError};

    struct TestStream;
    impl AudioStream for TestStream {
        fn play(&self) -> Result<(), StreamOpError> {
            Ok(())
        }
        fn pause(&self) -> Result<(), StreamOpError> {
            Ok(())
        }
    }

    struct TestOpener {
        slot: Arc<Mutex<Option<RenderCallback>>>,
    }
    impl AudioOpener for TestOpener {
        type Stream = TestStream;
        fn open(
            &mut self,
            prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
            _on_error: ErrorCallback,
        ) -> Result<(u32, Self::Stream), PlayerError> {
            let cb = prepare(RATE)?;
            *self.slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(cb);
            Ok((RATE, TestStream))
        }
    }

    let cb_slot: Arc<Mutex<Option<RenderCallback>>> = Arc::new(Mutex::new(None));
    let loader: Loader = Box::new(|_rate| build_raw_test_library());
    let mut player = Player::start_with(
        TestOpener {
            slot: Arc::clone(&cb_slot),
        },
        loader,
        42,
    );
    assert!(player.is_running());

    player.configure(&Settings::default());
    player.scene(Some("in-game"));
    for _ in 0..80 {
        player.play("pick");
    }
    player.configure(&Settings {
        style: "retro".to_owned(),
        master: 80,
        fades_on_win: true,
        rules: BTreeMap::new(),
    });
    player.stop("board");

    let mut render = cb_slot
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
        .expect("callback captured");
    let mut out = [0.0_f32; BLOCK_FRAMES];

    let (allocs, deallocs) = measure(|| {
        render(&mut out);
        render(&mut out);
    });
    assert_eq!(allocs, 0, "player callback allocated {allocs} times");
    assert_eq!(deallocs, 0, "player callback freed {deallocs} times");
    drop(player);
}
