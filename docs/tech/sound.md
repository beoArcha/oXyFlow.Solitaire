# Sound and music design

## Abstract

This document records the design of oXySol's sound and music subsystem: the split across `oxysol-music`, `oxysol-mst` and `oxysol-audio`, the real-time callback architecture, the manifest and tag rules, the Sound tab settings, and the role and hit timbres of the built-in styles. Detailed score grammar lives in [mst.md](mst.md) and the manifest and runtime contracts live in [architecture.md](architecture.md).

## Contents

- [Findings in the code of 2026-12-02](#findings-in-the-code-of-2026-12-02)
- [Architecture](#architecture)
- [The `.mst` format, version 1](#the-mst-format-version-1)
- [Roles and how both styles define them](#roles-and-how-both-styles-define-them)

Status: the crates, the `.mst` tools, the role kits, the device output and the sound settings are implemented (P7-35 to
P7-45, P7-52), the win screen plays the celebration (P7-21) with its pictures (P7-23, P7-24), the menus have seven cues
(O-151, P7-19), and the old loops and the placeholder are gone (P7-51); their contracts are in `mst.md` and
`architecture.md`. The Sound tab plays samples (O-144).
Review of 2026-12-02 (Opus, very high effort), decision T-55. The cards are in `docs/task_list/phase-7.md`, section "Sound".

In short: three crates (`oxysol-music`, `oxysol-mst`, `oxysol-audio`), scores as `.mst` text with parts named by role, a
generated manifest with the SHA-512 of every MIDI file, and tags that decide which switch and level a sound obeys.

## Findings in the code of 2026-12-02

The paths and line numbers are those of that day; many of these files no longer exist.

### Confirmed

"Measured" means a benchmark linked to the audio code of this repository; "Read" means the source only.

| # | Severity | Where | Failure | Evidence |
|---|---|---|---|---|
| 1 | High | `src/audio/output.rs:137-141`, `crates/tui/src/screens/settings/values.rs:207-208`, `settings.rs:74` | Every cpal error is treated as fatal. If the default device changes on Windows, cpal reports `StreamInvalidated` but keeps playing on the old device. On macOS it reports `DeviceChanged`, where "no rebuild is required", and `Xrun`. The game then shows "no device" until restart and the sound rows are inert, so the player cannot mute sound that is still playing. **Fixed by P7-35.** | Read in our code and the cpal 0.18.2 source; not reproduced on hardware |
| 2 | High for the goal | `src/audio/style.rs:142-144`, `assets/audio/default/style.toml` | Default defines programs 0–2, but the retro loop uses 5 and falls back to a loud sine. **Fixed by P7-41.** | Measured: peak 0.30 against 0.09, RMS 0.100 against 0.033 |
| 3 | Medium | `crates/tui/src/audio.rs:22-23`, `screens/settings/tab_fields.rs` (the Menu rows of `SOUND_FIELDS`) | No screen emits `MenuMove` or `MenuSelect`. The "Menu effects" switch, its level and four `.mid` files do nothing. P7-19 does not mention this. **Fixed by O-151.** | Searched the code |
| 4 | Medium | `src/audio/synth.rs:14,162-175` | 16 voices, and the oldest is stolen first, so held pads and bass go before released notes. **Fixed by P7-37.** | Measured: 8 parts peak at 20 voices; the limit removes signal at −14.7 dB (6 parts: −20.8 dB) |
| 5 | Medium | `src/audio/mixer.rs:325-332` | A win sound shares the 8 cue voices. Eight quick cues cut it off. **Fixed by P7-43.** | Measured: silent after 8 cues, intact after 7 |
| 6 | Medium | `src/audio/synth.rs:65`, `synth/voice.rs` `start` | Clicks when a voice is stolen, a genre is switched off mid-piece or a style changes. **Fixed by P7-37.** | Measured: sample step 0.245 against 0.018 normally |
| 7 | Medium | `crates/tui/src/app/effects.rs:170`, `src/audio/mixer.rs:303-323` | The win sound plays on top of the background music. With full arrangements that is two pieces in two keys. **Fixed by P7-43; P7-44 added the switch.** | Measured: the music does not pause |
| 8 | Medium | `src/audio/output.rs:89-95,147-150` | A cue is dropped if the callback holds the lock, and a whole buffer goes silent if the UI holds it. A lost card tick is harmless; a lost 12 s win piece is not. **Fixed by P7-43.** | Read. The lock is held about 1.1% of the time with a full load |
| 9 | Medium | `src/audio/mod.rs:168-181` | Changing the style restarts music with a different piece, so styles cannot be compared. **Fixed by P7-43.** | Measured |
| 10 | Medium | `xtask/src/midi/parse.rs`, `write.rs` | No bar check and no check that parts end together. One missing eighth shifts the rest of that part silently. **Fixed by P7-38.** | Read |
| 11 | Low | `xtask/src/midi/parse.rs:389`, `write.rs:20` | Tempo 1–3 overflows 24 bits; `tempo 3` becomes about 18.6 bpm. **Fixed by P7-38.** | Read and calculated |
| 12 | Low | `xtask/src/midi/tests.rs` | Orphaned `.mid` files are not found. **Fixed by P7-40.** | Read |
| 13 | Low | `assets/audio/README.md:137,146,164-166` | Still documents `[music]` in `style.toml`, which is now silently ignored. **Fixed by P7-41.** | Read |
| 14 | Low | `build.rs:36,156-266`, `celebration.rs:81-91,150-193` | The genre list, catalog validation and win file names each exist twice. **Fixed by P7-43** in `build.rs`; the genre names are still both in the tag rules of `oxysol-mst` and in the TUI, and since P7-51 in the genre check of `build.rs`, which can link neither; a test keeps that list equal to the one in the TUI. | Read |
| 15 | Low | `src/audio/synth.rs:28,58,124` | Looping is used only by tests. **Fixed by P7-37.** | Read |
| 16 | Low | P7-21 text, `sound_rows.rs:40-41` | "Win animation" off and "Reduced motion" on are specified to do the same thing. **Fixed by P7-44**, which removed "Win animation". | Read |
| 17 | Low | `xtask/src/preflight/card.rs:50-62`, `glob.rs` | Preflight reads only the first physical line of `Files:` and does not expand `{a,b}`. | Read |

### Suspected, not verified

- The stream runs even when nothing sounds. On Windows an open stream can block automatic sleep. Check with `powercfg /requests` in P7-43. **P7-43 pauses the stream after 60 silent seconds**; the suspicion itself has no recorded check.
- `crates/tui/src/audio.rs` promises that audio never blocks, but `with_mixer` waits for the callback. The wait should be short. **Fixed by P7-43:** the interface thread sends commands and never waits for the callback.

### Not a problem

- **CPU:** 8 parts with 64 voices cost 1.0% of real time in release and 4.8% in debug. Music, a win piece and cues together average 109 µs per 10 ms block (worst 1.2 ms).
- **Limiting:** peak before `tanh` is 0.80 for 8 parts, with distortion at −34 dB. The gain staging can stay.
- **Size:** a 64 s, 8-part MIDI file is 14.5 KB and parses in 0.4 ms. Nine pieces should add roughly 130 KB.
- **Looping:** pieces have an intro and outro, so nothing needs to loop. The next piece starts after the tail.

### One quality limit

The naive saw wave is harsh for trumpets: −15.7 dB of non-harmonic energy at C6. A band-limited (PolyBLEP) version measured −31.1 dB. The default style uses saw only for its brass role, and P7-37 made the saw band-limited, so this limit no longer applies.

## Architecture

```text
oxysol (root) -> oxysol-tui -> oxysol-core
oxysol (root) -> oxysol-audio -> oxysol-music
xtask         -> oxysol-mst   -> oxysol-music
xtask         -> oxysol-audio (without `device`)
xtask         -> oxysol-music
```

| Crate | Owns | Allowed dependencies |
|---|---|---|
| `oxysol-music` (`crates/music`) | MIDI to events, synth, `Timbre`, `Role`, `Hit`, `Kit`. No settings, tags, files or device. | `midly`, `serde`, `thiserror` |
| `oxysol-mst` (`crates/mst`) | `.mst` parser, formatter, rules, MIDI compiler. Text in, bytes out. Never linked into the game. | `oxysol-music`, `midly`, `thiserror` |
| `oxysol-audio` (`crates/audio`) | The runner: manifest and style loading, tags, settings API, playlist, mixing, win pause, and cpal behind feature `device` (`default = []`). | `oxysol-music`, `serde`, `toml`, `thiserror`, `tracing`, optional `cpal` |
| `oxysol-tui` | `SoundCue`, `CelebrationId`, saved `AudioOptions`, the `Audio` trait, the Settings screen. | unchanged |
| root `src/audio/` | Embedded assets (`build.rs`) and translation of TUI types to runner calls. | — |
| `xtask` | File access, SHA-512, the `mst` commands. | adds `midly`, `oxysol-music`, `sha2` |

**Cost of the splits**
- `oxysol-mst` and `oxysol-audio` pay for themselves. The first stays out of the game; the second isolates cpal and lets xtask render audio.
- `oxysol-music` as a separate crate was only about 650 lines at the split. A module would give nearly the same purity. It costs one manifest and a few table rows, so follow the owner's request.
- Do not move `AudioOptions` into `oxysol-audio`. The TUI would then depend on the sound engine, which costs more than it gives. The runner has its own broad `Settings`, and `src/audio` translates.

```rust
// oxysol-music
pub enum Role { Lead, Answer, Brass, Keys, Pad, Bass, Pluck, Bell, Drums, Fireworks, Tick, Blip, Buzz, Ping }
pub enum Hit { Kick, Snare, Tom, Hat, Cymbal, Rocket, Burst }
pub struct Kit;                       // one Timbre for every pitched role and hit; no fallback
impl Sequence { pub fn from_midi(bytes: &[u8], sample_rate: u32) -> Result<Self, SequenceError>; }
impl Synth {
    pub fn new(sample_rate: u32, kit: Kit) -> Self;
    pub fn set_kit(&mut self, kit: Kit);                  // keeps the position
    pub fn start(&mut self, sequence: Arc<Sequence>) -> Result<(), SynthError>;
    pub fn stop(&mut self);
    pub fn fill(&mut self, out: &mut [f32]);
}

// oxysol-mst
pub fn parse(text: &str) -> Result<Sheet, Vec<Problem>>;  // all problems, not only the first
pub fn format(text: &str) -> Result<String, Vec<Problem>>;
pub fn check(sheet: &Sheet) -> Vec<Problem>;
pub fn compile(sheet: &Sheet) -> Vec<u8>;
pub struct Problem { pub line: usize, pub column: usize, pub kind: ProblemKind }

// oxysol-audio
pub struct Settings { pub style: String, pub master: u8, pub fades_on_win: bool, pub rules: BTreeMap<String, Rule> }
pub struct Rule { pub on: bool, pub level: u8 }           // a tag without a rule is on at 100
pub struct Assets<'a> { pub manifest: &'a str, pub styles: &'a [StyleAsset<'a>], pub files: &'a [FileAsset<'a>] }
pub struct StyleAsset<'a> { pub id: &'a str, pub toml: &'a str }
pub struct FileAsset<'a> { pub path: &'a str, pub bytes: &'a [u8] }  // path as in the manifest
impl Library {
    pub fn load(assets: &Assets<'_>, sample_rate: u32) -> Result<Self, LibraryError>;
    pub fn mix(&self, settings: &Settings) -> Mix;        // fixed-size Copy value
}
pub enum Command { Configure(Mix), Scene(Option<Tag>), Play(SoundKey), Stop(Tag), Audition(Audition), Listen(Listen), EndAudition }   // Copy
impl Engine {                                             // pure: no device, no clock
    pub fn new(library: Arc<Library>, music_seed: u64) -> Self;
    pub fn apply(&mut self, command: Command);
    pub fn fill(&mut self, out: &mut [f32]);
}
#[cfg(feature = "device")]
pub type Loader = Box<dyn FnMut(u32) -> Result<Library, LibraryError> + Send>;
#[cfg(feature = "device")]
pub struct Player<S: AudioStream = CpalStream> { /* ... */ }
#[cfg(feature = "device")]
impl Player<CpalStream> {
    pub fn start(load: Loader, music_seed: u64) -> Self;  // without a device: silent, `tick` tries again
}
#[cfg(feature = "device")]
impl<S: AudioStream + 'static> Player<S> {
    pub fn start_with<O: AudioOpener<Stream = S>>(opener: O, load: Loader, music_seed: u64) -> Self;
    pub fn configure(&mut self, settings: &Settings);
    pub fn scene(&mut self, tag: Option<&str>);
    pub fn play(&mut self, id: &str);
    pub fn stop(&mut self, tag: &str);
    pub fn audition(&mut self, clips: &[(&str, Duration)]);
    pub fn listen(&mut self, plan: &ListenPlan<'_>);
    pub fn end_audition(&mut self);
    pub fn is_auditioning(&self) -> bool;
    pub fn tick(&mut self, now: Instant);                 // reopens a lost device
    pub fn is_running(&self) -> bool;
    pub fn is_library_failed(&self) -> bool;
    pub fn library(&self) -> Option<&Arc<Library>>;
    pub fn has_style(&self, id: &str) -> bool;
}
```

**Real-time design**
- The callback owns the `Engine`. The UI sends `Copy` commands through a bounded `std::sync::mpsc::sync_channel`.
- All styles and sequences are preloaded in one `Arc<Library>`, so the callback never locks, allocates or frees. This replaced the mutex, `StyleSwitcher` and `replace_mixer` (P7-43).
- The engine has one synth for music, one for win pieces, one for auditions and eight for effects.
- Music fades out and holds its position while a win piece plays, then returns. The setting "Fades on a win"
  (on by default) controls this; when it is off, the music plays on.

**Features and gates**
- Root `audio = ["oxysol-audio/device"]`. Builds without it keep today's `NotBuilt` status.
- `[profile.dev.package.oxysol-music]` has `opt-level = 2`, as core has (done in P7-36). Rendering nine pieces in two styles would take about 55 s in a debug test, against about 12 s optimised (calculated from the measured speeds).
- `xtask/src/affected.rs` runs every test for an `assets/` change, but only those of root and xtask for `assets/audio/` (done in P7-36). Otherwise nine piece PRs would each run the full TUI and core suites.
- Architecture tests pin the allowed dependencies above. They also check that the TUI and core use no audio crate, and that the root does not depend on `oxysol-mst`.

## The `.mst` format, version 1

The grammar, the meaning of every item, an example, the MIDI output, and the formatter and checker rules are in `mst.md`.

### Manifest

`assets/audio/manifest.toml` is generated by `cargo xtask mst build` and never edited by hand. Its fields, ordering and checks are in [architecture.md](architecture.md#sound-manifest-and-mst-tooling-cargo-xtask-mst).

### Tags

The tag rules are the checker rules in [mst.md](mst.md#tags).

**Settings the person needs**
- Sound (the master) and Timbre (Soft, Retro). Timbre is the sound style; code and files still say `style`.
- One row each, with a switch and a level, for music (`music`), game effects (`board`), win effects (`win`) and menu effects (`interface`).
- Under Music: where it plays (game only, or game and main menu), five genres, and "Fades on a win", on by default (owner, 2026-12-02). The fifth genre, Winter holidays (`holiday`), is a
  set of public-domain carols in arrangements of this project; it is off by default and in a save that does not name it, and
  a player turns it on like any other genre (owner, 2026-12-19).
- Win celebration: Random, Drum roll or Trumpets.
- That is 14 rows on the Sound tab. Per-genre levels, `move` and `notice` stay API-only. Reduced motion sits on the Screen tab (added in P7-21).

## Roles and how both styles define them

```toml
[role.lead]
waveform = "square"
attack = 0.004
[hit.kick]
waveform = "triangle"
sweep = 24          # starts 24 semitones above the note (-96..=96, default 0)...
sweep_time = 0.04   # ...and glides to it (0..=10 s, default 0); a rocket uses a negative sweep
```

Every style must define every pitched role and hit. A missing one is an error, not a fallback.

Starting values are waveform, optional cutoff, attack/decay/sustain/release, gain.

| Role | Job | GM | Default | Retro |
|---|---|---|---|---|
| lead | main tune | 73 | triangle .012/.15/.7/.12, .34 | square .004/.05/.6/.04, .17 |
| answer | second tune | 71 | sine .02/.15/.7/.15, .28 | square .006/.05/.5/.05, .13 |
| brass | fanfare, solo | 56 | saw 2600 Hz .02/.08/.75/.10, .30 | square .004/.10/.7/.05, .17 |
| keys | short chords | 4 | triangle .004/.35/.25/.12, .20 | square .002/.10/.2/.04, .10 |
| pad | long chords | 89 | triangle 1200 Hz .15/.3/.7/.5, .16 | triangle .03/.1/.7/.15, .15 |
| bass | low line | 33 | triangle .006/.12/.65/.06, .46 | triangle .002/.05/.8/.03, .46 |
| pluck | broken chords | 24 | triangle .002/.20/0/.10, .30 | square .001/.08/0/.04, .16 |
| bell | accents | 11 | sine .001/.60/0/.30, .26 | triangle .001/.30/0/.10, .28 |
| kick `k` | drums | key 36 | sine .001/.14/0/.04, .70 | triangle .001/.09/0/.02, .70 |
| snare `s` | drums | key 38 | noise 5000 Hz .001/.11/0/.04, .30 | noise .001/.08/0/.02, .22 |
| tom `t` | drums | key 45 | sine .001/.22/0/.05, .50 | triangle .001/.14/0/.03, .55 |
| hat `h` | drums | key 42 | noise 12000 Hz .001/.035/0/.02, .10 | noise .001/.02/0/.01, .09 |
| cymbal `c` | drums | key 49 | noise 9000 Hz .001/.80/0/.30, .16 | noise .001/.45/0/.10, .13 |
| rocket `r` | fireworks | key 72 | sine .05/.4/.3/.15, .14 | square .02/.2/.4/.05, .07 |
| burst `b` | fireworks | key 55 | noise 1800 Hz .002/.60/0/.30, .34 | noise 3000 Hz .001/.35/0/.10, .30 |
| tick | short cue | 115 | triangle .008/.18/.15/.12, .28 | square .001/.02/.1/.01, .25 |
| blip | short cue | 80 | sine .005/.15/.1/.15, .30 | square .002/.04/.5/.02, .30 |
| buzz | refusal cue | 38 | triangle .010/.20/.1/.15, .25 | square .003/.08/.6/.04, .32 |
| ping | hint cue | 9 | sine .005/.15/.1/.15, .30 | triangle .002/.06/.4/.05, .35 |

The example sheet (with those notes) rendered with these values and no sweep:
- Default: −24.0 dB RMS, peak 0.48.
- Retro: −25.4 dB RMS, peak 0.40.
- At most 11 voices in both.

The balance of this example is only measured. The pilot pieces P7-25 and P7-47 were the listening test. The example does not use answer, brass, pad, pluck, bell or tom.
