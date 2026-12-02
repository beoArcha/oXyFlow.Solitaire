//! Proves `Engine::apply` and `Engine::fill` neither allocate nor free on the audio thread.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Arc;

use oxysol_audio::{
    Assets, BLOCK_FRAMES, Command, Engine, FileAsset, Library, Rule, Settings, StyleAsset,
};
use oxysol_music::{Hit, Role};

const RATE: u32 = 44_100;
const LEAD_PROGRAM: u8 = 73;
const TICKS_PER_QUARTER: u16 = 480;

thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
    static DEALLOCS: Cell<usize> = const { Cell::new(0) };
}

struct CountingAllocator;

#[allow(
    unsafe_code,
    reason = "GlobalAlloc test double counts allocations and deallocations in Engine::apply and Engine::fill"
)]
// SAFETY: all four methods delegate directly to `std::alloc::System` with identical arguments.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if TRACKING.with(Cell::get) {
            ALLOCS.with(|c| c.set(c.get() + 1));
        }
        // SAFETY: delegated to `std::alloc::System::alloc` with the caller's `layout`.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if TRACKING.with(Cell::get) {
            DEALLOCS.with(|c| c.set(c.get() + 1));
        }
        // SAFETY: delegated to `std::alloc::System::dealloc` with the caller's `ptr` and `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if TRACKING.with(Cell::get) {
            ALLOCS.with(|c| c.set(c.get() + 1));
        }
        // SAFETY: delegated to `std::alloc::System::alloc_zeroed` with the caller's `layout`.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if TRACKING.with(Cell::get) {
            ALLOCS.with(|c| c.set(c.get() + 1));
            DEALLOCS.with(|c| c.set(c.get() + 1));
        }
        // SAFETY: delegated to `std::alloc::System::realloc` with the caller's arguments.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn measure_no_alloc<F: FnOnce()>(work: F) -> (usize, usize) {
    TRACKING.with(|t| t.set(false));
    ALLOCS.with(|c| c.set(0));
    DEALLOCS.with(|c| c.set(0));
    TRACKING.with(|t| t.set(true));
    work();
    TRACKING.with(|t| t.set(false));
    (ALLOCS.with(Cell::get), DEALLOCS.with(Cell::get))
}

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

#[test]
fn apply_and_fill_do_not_allocate_or_free_across_transitions() {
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
    let lib = Arc::new(
        Library::load(
            &Assets {
                manifest,
                styles: &styles,
                files: &files,
            },
            RATE,
        )
        .expect("library loads"),
    );

    let in_game = lib.tag("in-game").unwrap();
    let board = lib.tag("board").unwrap();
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

    let mut engine = Engine::new(Arc::clone(&lib), 42);
    let mut block = [0.0f32; BLOCK_FRAMES];

    let (allocs, deallocs) = measure_no_alloc(|| {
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

        while engine.is_win_playing() {
            engine.fill(&mut block);
        }
        for _ in 0..40 {
            engine.fill(&mut block);
        }

        engine.apply(Command::Configure(calm_mix));
        for _ in 0..20 {
            engine.fill(&mut block);
        }
        engine.apply(Command::Stop(board));
        engine.apply(Command::Scene(None));
        engine.fill(&mut block);
    });

    assert_eq!(allocs, 0, "Engine::apply/fill allocated {allocs} times");
    assert_eq!(deallocs, 0, "Engine::apply/fill freed {deallocs} times");
}
