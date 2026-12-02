# Sound and music design

Status: design for phase 7, not implemented. Review of 2026-12-02 (Opus, very high effort), decision T-55. The cards are in
`docs/task_list/phase-7.md`, section "Sound". A card that implements a part moves its contract to `architecture.md`
(P7-38 moves the `.mst` format to `docs/tech/mst.md`); the last card, P7-51, removes what is left here.

In short: three crates (`oxysol-music`, `oxysol-mst`, `oxysol-audio`), scores as `.mst` text with parts named by role, a
generated manifest with the SHA-512 of every MIDI file, and tags that decide which switch and level a sound obeys.

## Findings in the code of 2026-12-02

### Confirmed

"Measured" means a benchmark linked to the audio code of this repository; "Read" means the source only.

| # | Severity | Where | Failure | Evidence |
|---|---|---|---|---|
| 1 | High | `src/audio/output.rs:137-141`, `crates/tui/src/screens/settings/values.rs:207-208`, `settings.rs:74` | Every cpal error is treated as fatal. If the default device changes on Windows, cpal reports `StreamInvalidated` but keeps playing on the old device. On macOS it reports `DeviceChanged`, where "no rebuild is required", and `Xrun`. The game then shows "no device" until restart and the sound rows are inert, so the player cannot mute sound that is still playing. **Fixed by P7-35.** | Read in our code and the cpal 0.18.2 source; not reproduced on hardware |
| 2 | High for the goal | `src/audio/style.rs:142-144`, `assets/audio/default/style.toml` | Default defines programs 0–2, but the retro loop uses 5 and falls back to a loud sine. | Measured: peak 0.30 against 0.09, RMS 0.100 against 0.033 |
| 3 | Medium | `crates/tui/src/audio.rs:22-23`, `screens/settings/tab_fields.rs` (the Menu rows of `SOUND_FIELDS`) | No screen emits `MenuMove` or `MenuSelect`. The "Menu effects" switch, its level and four `.mid` files do nothing. P7-19 does not mention this. | Searched the code |
| 4 | Medium | `src/audio/synth.rs:14,162-175` | 16 voices, and the oldest is stolen first, so held pads and bass go before released notes. **Fixed by P7-37.** | Measured: 8 parts peak at 20 voices; the limit removes signal at −14.7 dB (6 parts: −20.8 dB) |
| 5 | Medium | `src/audio/mixer.rs:325-332` | A win sound shares the 8 cue voices. Eight quick cues cut it off. | Measured: silent after 8 cues, intact after 7 |
| 6 | Medium | `src/audio/synth.rs:65`, `synth/voice.rs` `start` | Clicks when a voice is stolen, a genre is switched off mid-piece or a style changes. **Fixed by P7-37.** | Measured: sample step 0.245 against 0.018 normally |
| 7 | Medium | `crates/tui/src/app/effects.rs:170`, `src/audio/mixer.rs:303-323` | The win sound plays on top of the background music. With full arrangements that is two pieces in two keys. | Measured: the music does not pause |
| 8 | Medium | `src/audio/output.rs:89-95,147-150` | A cue is dropped if the callback holds the lock, and a whole buffer goes silent if the UI holds it. A lost card tick is harmless; a lost 12 s win piece is not. | Read. The lock is held about 1.1% of the time with a full load |
| 9 | Medium | `src/audio/mod.rs:168-181` | Changing the style restarts music with a different piece, so styles cannot be compared. | Measured |
| 10 | Medium | `xtask/src/midi/parse.rs`, `write.rs` | No bar check and no check that parts end together. One missing eighth shifts the rest of that part silently. | Read |
| 11 | Low | `xtask/src/midi/parse.rs:389`, `write.rs:20` | Tempo 1–3 overflows 24 bits; `tempo 3` becomes about 18.6 bpm. | Read and calculated |
| 12 | Low | `xtask/src/midi/tests.rs` | Orphaned `.mid` files are not found. | Read |
| 13 | Low | `assets/audio/README.md:137,146,164-166` | Still documents `[music]` in `style.toml`, which is now silently ignored. | Read |
| 14 | Low | `build.rs:36,156-266`, `celebration.rs:81-91,150-193` | The genre list, catalog validation and win file names each exist twice. | Read |
| 15 | Low | `src/audio/synth.rs:28,58,124` | Looping is used only by tests. **Fixed by P7-37.** | Read |
| 16 | Low | P7-21 text, `sound_rows.rs:40-41` | "Win animation" off and "Reduced motion" on are specified to do the same thing. | Read |
| 17 | Low | `xtask/src/preflight/card.rs:50-62`, `glob.rs` | Preflight reads only the first physical line of `Files:` and does not expand `{a,b}`. | Read |

### Suspected, not verified

- The stream runs even when nothing sounds. On Windows an open stream can block automatic sleep. Check with `powercfg /requests` in P7-43.
- `crates/tui/src/audio.rs` promises that audio never blocks, but `with_mixer` waits for the callback. The wait should be short.

### Not a problem

- **CPU:** 8 parts with 64 voices cost 1.0% of real time in release and 4.8% in debug. Music, a win piece and cues together average 109 µs per 10 ms block (worst 1.2 ms).
- **Limiting:** peak before `tanh` is 0.80 for 8 parts, with distortion at −34 dB. The gain staging can stay.
- **Size:** a 64 s, 8-part MIDI file is 14.5 KB and parses in 0.4 ms. Nine pieces should add roughly 130 KB.
- **Looping:** pieces have an intro and outro, so nothing needs to loop. The next piece starts after the tail.

### One quality limit

The naive saw wave is harsh for trumpets: −15.7 dB of non-harmonic energy at C6. A band-limited (PolyBLEP) version measured −31.1 dB. No shipped program uses saw, so this changes no existing sound. P7-37 made the saw band-limited, so this limit no longer applies.

## Architecture

```text
oxysol (root) -> oxysol-tui -> oxysol-core
oxysol (root) -> oxysol-audio -> oxysol-music
xtask         -> oxysol-mst   -> oxysol-music
xtask         -> oxysol-audio (without `device`)
```

| Crate | Owns | Allowed dependencies |
|---|---|---|
| `oxysol-music` (`crates/music`) | MIDI to events, synth, `Timbre`, `Role`, `Hit`, `Kit`. No settings, tags, files or device. | `midly`, `serde`, `thiserror` |
| `oxysol-mst` (`crates/mst`) | `.mst` parser, formatter, rules, MIDI compiler. Text in, bytes out. Never linked into the game. | `oxysol-music`, `midly`, `thiserror` |
| `oxysol-audio` (`crates/audio`) | The runner: manifest and style loading, tags, settings API, playlist, mixing, win pause, and cpal behind feature `device`. | `oxysol-music`, `serde`, `toml`, `thiserror`, `tracing`, optional `cpal` |
| `oxysol-tui` | `SoundCue`, `CelebrationId`, saved `AudioOptions`, the `Audio` trait, the Settings screen. | unchanged |
| root `src/audio/` | Embedded assets (`build.rs`) and translation of TUI types to runner calls. | — |
| `xtask` | File access, SHA-512, the `mst` commands. | adds `sha2` |

**Cost of the splits**
- `oxysol-mst` and `oxysol-audio` pay for themselves. The first stays out of the game; the second isolates cpal and lets xtask render audio.
- `oxysol-music` as a separate crate is only about 650 lines. A module would give nearly the same purity. It costs one manifest and a few table rows, so follow the owner's request.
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
pub struct Settings { pub style: String, pub master: u8, pub rules: BTreeMap<String, Rule> }
pub struct Rule { pub on: bool, pub level: u8 }           // a tag without a rule is on at 100
impl Library {
    pub fn load(assets: &Assets<'_>, sample_rate: u32) -> Result<Self, LibraryError>;
    pub fn mix(&self, settings: &Settings) -> Mix;        // fixed-size Copy value
}
pub enum Command { Configure(Mix), Scene(Option<Tag>), Play(SoundKey), Stop(Tag) }   // Copy
impl Engine {                                             // pure: no device, no clock
    pub fn new(library: Arc<Library>, music_seed: u64) -> Self;
    pub fn apply(&mut self, command: Command);
    pub fn fill(&mut self, out: &mut [f32]);
}
#[cfg(feature = "device")]
impl Player {
    pub fn open(load: Loader, music_seed: u64) -> Result<Self, PlayerError>;
    pub fn configure(&mut self, settings: &Settings);
    pub fn scene(&mut self, tag: Option<&str>);
    pub fn play(&mut self, id: &str);
    pub fn stop(&mut self, tag: &str);
    pub fn tick(&mut self, now: Instant);                 // reopens a lost device
    pub fn is_running(&self) -> bool;
}
```

**Real-time design**
- The callback owns the `Engine`. The UI sends `Copy` commands through a bounded `std::sync::mpsc::sync_channel`.
- All styles and sequences are preloaded in one `Arc<Library>`, so the callback never locks, allocates or frees. This replaces the mutex, `StyleSwitcher` and `replace_mixer`.
- The engine has one synth for music, one for win pieces and eight for effects.
- Music fades out and holds its position while a win piece plays, then returns. The setting "Quiet music on a win"
  (on by default) controls this; when it is off, the music plays on.

**Features and gates**
- Root `audio = ["oxysol-audio/device"]`. Builds without it keep today's `NotBuilt` status.
- Add `[profile.dev.package.oxysol-music] opt-level = 2`, as core has. Rendering nine pieces in two styles would take about 55 s in a debug test, against about 12 s optimised (calculated from the measured speeds).
- `xtask/src/affected.rs:24` runs every test for any `assets/` change. Narrow `assets/audio/` to the audio crates, root and xtask, or nine piece PRs each run the full TUI and core suites.
- Architecture tests pin the allowed dependencies above. They also check that the TUI and core use no audio crate, and that the root does not depend on `oxysol-mst`.

## The `.mst` format, version 1

### Grammar

```text
file     = "mst 1" header+ section+          one statement per line; "#" starts a full-line comment
header   = title "<text>" | kind music|win|effect | tags <tag>+ | tempo <20..300> | time <n>/<d>
         | parts <part>+ | order <section>+
section  = "section" <name>, then lines      <part> | bar | bar |
bar      = items filling exactly one `time`, or "%" (repeat the previous bar)
item     = <target>:<length>[~][*<count>][@<1..127>] | R:<length> | pp p mp mf f ff | < | >
target   = C4, F#3, Bb2, chords C4+E4+G4; in drums: k s t h c; in fireworks: r b; joined with +
length   = 1 2 4 8 16 32, with "." (dotted) or "t" (triplet)
```

- A part's name is its role, with an optional number: `lead`, `lead_2`. Nothing else names an instrument.
- `~` ties a note to the next one of the same pitch, also across a bar line within a section.
- `<` and `>` change loudness evenly until the next mark, so nobody counts notes.
- Every section starts at `f` (velocity 96, today's default). Sections can therefore be reordered.
- A part missing from a section rests.
- A sheet without `time` is free: no bars, sections or order. Only `effect` sheets may do this.
- **Versioning:** the number changes only if an existing sheet would sound different. The tool refuses unknown versions.

### Example

`assets/audio/win/drum_roll_1.mst`. Checked with a throwaway prototype: every bar adds up, it lasts 13.91 s.
(The prototype still had firework notes in the solo lines; the owner then decided that a solo is one instrument.)

```text
mst 1
title "Full Table"
kind win
tags drums
tempo 138
time 4/4
parts lead keys bass drums fireworks
order intro main_1 main_2 outro

# Two short solo lines, one bar each: a snare roll that grows into the tune.
section intro
drums     | p < s:16*16 | s:32*24 f k+c:4 |

section main_1
lead      | f G5:4 E5:8 G5:8 C6:4. A5:8~ | A5:8 G5:8 F5:8 E5:8 D5:2 |
keys      | mf C4+E4+G4:4 R:4 C4+E4+G4:4 R:4 | F4+A4+C5:4 R:4 G4+B4+D5:4 R:4 |
bass      | mf C3:4 G2:4 C3:4 E3:4 | F2:4 A2:4 G2:4 B2:4 |
drums     | mf k+h:8 h:8 s+h:8 h:8 k+h:8 h:8 s+h:8 h:8 | % |
fireworks | b:4 R:2. | R:2 r:2 |

section main_2
lead      | f A5:4 F5:8 A5:8 C6:4. B5:8 | C6:4t B5:8t A5:4t B5:8t C6:2 |
keys      | mf F4+A4+C5:4 R:4 F4+A4+C5:4 R:4 | G4+B4+D5:4 R:4 C4+E4+G4:2 |
bass      | mf F2:4 C3:4 F2:4 A2:4 | G2:4 B2:4 C3:2 |
drums     | mf k+h:8 h:8 s+h:8 h:8 k+h:8 h:8 s+h:8 h:8 | k+h:8 h:8 s+h:8 s:8 k+c:4 R:4 |
fireworks | b:4 R:4 b:4 R:4 | R:2 r:2 |

# The solo line again, fading out.
section outro
drums     | f > s:32*16 s:16*8 | p s:8 s:8 s:4 pp k:2 |
```

A cue is four headers, `parts blip` and `blip E5:16 G5:8`.

Error style: `assets/audio/win/drum_roll_1.mst:18:13: bar 2 of lead has 3.5 beats, 4/4 needs 4`.

### Formatter

- Fixed header order, one blank line before a section, single spaces, part names padded to the longest.
- A line holds at most 100 columns and breaks only at a bar line; a continuation repeats the part name.
- Comments keep their place. LF endings, one final newline.
- Formatting twice changes nothing, and it never changes the compiled bytes.

### Checker

| Applies to | Rule |
|---|---|
| all | Grammar; known roles and tags; unique names; every section used; full bars; equal section lengths; ties match; a hairpin ends at a mark in its own direction; pitched notes C1–C7; at most 14 pitched parts |
| music | Order is intro chorus verse chorus verse chorus outro (`verse_2` counts as verse); 60–120 s; at least 4 parts sounding in every chorus and verse bar |
| win | Order is intro main_1 main_2 outro; 8–15 s; only the solo role, without fireworks, in intro and outro (`drums` or `brass`, matching the tag); at least 4 parts in every main bar; a `fireworks` part in the main sections |
| effect | At most 1 s |

`drums` counts as one instrument; `fireworks` counts as none. A `LEGACY` list exempts the two loops and the placeholder until P7-51.

### MIDI output

- Always format 1, 480 ticks per quarter note. Meta events carry the title, time signature and section names.
- Roles use General MIDI program numbers and drums use channel 10, so a `.mid` also plays sensibly in any ordinary MIDI player.
- The sequencer still reads format 0.

### Manifest

`assets/audio/manifest.toml` is generated and never edited by hand. Title and tags come from the sheet.

```toml
version = 1

[[sound]]
id = "jazz_1"
kind = "music"
title = "..."
tags = ["in-game", "jazz"]
file = "music/jazz_1.mid"
sha512 = "<128 hex digits>"

[[sound]]
id = "card_pick"
style = "retro"            # effects only: the style folder
kind = "effect"
title = "Card pick"
tags = ["board", "move"]
file = "retro/card_pick.mid"
sha512 = "<128 hex digits>"
```

- The hash alone does not prove that a `.mid` matches its sheet. The check therefore recompiles, compares bytes, compares hashes and rejects orphans.
- Parallel piece PRs will conflict in this file. Resolve by merging `main` and running `mst build`.
- The repository has no `.gitattributes`. Add one (`*.mst text eol=lf`, `*.mid binary`) or Windows CI may see CRLF sheets.

### Tags

| Kind (also an automatic tag) | Exactly one of | Further tags |
|---|---|---|
| `music` | `in-game`, `main-menu` | `in-game` needs one genre: `jazz`, `pop`, `electro`, `calm` |
| `win` | `drums`, `trumpets` | — |
| `effect` | `board`, `interface` | `move`, `notice` |

**Settings the person needs**
- Sound style and master.
- A switch and level for music (`music`), game effects (`board`), win (`win`) and menu effects (`interface`).
- Four genres, music in the main menu, drum roll and trumpets, and one motion switch.
- "Quiet music on a win", on by default (owner, 2026-12-02).
- That is 19 rows instead of 21. Per-genre levels, `move` and `notice` stay API-only.

## Roles and how both styles define them

```toml
[role.lead]
waveform = "square"
attack = 0.004
[hit.kick]
waveform = "triangle"
sweep = 24          # new: starts 24 semitones above the note...
sweep_time = 0.04   # ...and glides to it; a rocket uses a negative sweep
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
| tick | short cue | 115 | program 1 today | program 1 today |
| blip | short cue | 80 | program 0 today | program 0 today |
| buzz | refusal cue | 38 | program 2 today | program 2 today |
| ping | hint cue | 9 | program 0 today | program 3 today |

The example sheet (with those notes) rendered with these values, using today's synth without sweep:
- Default: −24.0 dB RMS, peak 0.48.
- Retro: −25.4 dB RMS, peak 0.40.
- At most 11 voices in both.

The balance is good on paper, but nobody has listened. The example does not use answer, brass, pad, pluck, bell or tom.
