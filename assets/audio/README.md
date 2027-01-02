# Audio and Sound Styles

Audio in oXySol is organized into sound styles under `assets/audio/<style>/`. Each style folder contains:
- `style.toml`: style metadata and one timbre for every role and hit.
- `*.mst`: text music sheets, the source of every sound.
- `*.mid`: Standard MIDI Files compiled from the sheets and committed next to them.

The shared folders `assets/audio/music/` and `assets/audio/win/` hold music pieces and win celebrations listed in
`assets/audio/manifest.toml`; `build.rs` embeds only the files in `manifest.toml` and each style's `style.toml`, and
never treats `music/` or `win/` as sound styles. `assets/audio/manifest.toml` is generated.

## Sheets

Every sound is an `.mst` sheet compiled with:

```bash
cargo xtask mst build
```

`cargo xtask mst check` verifies the formatting, the rules, the compiled bytes, the SHA-512 hashes in
`assets/audio/manifest.toml` and that no `.mid` is orphaned, without writing anything. `cargo xtask mst fmt`
rewrites the sheets and `--check` only reports them. The grammar, the meaning of every item, the MIDI output,
the formatter and checker rules, and the authoring guide (`mst render` and balance checks) are in
[`docs/tech/architecture/mst.md`](../../docs/tech/architecture/mst.md).

## Credits

`assets/audio/credits.toml` says where the melody of every piece of music and win comes from. It is written by hand and has one
`[[piece]]` for each `music` and `win` id of the manifest; effects are not in it. **A new piece gets its entry in the same pull
request**; a test of `xtask` fails without it. The titles of the pieces stay in the manifest. The game does not read the file yet.

| `origin` | Meaning | Needs, besides `id` |
|---|---|---|
| `own` | the melody was written for this project | nothing else is allowed |
| `folk-tune` | sources call the melody a folk tune | `work`, `country`, `sources` |
| `traditional` | handed down, author unknown; sources do not settle whether it is a folk tune | `work`, `country`, `sources` |
| `composer` | the composer is known | `work`, `composer`, `sources` |
| `attributed` | the melody is only attributed to the composer | `work`, `composer`, `note`, `sources` |

- `work` is the name of the original work, in its own language; a better known name stands in brackets. A work whose own name is in
  another script, such as Cyrillic, may have its English name.
- `arrangement` (optional, not allowed for `origin = "own"`) names the style in which this project arranged a borrowed melody, and must not be empty.
- `theme` (optional, not allowed for `origin = "own"`) names the tune file `assets/audio/themes/<tune>.abc` without the `.abc` extension, using lower-case ASCII letters, digits, `_` or `-`. Two arrangements can share the same theme file.
- `composer` has `name` and, when known, `born` and `died`. `country` is an ISO 3166 code, such as `PL` or `GB-SCT`.
- `composed`, `first_print` and `first_recording` have a `year` and, when it is not exact, `precision = "about"` or `"by"` (that year
  or earlier). `composed` belongs to a composer, `first_recording` to a tune without one. They name the earliest date that was found.
- `sources` lists what the `melody` was read from and where the `facts` were checked (`use`), with a `title` and a `url`.
  At least one source is for the `melody`, and at least one source has a link. Every link starts with `https://`.
- `note` says in a sentence or two what is uncertain. An unknown value is left out, never guessed; a piece without any year needs a note.

### Themes

Borrowed melodies can keep their reference theme in `assets/audio/themes/<tune>.abc` (one voice in a constrained subset of ABC, used only by `cargo xtask mst check` and never embedded in the game). The file is named after the tune, not the piece id.

Required ABC header fields:
- `X:` positive integer reference number (first field)
- `T:` tune title (at least one, non-empty)
- `C:` author/composer or `O:` country/origin (at least one, non-empty; both allowed)
- `S:` source print with page or number (non-empty)
- `Z:` who wrote the notes down: own reading, or a CC0 / public-domain score (non-empty)
- `K:` key signature (last field of the header; major, minor and diatonic modes)

Optional ABC header fields: `M:` (meter, default `4/4`), `L:` (unit note length, default `1/8` for meters `>= 3/4` and `1/16` otherwise), and `Q:` (tempo, ignored by matching). Example:

```abc
X:1
T:Little Fixture Tune
O:PL
S:Example Tunebook, 1899, p. 12, no. 4
Z:Own reading from the print (public domain)
M:4/4
L:1/8
K:G
|: G2 A2 B2 d2 | c2 B2 A4 :|
```

The body allows only notes (`A`–`G`, `a`–`g`, `,`, `'`), note lengths (integers, fractions, `/`, `//`), accidentals (`^`, `^^`, `_`, `__`, `=`, following the key signature and holding for the same pitch and octave until the bar line), rests (`z`), bar lines (`|`, `||`, `|]`, `[|`), repeats (`|:`, `:|`, `::`), whitespace and plain `%` comment lines (not `%%` directives). Any other sign is an error naming the file and line.

`cargo xtask mst check` reports a missing or unreadable theme file, a `theme` on `origin = "own"`, an invalid `theme` name, an ABC parse error, and an unreferenced `.abc` file as **errors**. A missing `themes/` folder is allowed when no piece names a `theme`. When a theme is not found in its piece (below the match limit), it prints a **warning** with the piece id, theme name and best place (`section`, `bar`, `part`), and the check still passes. See [`docs/tech/architecture/mst.md`](../../docs/tech/architecture/mst.md#themes) for how matching works.

## `style.toml` Schema

`style.toml` is parsed by `crates/audio/src/style.rs`. Unknown top-level keys (for example `name`) are ignored;
unknown keys inside `[role.<name>]` and `[hit.<name>]`, or an unknown role or hit name, are errors.

```toml
name = "Default"

[role.blip]
waveform = "sine"
attack = 0.005
decay = 0.15
sustain = 0.1
release = 0.15
gain = 0.30

[hit.kick]
waveform = "sine"
attack = 0.001
decay = 0.14
sustain = 0.0
release = 0.04
gain = 0.70
```

### Sound selection

Sound cues map to sound ids in `src/audio/mod.rs` and play through `oxysol-audio`, resolved per `id` and tag rules in
`assets/audio/manifest.toml`. The effects of every style load at the start and the selected style folder decides which
ones play; win celebrations play the shared files in `assets/audio/win/`, one for each celebration id. A missing
celebration file fails a test, and a music genre without an in-game piece fails the build. The genres are `jazz`, `pop`,
`electro`, `calm`, `holiday`, `carnival` and `valentine`; the holiday pieces are carols, the carnival pieces are festive music
and the valentine pieces are love songs and classics, and they play only after a player turns their genre on.
A piece for the main menu (tag `main-menu`) may have a genre too: the menu then plays it only while that genre is on, and
it does not count as the in-game piece of its genre.

A new piece may be inspired by a style, never copied from a protected work, and no file names a band or a song as its model.

### `[role.<name>]`

Defines the timbre of one pitched instrument role. Every style must define all twelve: `lead`, `answer`, `brass`,
`keys`, `pad`, `bass`, `pluck`, `bell`, `tick`, `blip`, `buzz` and `ping`. A missing role is an error that names
it. Notes take the timbre of their role, resolved through the General MIDI program the sheet assigns to it.

### `[hit.<name>]`

Defines the timbre of one unpitched hit. Every style must define all seven: `kick`, `snare`, `tom`, `hat`,
`cymbal`, `rocket` and `burst`. A missing hit is an error that names it. Hits play on MIDI channel 10 with their
General MIDI key.

### Timbre keys

| Key | Meaning | Range | Default |
|---|---|---|---|
| `waveform` | oscillator: `sine`, `square`, `saw`, `triangle` or `noise` | — | `sine` |
| `cutoff` | corner frequency of a one-pole low-pass filter, in hertz | > 0 to 20000 | none (no filter) |
| `attack` | seconds from silence to full level | 0 to 10 | 0.005 |
| `decay` | seconds from full level to `sustain` | 0 to 10 | 0.05 |
| `sustain` | level held while the note is down | 0 to 1 | 0.7 |
| `release` | seconds from note off to silence | 0 to 10 | 0.05 |
| `gain` | volume of the role or hit | 0 to 1 | 0.5 |
| `sweep` | starting pitch offset in semitones (negative starts below) | -96 to 96 | 0 |
| `sweep_time` | seconds to glide from the `sweep` offset to the note pitch | 0 to 10 | 0 |

`waveform = "saw"` uses a band-limited PolyBLEP sawtooth oscillator to suppress high-frequency aliasing.

`waveform = "noise"` plays a deterministic pseudo-random signal instead of a pitched oscillator; the key of the
note does not change its pitch, so the drums and the fireworks use it. Every note gets its own generator seed, and
the same note always renders the same samples.

`sweep` and `sweep_time` add an optional linear-in-semitone pitch glide at note onset: the note starts `sweep`
semitones above (or below, when negative) the target MIDI key and glides smoothly to the target pitch over
`sweep_time` seconds. If either `sweep` or `sweep_time` is `0` (the default), the note plays at constant pitch.

`cutoff` low-passes the waveform before the envelope: a high `cutoff` only tames the highest frequencies, a low
`cutoff` leaves a dull thud. The corner is an approximation of the -3 dB point: it is accurate well below the
Nyquist rate (half the sample rate) and becomes coarse above roughly a quarter of the sample rate, where the
filter rounds toward a pass-through; the key is capped at 20000 Hz, which keeps the corner usable at every
ordinary output rate. A noise hit with a moderate `cutoff` sounds like a snare, with a high `cutoff` like a
hi-hat, and a short noise note with a low `cutoff` like a muffled crackle. Without the key the waveform passes
through unfiltered.

## Playback Model

`crates/music/src/sequence.rs` reads a Standard MIDI File (format 0 or 1, ticks per quarter note timing) into note
events positioned in samples, honoring every tempo change. Format 2 files and SMPTE timecode timing are
rejected. Note On with velocity 0 is a Note Off. `crates/music/src/synth.rs` plays one sequence at a time
(without looping) through a pool of voices (32 by default; when all are busy, the quietest released voice is
stolen first, or the oldest voice if none is released), a pre-allocated 2 ms fade-out tail pool for stolen or cut
voices, and a soft limiter, so output always stays within -1 and 1. A note whose program or channel-10 key names
no role or hit is silent, never a fallback timbre. Output is mono; the device layer spreads it over channels.
