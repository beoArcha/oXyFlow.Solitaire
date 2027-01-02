# Sound and music

## Abstract

Every sound of oXySol, music, win celebrations and short cues alike, starts as a text score (`.mst`) in the
repository and is played by a small synthesizer of the game's own. The game has no sampled sound and needs no MIDI
device or sound font. The way has two halves. At authoring time `cargo xtask mst` compiles each score to a Standard
MIDI File and lists it in a generated manifest; the binary embeds both. At run time `oxysol-audio` loads every
file into memory once, `oxysol-music` turns the MIDI events into samples with a timbre per instrument role, and the
mixing engine runs inside the device callback, which the interface only feeds with small commands. Part of the
[architecture contract](README.md); the score format itself is in [mst.md](mst.md).

## Contents

- [The way of a sound](#the-way-of-a-sound)
- [From `.mst` text to MIDI](#from-mst-text-to-midi)
- [Sound manifest and `.mst` tooling (`cargo xtask mst`)](#sound-manifest-and-mst-tooling-cargo-xtask-mst)
- [From MIDI to samples](#from-midi-to-samples)
- [The synthesizer](#the-synthesizer)
- [The engine and the device](#the-engine-and-the-device)
- [Packages and API](#packages-and-api)
- [Runtime contract](#runtime-contract)
- [Settings and tags](#settings-and-tags)
- [Roles and how both styles define them](#roles-and-how-both-styles-define-them)

## The way of a sound

```mermaid
flowchart TD
    subgraph authoring["authoring time: cargo xtask mst"]
        mst["assets/audio/**/*.mst<br/>text score"] --> parse["oxysol-mst<br/>parse, check, format"]
        parse --> compile["compile"]
        compile --> mid["*.mid<br/>Standard MIDI File"]
        mid --> manifest["manifest.toml<br/>id, kind, tags, file, sha512"]
        compile -.-> wav["mst render<br/>WAV preview and numbers"]
    end
    subgraph build["build time"]
        rootbuild["build.rs of oxysol<br/>embeds manifest, .mid, style.toml"]
    end
    subgraph runtime["run time"]
        load["Library::load<br/>MIDI to Sequence, style to Kit"] --> engine["Engine<br/>playlist, mix, fades"]
        engine --> synth["Synth<br/>voices, oscillators, envelopes"]
        synth --> device["device callback<br/>cpal output"]
    end
    manifest --> rootbuild
    mid --> rootbuild
    rootbuild --> load
```

Three rules hold the halves apart:

- The compiler (`oxysol-mst`) is never linked into the game. Only the `.mid` bytes ship, and a check proves that
  they are exactly what their sheet compiles to.
- `oxysol-music` knows MIDI and synthesis only: no settings, tags, files, device, terminal or localization.
- The device callback never locks, allocates, frees or logs. Everything it plays was loaded before it started.

## From `.mst` text to MIDI

```mermaid
flowchart TD
    text[".mst text"] --> tok["tokenize<br/>lines, words, quoted text, line and column"]
    tok --> head["headers<br/>mst 1, title, kind, tags, tempo, time, parts, order"]
    head --> body{"time given?"}
    body -->|"yes"| timed["sections and bars<br/>every bar exactly one time signature long"]
    body -->|"no, a short cue"| free["free part lines"]
    timed --> items["items<br/>notes, chords, hits, rests, lengths, ~ * @"]
    free --> items
    items --> resolve["resolve per part and section<br/>dynamics, hairpins, ties, repeats"]
    resolve --> order["order<br/>section lengths add up, limit 10 000 000 ticks"]
    order --> sheet["Sheet"]
    sheet --> check["check<br/>rules of music, win and effect"]
    sheet --> compile["compile<br/>SMF format 1, 480 ticks per quarter"]
    compile --> bytes[".mid bytes"]
```

The compiler is text in, bytes out, with no file, terminal, clock or network access. The principles it follows:

- **Time is counted in whole ticks.** A quarter note is 480 ticks, a whole note 1920. A dot adds half the value
  (`base + base / 2`) and a triplet takes two thirds (`base * 2 / 3`). No floating point is involved, so lengths
  never drift.
- **A bar is full or it is an error.** The items of a bar must add up to exactly `n * 1920 / d` ticks, and every
  part of a section has the same number of bars. One missing eighth is reported at its bar instead of silently
  shifting the rest of the part; a part that is absent from a section rests for that section.
- **Every problem is reported, not only the first.** `parse` returns all problems sorted by line and column, in
  the form `file:18:13: bar 2 of lead has 3.5 beats, 4/4 needs 4`.
- **Dynamics are state.** Each section starts at `f` (velocity 96). A crescendo or diminuendo changes velocity
  evenly in time, not per note, until the next dynamic mark: `start + (target - start) * elapsed / span`. A note
  takes the velocity of the moment it starts, and `@<vel>` overrides it for that note without breaking the span.
- **Ties merge notes.** `~` joins a note or chord to the next one of the same pitches within the section, so the
  MIDI holds one long note instead of two.
- **Untrusted input is bounded.** A repeat count is at most 256, `order` has at most 256 entries, a section at most
  1 000 000 ticks and a sheet at most 10 000 000.
- **Grammar and composition are checked apart.** `parse` checks the grammar and the arithmetic of the bars; `check`
  checks the rules of each kind of sheet: the section order, the length in seconds, the pitch range C1–C7, at least
  four sounding roles, the solo in the intro of a win piece.

The MIDI file is Standard MIDI File format 1. Track 0 conducts: title, tempo (`60 000 000 / bpm` microseconds per
quarter), time signature, a marker at the start of every section, and the end. Then one track per part:

- **Pitched parts** get the channels `0..=8, 10..=14` in declaration order and a `ProgramChange` with the General MIDI
  program of their role (lead 73, bass 33, ...). The program is how the game later finds the timbre.
- **`drums` and `fireworks`** play on channel 9, the General MIDI percussion channel, with one key per hit (kick 36,
  snare 38, rocket 72, burst 55, ...).
- **Notes** are a `NoteOn` and, `duration` ticks later, a `NoteOff`, delta-coded against the previous event.

The same sheet always compiles to the same bytes. A `description`, a comment or formatting changes none of them,
which is what makes the SHA-512 in the manifest meaningful. The full byte layout is in [mst.md](mst.md#midi-output).

## Sound manifest and `.mst` tooling (`cargo xtask mst`)

`assets/audio/manifest.toml` is generated by `cargo xtask mst build` and never edited by hand. It
starts with `version = 1` followed by `[[sound]]` tables sorted by `(kind, style, id, file)`, where
`kind` is ordered `music`, `win`, `effect`:

- `id`: sheet file stem.
- `style`: present only for `effect` sheets, set to the style folder under `assets/audio/<style>/`.
- `kind`: `"music"`, `"win"`, or `"effect"`.
- `title` and `tags`: copied from the `.mst` sheet.
- `file`: path of the compiled `.mid` relative to `assets/audio/` using forward slashes.
- `sha512`: 128 lowercase hex digits of the compiled `.mid` bytes.

`cargo xtask mst check` verifies formatting, parses and checks every `.mst` sheet, recompiles and
compares `.mid` bytes, verifies hashes and manifest contents, and rejects orphans (`.mid` in the
manifest without a sheet, sheet missing its `.mid`, or manifest entry without a file). The hash
alone does not prove that a `.mid` matches its sheet; the recompile and byte comparison do.
Parallel piece changes conflict in this file: merge `main` and run `cargo xtask mst build`.
`.gitattributes` keeps `*.mst` as `text eol=lf` and `*.mid` as `binary`, so a Windows checkout
gives the same bytes.

`cargo xtask mst render <file.mst> [--style <id>]` compiles a sheet and renders it with every style
(or one `--style`) into 16-bit 44100 Hz mono WAVs under `target/audio/`, printing per-file and
per-section start, length, peak voices, peak before the synth limiter and RMS loudness in dBFS.

## From MIDI to samples

```mermaid
flowchart TD
    bytes[".mid bytes"] --> smf["midly: parse the file<br/>format 0 or 1, ticks per quarter"]
    smf --> merge["merge every track into one timeline<br/>absolute ticks, sorted"]
    merge --> clock["Clock<br/>tick to sample, every tempo change honoured"]
    clock --> seq["Sequence<br/>NoteOn and NoteOff with a sample number, total length"]
    seq --> kit{"Kit::timbre_for"}
    kit -->|"channel 9: key to Hit"| hit["kick, snare, tom, hat, cymbal, rocket, burst"]
    kit -->|"other channels: program to Role"| role["lead, answer, brass, keys, pad, bass, ..."]
```

`Sequence::from_midi(bytes, sample_rate)` turns a file into note events stamped with the sample at which they
fire. The clock adds up `ticks * microseconds per quarter` in 128-bit integers and divides only at the end, with
rounding, so neither a tempo change nor a long piece loses a sample. Only notes, program changes, tempo and the end
of track matter; every other MIDI message is ignored, because oXySol is not a general MIDI player. The program in
effect on a channel when a note starts names the **role**, and on channel 9 the key names the **hit**. A sound style
(`assets/audio/<style>/style.toml`, "Sound style" in the settings) is a `Kit`: one timbre for every role and every hit.
A style that lacks one is rejected by name; there is no fallback timbre.

## The synthesizer

```mermaid
flowchart LR
    ev["note event"] --> pick{"free voice?"}
    pick -->|"yes"| voice
    pick -->|"no: quietest released,<br/>else oldest"| steal["steal it"]
    steal -->|"old sound"| tail["fade tail pool<br/>2 ms to silence"]
    steal --> voice
    subgraph voice["one of 32 voices"]
        osc["oscillator<br/>sine, triangle, square,<br/>PolyBLEP saw, noise"] --> lp["one-pole low-pass<br/>optional cutoff"]
        lp --> env["ADSR envelope<br/>x gain x velocity"]
    end
    voice --> sum["sum of voices and tails"]
    tail --> sum
    sum --> lim["x 0.5, tanh<br/>soft limit"]
```

- **Each voice is subtractive synthesis in miniature.** An oscillator, an optional low-pass filter and a linear
  attack-decay-sustain-release envelope. The saw is band-limited with PolyBLEP, which keeps the harsh aliasing out of
  high brass notes; noise comes from a 32-bit linear congruential generator. An optional `sweep` starts the pitch up
  to 96 semitones away and glides it to the note over `sweep_time`. That gives the thump of a kick and the whistle of
  a rocket.
- **Stealing keeps what is still heard.** When all voices are busy, the quietest voice that is already releasing
  goes first, and only then the oldest one, so held pads and bass outlive notes that are fading anyway.
- **Nothing clicks.** A voice that is stolen, stopped or replaced by a new sequence moves into a preallocated pool
  of tails (`max(64, 2 * voices)` slots) that ramps it to silence in 2 ms. Seeking inside a playing sequence
  (`Synth::seek_to`) moves active voices into that tail pool scaled by the current voice fade and crossfades the
  reconstructed held voices in over the same 2 ms.
- **The limit is soft.** The sum is halved and passed through `tanh`, so a loud passage rounds off instead of
  clipping.
- **It is deterministic.** The noise of every note is seeded from its note number, so the same MIDI and the same
  timbre give the same samples. Tests and `cargo xtask mst render` rely on that: the render reports the peak voices,
  the peak before the limiter, the loudness in dBFS and the spread between styles ([mst.md](mst.md#author-guide)).
- A style may be swapped while a piece plays (`Synth::set_kit`): the position stays, so two styles can be compared
  on the same bar.
- **Playback speed (`Synth::set_speed_percent`, `Command::AuditionSpeed`).** `Synth` advances its sequence timeline by
  exact integer fixed-point hundredths (`50..=150` %, default `100 %`), so oscillator pitch, envelopes and sample timing
  stay unchanged while the spacing between notes changes and length doubles at `50 %`. At `100 %` with zero fractional
  remainder the output is identical sample for sample. Changing speed keeps held voices and the sequence position, and
  `AuditionVoice` counts its clip limit in sequence time so a slower piece is not cut short. Only auditions use this
  command; game music, win pieces and short effects always play at `100 %`.
- **Seeking inside a piece (`Synth::seek_to`, `Command::SeekAudition`).** Seeking replays MIDI note-on and note-off
  events before the target sample without allocating, using the pre-allocated voice pool and timestamp buffer, so notes
  already sounding (including those in release) stay audible. Exact up to minor floating-point rounding: note matching,
  ADSR envelope stage and level, pitch sweep progress, velocity, timbre, and post-jump note-off timing; approximated:
  oscillator phase is exact in `f64` only for unswept notes (swept phase restarts at 0 during the sweep), the noise LCG
  starts from its note seed instead of advancing sample-by-sample, and the one-pole low-pass filter state starts at 0.
  In `Player`, rapid repeated seeks coalesce in the backlog and in the callback command drain so only the last wanted
  position runs; a new audition, listen or end drops any waiting seek. Seeking to or past the end ends the audition with
  the 2 ms fade-out as if it had played to its end, and background music is untouched.

## The engine and the device

```mermaid
sequenceDiagram
    participant UI as interface thread (Player)
    participant Q as sync_channel, 64 commands
    participant CB as device callback (Engine)
    participant W as reopen worker
    UI->>Q: Configure(Mix), Scene(tag), HoldMusic(bool), Play(id), Stop(tag), Audition, Listen
    Note over UI: a full queue keeps the newest state in a small backlog, never waits
    loop every buffer the device asks for
        CB->>Q: try_recv every waiting command
        CB->>CB: render blocks of 64 samples, mono
        CB->>CB: copy each sample to every output channel
    end
    UI->>UI: tick: 60 s of silence pauses the stream
    UI->>W: lost device: try to reopen every 2 s
    W-->>UI: new stream, library reloaded if the sample rate changed
```

- **Five-band equalizer.** A cascade of a 100 Hz low-shelf, three peaking filters (315 Hz, 1 kHz, 3.15 kHz,
  Q = √2) and a 10 kHz high-shelf (`-12..=+12` dB each, `EQ_BANDS = 5`, `EQ_FLAT = [0; 5]`) processes music, win
  pieces and music/win auditions while leaving short effects untouched. When all bands are settled at 0 dB it is
  bypassed so output is identical sample for sample; band changes ramp smoothly over 25 ms with linear coefficient
  interpolation and final `tanh` soft limiting keeps boosted output within `[-1, 1]`.
- **Eleven synthesizers at most sound at once:** one for music, one for the win piece, one for auditions on the
  Sound tab, and eight for short effects, which a ninth effect takes over in turn.
- **Every level moves smoothly.** A switch or level change ramps over 10 ms. On a win the music fades out in 50 ms,
  **keeps its place**, and fades back in over 100 ms after the win piece, when "Fades on a win" is on. A music hold
  (the player window) does the same without a win: it fades the music out, freezes its place, and the release fades
  the same piece in from there; a piece that starts meanwhile starts at fade 0, a listen still plays over the hold
  and restores the held music silently, and a genre, level or scene change meanwhile applies through the usual
  configure and scene paths. Once the hold's fade has ended and nothing else sounds, the engine is silent.
- **Tags decide what plays.** Each manifest entry has tags (`in-game`, `jazz`, `win`, `board`, `interface`, ...), and
  the settings give each tag a switch and a level. The playlist of a scene picks the next piece with a seeded
  SplitMix64 generator without repeating the last one, and its state survives a reopened device.
- **The main menu draws by genre.** A piece for the main menu may have a genre next to its tag `main-menu`, and then it
  is in the draw only while the settings have that genre on. "First Deal" has none, so it is always in the draw and the
  menu is never without a piece. "Przybieżeli do Betlejem" and "Deck the Halls" have the genre `holiday`, "Hammock Weather at Four" and "When the Water Goes Out" the genre `carnival`, "Last Table on the Terrace" and "As Long as the Lamp Burns" the genre `valentine`; `pop`, `jazz`, `electro` and `calm` have one piece each. The menu draws when it opens and again at the end of a piece. A genre switched off
  while its piece plays ends that piece at once and another one starts, as in the game.
- **The device may come and go.** Without a device the game starts silent and keeps trying. A lost device is
  reopened on a worker thread that the game never waits for. A stream that has been silent for 60 s is paused, so
  the system may sleep, and it resumes before the next audible sound.

## Packages and API

The sound packages and the public API they offer each other. The dependency rules are in [packages.md](packages.md).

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

Do not move `AudioOptions` into `oxysol-audio`. The TUI would then depend on the sound engine, which costs more than it gives. The runner has its own broad `Settings`, and `src/audio` translates.

```rust
// oxysol-music
pub enum Role { Lead, Answer, Brass, Keys, Pad, Bass, Pluck, Bell, Drums, Fireworks, Tick, Blip, Buzz, Ping }
pub enum Hit { Kick, Snare, Tom, Hat, Cymbal, Rocket, Burst }
pub struct Kit;                       // one Timbre for every pitched role and hit; no fallback
impl Sequence { pub fn from_midi(bytes: &[u8], sample_rate: u32) -> Result<Self, SequenceError>; }
impl Synth {
    pub fn new(sample_rate: u32, kit: Kit) -> Self;
    pub fn set_kit(&mut self, kit: Kit);                  // keeps the position
    pub fn set_speed_percent(&mut self, percent: u8);     // 50..=150; keeps pitch, voices and position
    pub fn speed_percent(&self) -> u8;
    pub fn start(&mut self, sequence: Arc<Sequence>) -> Result<(), SynthError>;
    pub fn start_at(&mut self, sequence: Arc<Sequence>, position: u64) -> Result<(), SynthError>;
    pub fn seek_to(&mut self, position: u64);
    pub fn position(&self) -> Option<u64>;
    pub fn sequence_length(&self) -> Option<u64>;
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
pub const EQ_BANDS: usize = 5;
pub const EQ_MIN_DB: i8 = -12;
pub const EQ_MAX_DB: i8 = 12;
pub const EQ_FREQUENCIES_HZ: [u32; EQ_BANDS] = [100, 315, 1_000, 3_150, 10_000];
pub const EQ_FLAT: [i8; EQ_BANDS] = [0; EQ_BANDS];
pub fn clamp_equalizer(gains: [i8; EQ_BANDS]) -> [i8; EQ_BANDS];
pub struct Settings { pub style: String, pub master: u8, pub fades_on_win: bool, pub equalizer: [i8; EQ_BANDS], pub rules: BTreeMap<String, Rule> }
pub struct Rule { pub on: bool, pub level: u8 }           // a tag without a rule is on at 100
pub struct Assets<'a> { pub manifest: &'a str, pub styles: &'a [StyleAsset<'a>], pub files: &'a [FileAsset<'a>] }
pub struct StyleAsset<'a> { pub id: &'a str, pub toml: &'a str }
pub struct FileAsset<'a> { pub path: &'a str, pub bytes: &'a [u8] }  // path as in the manifest
impl Library {
    pub fn load(assets: &Assets<'_>, sample_rate: u32) -> Result<Self, LibraryError>;
    pub fn mix(&self, settings: &Settings) -> Mix;        // fixed-size Copy value
}
pub enum Command { Configure(Mix), Scene(Option<Tag>), HoldMusic(bool), Play(SoundKey), Stop(Tag), Audition(Audition), SeekAudition(SeekAudition), AuditionSpeed(u8), Listen(Listen), EndAudition }   // Copy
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
    pub fn hold_music(&mut self, held: bool);
    pub fn play(&mut self, id: &str);
    pub fn stop(&mut self, tag: &str);
    pub fn audition(&mut self, clips: &[(&str, Duration)]);
    pub fn seek_audition(&mut self, position: Duration);
    pub fn set_audition_speed(&mut self, percent: u8);    // 50..=150; auditions only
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

**Features and gates**
- Root `audio = ["oxysol-audio/device"]`. Builds without it keep today's `NotBuilt` status.
- `[profile.dev.package.oxysol-music]` has `opt-level = 2`, as core has (done in P7-36). Rendering nine pieces in two styles would take about 55 s in a debug test, against about 12 s optimised (calculated from the measured speeds).
- `xtask/src/affected.rs` runs every test for an `assets/` change, but only those of root and xtask for `assets/audio/` (done in P7-36). Otherwise nine piece PRs would each run the full TUI and core suites.
- Architecture tests pin the allowed dependencies above. They also check that the TUI and core use no audio crate, and that the root does not depend on `oxysol-mst`.

## Runtime contract

MIDI sequencing (`sequence`), the built-in synthesizer (`synth`, `render` is testable without a device), `Waveform`/`Timbre`/`Kit`, and `Role`/`Hit` live in `oxysol-music` (`crates/music`, pure code with no settings, cues, tags, files, device, terminal or localization). `oxysol-audio` (`crates/audio`) owns tag-based loading and real-time mixing on top of it: `style` (`style.toml` roles and hits), `Library::load(&Assets, sample_rate) -> Result<Library, LibraryError>` (parsing `manifest.toml`, `style.toml` kits and MIDI sequences), `Library::pieces(&self) -> &[PieceInfo]` (the music and win pieces in manifest order with id, title, tags including the automatic kind tag, and length from the sequence), `Library::mix(&Settings) -> Mix` (where missing tags default to `Rule { on: true, level: 100 }` and `kind` is an automatic tag), `Engine` (one music synth, one dedicated win synth and eight effect synths driven by `Copy` `Command`s with zero allocation or deallocation in `apply` and `fill`, deterministic SplitMix64 playlist ordering without immediate repeats, `PlaylistState` handover without locking the callback, style switches preserving music piece and position, win music fade/pause/resume when `fades_on_win` is enabled, a music hold (`Command::HoldMusic`: it fades the music out like a win or an audition and keeps its piece and place, music that starts meanwhile starts at fade 0, it does not silence a listen — the listen plays and puts the held music back at fade 0 — and the release fades the same piece in from its place unless a configure or a scene change meanwhile took it out of the playlist), an audition on a synth of its own (`Command::Audition`: up to `MAX_CLIPS` sounds in order, each cut after a number of rendered frames with a short fade; it ignores the switches, follows levels and style, holds the music back like a win whatever `fades_on_win` says, music that starts meanwhile is silent and begins from its first frame afterwards, and no effect or `Stop` touches it), a listen (`Command::Listen`, O-157: a music piece on the music synth for a lead, then the win through `start_win` and the win fade of `render_music`, the win cut after its short length, and the music back for a tail; with the setting off the music plays on under the win as for a real win; the game music is put back when it ends and resumes at the sample position where it stopped (`Synth::position` and `Synth::start_at`), falling back to the playlist's next piece if that piece had finished or left the playlist, and an audition, a new listen or `EndAudition` ends it; a game win or a `Stop` of the listen's music or win tag ends it first, so the game wins over the preview; a switch leaves its win at its level and never cuts it), and `is_silent()` across music, effects, wins, auditions and holds — music a hold has faded out is silent unless something else sounds, and music still fading out under a hold is not), and `Player` (under feature `device`, backed by `cpal`).

`build.rs` in the root package embeds `assets/audio/manifest.toml`, the files listed under `[[sound]]` (failing the build with a clear message if any listed file is missing or a music genre has no in-game piece; a piece for the main menu does not count) and each `<style>/style.toml` found under `assets/audio/`, treating `music/` and `win/` as shared folders rather than sound styles. `src/audio/` translates `oxysol-tui`'s `Audio`, `AudioSettings`, `SoundCue`, `AudioChannel` and `MusicGenre` into `oxysol-audio` calls (passing `fades_on_win`), maps the five channels to tags (`in-game` for game music, `main-menu` for menu music, `win` for win music, and the automatic `effect` kind tag for all effects), sets a fixed `50%` trim on the `interface` tag so menu cues stay quiet beside board cues inside the shared effects channel, picks an entertainment playlist seed separate from deal seeds (`audio::create_with_seed`, T-54), plays each `SoundCue::Celebration` by the sound id equal to its celebration id, routes all `MenuStep` cues through `menu_step` on the single effects channel (`step.rs`), maps `Audio::set_in_game` with `menu_music.enabled` to scene `"main-menu"` outside the board when the library has a `"main-menu"` sound (falling back to `"in-game"` otherwise; `None` when menu music is muted), turns each `SoundSample` into an audition, or `SoundSample::FadeOnWin` into a `Player::listen` (`sample.rs`: the pieces are chosen on the interface thread, each sample row keeps its own turn — `Music`, every `SoundSample::Genre`, `FadeOnWin` and `Win` each cycle through their pieces independently, while `Overall` consumes no turn — a win piece for at most 5 and music for at most 10 seconds, a listen plays 3 s of music, 4 s of the win piece and 2 s of music after it), translates `Library::pieces` to `Audio::pieces` and records the selected music or win piece for `Audio::playing_piece` while a sample plays (`None` for Overall, which names no piece, and the listen's music piece for FadeOnWin), plays a whole piece for `Audio::play_piece` as an audition whose limit lies one second after its end, so that the fade at the limit cuts nothing, counts its time from the interface ticks for `Audio::piece_position` (`clock.rs`), holds the background music in place while `Audio::hold_music` is on (`Player::hold_music`; the scene stays selected, so a settings or scene change during the hold applies at once and the release fades the same piece in from where it stopped, unless it may no longer play), and reports `style_list()` (`Deps::sound_styles`) from the embedded `style.toml` files (id when `name` is missing).

In `Player`, the audio callback owns `Engine` exclusively and receives `Copy` commands over a bounded `sync_channel`; the callback only drains it with `try_recv`, applies and renders, with no mutex, allocation, deallocation or log. What does not fit waits in a backlog on the interface thread, flushed in order by the next command or tick: a `Play` is dropped, and a newer `Configure`, `Scene`, `HoldMusic` or `Stop` of the same tag replaces the older one, as does a newer start or end of an audition. A `Configure` ahead of a waiting audition stays there, because the audition starts with that mix, and a later one waits behind it. So the backlog stays bounded (at most two `Configure`, one `Scene`, one `HoldMusic`, one `Stop` per tag and one audition command) and the newest state always arrives. Transient `cpal` stream notices (`DeviceChanged`, `Xrun`, `RealtimeDenied`) leave the output stream running; any other error drops it. A loss is logged with its message, and the same loss again only after the output has worked for 5 seconds or the error has changed. `Audio::tick`, called on `Input::Tick` with the current `Instant`, drops a stopped stream (carrying over `PlaylistState`), pauses a stream after 60 silent seconds (long, because Bluetooth, HDMI and USB outputs may wake slowly and swallow the start of a short cue; a voice at gain zero is silent, but music that a win, an audition or a hold holds back or fades — a hold only until its fade has ended — and a running audition even at gain zero, are not, unless the master gain has settled at zero), and schedules background reopening at most every 2 seconds on a worker thread (reloading `Library` off the interface thread when the reopened sample rate changes and keeping the previous playlist state so music does not restart with the same first piece; a reopened stream is sent the hold first, then the mix and the scene again, so a hold begun before the device was lost or before the library loaded is silent from its first sample). A paused stream resumes before an audible play, configure or scene command, when a hold is released and the scene's music can be heard, and before every audition, audible or not, so the first sound is not lost, and retries a transient failure on later ticks. A cue the current mix makes inaudible is dropped: it neither resumes the stream nor is heard later. A backend that returns `UnsupportedOperation` from `pause` is not paused again. The worker thread is never joined, so quitting does not wait for a device open that hangs. `Library` loads all or nothing; a failed load is logged with its reason and no further reopen is tried.

Auditions are numbered, and the callback publishes the number of the last one that ended in an atomic, so `Player::is_auditioning` needs no clock. An audition belongs to its output stream: a lost device ends it and a reopened one does not take it up again. A music hold does not belong to its stream: `Player` keeps it and sends it to a reopened one before the mix and the scene.

A `[role.<name>]` or `[hit.<name>]` timbre may use `waveform = "noise"` (a deterministic pseudo-random source, seeded per voice, no allocation) and an optional one-pole low-pass `cutoff` in hertz (greater than 0 and at most 20000, P7-15); every style defines all twelve pitched roles and all seven hits (`Kit` rejects a missing one by name). Without `cutoff` the voice passes the waveform through unchanged, and `src/audio/tests` plus `crates/audio` pin the cue rendering and unchanged arithmetic path. `Synth` defaults to 32 voices (`DEFAULT_VOICE_LIMIT`), steals the quietest released voice before the oldest held voice, plays sequences once via `Synth::start(sequence)` without looping, resumes at a sample position from the next event via `Synth::start_at(sequence, position)` (reporting the current frame or `None` through `Synth::position`) without rebuilding voices already sounding, uses a PolyBLEP band-limited sawtooth oscillator, supports optional `sweep` (`-96..=96` semitones) and `sweep_time` (`0..=10` s) pitch glides on `Timbre`, and moves cut or stolen voices into a pre-allocated 2 ms fade-out tail pool (`max(64, 2 * voice_limit)` slots) so `fill` never allocates.

The reason sound is unavailable is decided once, in this order: remote session (`RemoteSession`), feature off (`NotBuilt`), the sound library failed to load (`StyleFailed`), no working device (`NoDevice`), the library has no such style (`StyleFailed`), otherwise `Ready`. `NullAudio` carries the reason on remote sessions and `--no-default-features` builds (T-18). The settings show the reason text from `settings.audio.*`, and `App` maps an unknown saved style back to `default` (`fit_sound_style`).

## Settings and tags

`assets/audio/manifest.toml` is generated; its fields, ordering and checks are in [the section on the manifest](#sound-manifest-and-mst-tooling-cargo-xtask-mst). A tag decides which switch and level a sound obeys; the tag rules are the checker rules in [mst.md](mst.md#tags).

**Settings the person needs**
- Maximum volume (`master`) and Sound style (Soft, Retro); code and files say `style` or timbre.
- Five rows matching the five channels in the model: Maximum volume (`master`), Game music (`in-game`), Menu music (`main-menu`), Win music (`win`) and Effects (`effect`). Maximum volume is the anchor: every other level is a percentage of it, so lowering it keeps the balance, and muting it silences everything without changing the other switches or levels. All board, menu and win effects share the single effects channel, with menu cues trimmed to 50 % via the `interface` tag so the menu stays quiet beside board cues; the win celebration piece is its own music channel.
- Under Music: seven genres (blocked only when both Game music and Menu music are off), and "Fades on a win" (blocked when Game music is off) (owner, 2026-12-02). Winter holidays (`holiday`) is a
  set of public-domain carols in arrangements of this project; it is off by default and in a save that does not name it, and
  a player turns it on like any other genre (owner, 2026-12-19). Carnival (`carnival`) and Valentine's Day (`valentine`) are
  other season genres, off by default and in a save that does not name them, and a player turns them on the same way.
- Win celebration: General, Drum roll or Trumpets outside a season with wins; Season, Season and general, General, Drum roll or Trumpets while at least one season with wins is on. No season win plays outside a season, even while its music genre is on.
- Player, a row that opens the window with every piece ([tui.md](tui.md)); it has no value of its own.
- The first-start values stand in `crates/tui/src/settings/defaults.rs` (T-112, T-117): while Maximum volume is on, the music, win music and effects are heard. The levels multiply (channel × master), and the soft clipping after the master keeps every sum inside the range.
- That is 16 rows on the Sound tab (no scrolling at 100 × 30). Per-genre levels, `move` and `notice` stay API-only. Reduced motion sits on the Display tab.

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
