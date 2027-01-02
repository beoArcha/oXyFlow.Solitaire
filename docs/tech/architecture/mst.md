# The `.mst` music sheet format, version 1

## Abstract

`.mst` (music sheet text) is the text score format for oXySol music pieces, win celebrations and sound-effect cues.
The `oxysol-mst` crate (`crates/mst`) parses `.mst` text, formats it canonically, enforces sheet rules and compiles it to Standard MIDI Files without file, terminal, clock or network access. `cargo xtask mst` runs the formatter, checker, builder, timeline printer and WAV preview renderer.

## Contents

- [How to read a sheet](#how-to-read-a-sheet)
- [Grammar](#grammar)
- [Meaning and parser rules](#meaning-and-parser-rules)
- [Example](#example)
- [MIDI output](#midi-output)
- [Formatter](#formatter)
- [Checker rules](#checker-rules)
- [Themes](#themes)
- [Author guide](#author-guide)

**Versioning:** the format starts with `mst 1`. The version number changes only when an existing sheet would sound different. A `description` changes no sound, so it does not change the version. Unknown versions are rejected.

## How to read a sheet

A sheet has three layers: headers (lines `key value` before the body), sections (`section <name>`), and part lines whose bars sit between `|`. A short example of the lines (not a complete checked piece):

```text
mst 1
title "First Light"
kind music
tags in-game calm
tempo 96
time 4/4
parts lead bass drums
order intro outro

section intro
lead  | C4:4 D4:4 E4:4 R:4 | C4:2 E4:2 |
bass  | C2:2 R:2 | C2:2 G2:2 |
drums | k:4 h:4 h:4 h:4 | k:4 h:4 s:4 h:4 |
```

- **Headers** say what the piece is: `mst 1` is the format version, then `title`, `kind` (`music`, `win` or `effect`), `tags`, `tempo` in beats per minute, `time`, the `parts` (instruments), and the `order` of the sections to play.
- **Parts** are the instrument lines named in `parts`; each line starts with the part name and continues with its bars.
- **A section** is a named block opened by `section intro`; `order` decides which sections play and in what order.
- **A bar** is everything between two `|` on a part line, padded with spaces when laid out in columns; its durations must add up to one `time` (here 4/4), or a single `%` repeats the previous bar.
- **A note** is a target and a length: `C4:4` is C4 for a quarter note (`1` whole, `2` half, `4` quarter, `8` eighth, `16` sixteenth, `32` thirty-second; `.` dotted, `t` triplet), `R:4` is a quarter rest, `C4+E4:4` a chord, and on `drums` `k:4` is a kick and `h:4` a hat. `@64` sets the velocity, `~` ties to the next note, `*4` repeats the note, and `pp` to `ff` or `<` and `>` set dynamics.

The sections below give the complete grammar, meaning, MIDI output, formatter and checker rules.

## Grammar

```text
file     = "mst 1" header+ section+          one statement per line; "#" starts a full-line comment
header   = title "<text>" | description "<text>" | kind music|win|effect | tags <tag>+ | tempo <20..300> | time <n>/<d>
         | parts <part>+ | order <section>+
section  = "section" <name>, then lines      <part> | bar | bar |
bar      = items filling exactly one `time`, or "%" (repeat the previous bar)
item     = <target>:<length>[~][*<count>][@<1..127>] | R:<length> | pp p mp mf f ff | < | >
target   = C4, F#3, Bb2, chords C4+E4+G4; in drums: k s t h c; in fireworks: r b; joined with +
length   = 1 2 4 8 16 32, with "." (dotted) or "t" (triplet)
```

## Meaning and parser rules

### Lexical structure

- Statements are separated by newlines (`\n` or `\r\n`). Blank lines are ignored.
- `#` as the first non-whitespace character of a line starts a full-line comment. Inline `#` comments after tokens are not supported.
- Columns in diagnostics are 1-based Unicode character counts.

### Headers

- `mst 1` must be the first non-comment statement.
- Headers may appear in any order before the body (sections or free-sheet part lines). Each header may appear at most once.
- **Required headers:** `title`, `kind`, `tags`, `tempo` and `parts` are always required.
  - `title "<text>"`: double-quoted title string on one line (no escape sequences).
  - `description "<text>"`: double-quoted text on one line (no escape sequences), one sentence about what the piece conveys. At most once. Required for `music` and `win`; not allowed for `effect`. It has 20 to 160 Unicode characters (`chars().count()`), both bounds inclusive. It changes no sound: the version stays `mst 1` and the compiled `.mid` bytes do not depend on it. It is not written to the MIDI file. `cargo xtask mst check` and `cargo xtask mst build` reject two sheets with the same description and name both files.
  - `kind`: one of `music`, `win`, `effect`.
  - `tags <tag>+`: one or more non-empty identifier tags (`[A-Za-z0-9_-]+`, at most 64 bytes).
  - `tempo <bpm>`: integer from `20` to `300`.
  - `parts <part>+`: one or more unique part names. Each part name is `<role>` or `<role>_<n>` (`n >= 1`, fits in `u32`, no leading zeros) for one of the 14 `oxysol_music::Role` names (`lead`, `answer`, `brass`, `keys`, `pad`, `bass`, `pluck`, `bell`, `drums`, `fireworks`, `tick`, `blip`, `buzz`, `ping`). At most **14 pitched parts** may be declared (`drums` and `fireworks` are unpitched).
- **Time signature and order (`time` and `order`):**
  - `time <n>/<d>`: `n >= 1` (`1..=255`) and `d` is a power of two in `1..=32` (`1, 2, 4, 8, 16, 32`).
  - `order <section>+`: one or more section names, at most 256 entries; every name must match a `section <name>` in the sheet.
  - `music` and `win` sheets require both `time` and `order`.
  - `effect` sheets may either include both `time` and `order` (a timed sheet with `section`s and bars) or omit both (a free sheet).

### Free sheets (`effect` without `time`)

- An `effect` sheet without `time` has no `order`, no `section` headers, no `|` bar lines and no `%` repeats.
- The body consists of one or more part lines `<part> <item>+`.
- Repeating a part name on another line continues that part.

### Sections, bars and `%`

- In a timed sheet, each `section <name>` has a unique identifier name (`[A-Za-z0-9_-]+`, at most 64 bytes) and one or more part lines `<part> | bar | bar |`.
- Repeating a part name in the same section continues that part across lines; dynamics, hairpins and ties carry across lines within the same section.
- Every bar must contain items whose durations sum to exact `time` (`n * (1920 / d)` ticks at 480 ticks per quarter note), or a single `%`.
- `%` repeats the items of the previous bar of the same part in the same section. `%` cannot be the first bar of a section.
- All parts present in a section must have the same number of bars (**equal section lengths**).
- A part missing from a section rests for that section's duration.

### Items, targets and lengths

- **Lengths** (exact integer ticks at 480 ticks per quarter note):
  - Base: `1` = 1920, `2` = 960, `4` = 480, `8` = 240, `16` = 120, `32` = 60.
  - `.` (dotted): `base + base / 2`.
  - `t` (triplet): `(base * 2) / 3`.
- **Targets** (case-sensitive):
  - Pitched parts: `<A..=G>[#|b]<octave>`, joined with `+` for chords, in MIDI pitch range `0..=127` (`C-1` to `G9`).
  - `drums`: `k` (kick, 36), `s` (snare, 38), `t` (tom, 45), `h` (hat, 42), `c` (cymbal, 49), joined with `+`.
  - `fireworks`: `r` (rocket, 72), `b` (burst, 55), joined with `+`.
  - Rest: `R:<length>` (uppercase `R`; no `~`, `*` or `@`).
- **Modifiers** on `<target>:<length>`: optional `~` (tie), optional `*<count>` (`1..=256`), optional `@<1..127>` (explicit MIDI velocity), in that order.
- **Ties (`~`):** ties a note or chord to the immediately following note or chord of the same MIDI pitch set within the same section (including across a bar line). Cannot tie into a rest or across a section boundary.
- **Dynamics and hairpins:**
  - Velocities: `pp` = 16, `p` = 32, `mp` = 48, `mf` = 64, `f` = 96, `ff` = 127.
  - Every section (and free sheet) begins at `f` (96).
  - `<` (crescendo) and `>` (diminuendo) change velocity evenly in time until the next dynamic mark, which is where the target is reached: `start + (target - start) * elapsed / span` in ticks, whatever the lengths of the notes between. A note takes the velocity of the moment it starts; an explicit `@<vel>` overrides it without breaking the span.
  - A hairpin must contain at least one note/chord, cannot nest, must end at a dynamic mark in its own direction (`target > start` for `<`, `target < start` for `>`), and must close before the end of the section.
- **Untrusted-input bounds:** repeat count `*<count>` is at most `256`, `order` has at most `256` entries, a section is at most `1_000_000` ticks, and a compiled sheet is at most `10_000_000` ticks.

## Example

[assets/audio/win/drum_roll_1.mst](../../../assets/audio/win/drum_roll_1.mst) is a complete win sheet: solo drums in the intro and outro around two main sections, in 2/4 at 132 BPM, with the parts lead, answer, brass, keys, bass, drums and fireworks. Every bar adds up to the time signature.

A tie with explicit velocities, from `assets/audio/music/calm_002.mst`:

```text
keys | p G3:4t@26 B3:4t@28 D4:4t~@30 D4:2 | A3:4t@26 C4:4t@28 E4:4t~@30 E4:2 |
```

A free cue without `time`:

```text
mst 1
title "Blip"
kind effect
tags interface notice
tempo 120
parts blip
blip E5:16 G5:8
```

Error style (`<path>` prepended by the caller):

```text
assets/audio/win/drum_roll_1.mst:18:13: bar 2 of lead has 3.5 beats, 4/4 needs 4
```

## MIDI output

- Standard MIDI File **format 1** (`Format::Parallel`), **480 ticks per quarter note**.
- **Track 0 (conductor):** `TrackName` (title), `Tempo` (`60_000_000 / tempo`), `TimeSignature` (when `time` is present; 24 MIDI clocks per click, 8 thirty-seconds per quarter), `Marker` events for each section in `order` at its start tick, and `EndOfTrack` at the total tick length.
- **Part tracks (one per entry in `parts`, in declaration order):**
  - `TrackName` (part name).
  - Pitched roles get distinct MIDI channels `0..=8, 10..=14` and a `ProgramChange` at tick 0 with `Role::gm_program()`.
  - `drums` and `fireworks` emit on MIDI channel 10 (0-based channel `9`) with GM keys (`Hit::gm_key()`), no `ProgramChange`.
  - `NoteOn` and `NoteOff` (velocity 0) events in integer ticks, followed by `EndOfTrack` at the sheet's total tick length.
- Compiling the same `Sheet` is deterministic and produces identical bytes.

## Formatter

- Invalid input returns its parse problems and is never rewritten.
- Fixed header order: `mst`, `title`, `description` (when present), `kind`, `tags`, `tempo`, `time` (when present), `parts`, `order` (when present). Items within `tags`, `parts` and `order` keep the author's order.
- Blank lines in input are ignored; one blank line is emitted before each `section` (preceding any leading comments of that section), and no other blank lines.
- Single spaces separate tokens; part names on part lines are padded with trailing spaces to the character length of the longest part name declared in `parts`.
- Columns are counted in Unicode characters (`chars().count()`). Each part-line statement keeps its starting break; when a timed part line exceeds 100 columns, it breaks only at a bar line (`|`) and repeats the padded part name on each continuation line. A single bar longer than 100 columns stays on its own line. Headers and free-sheet part lines stay on one line each.
- Full-line `#` comments are trimmed of leading and trailing whitespace, keep their `#` text unchanged, and stay attached to the statement that follows them (moving with a header when headers are reordered, or staying at the end of the file when trailing).
- Every item (`%`, `*<count>`, `@<vel>`, note spelling, dynamics, hairpins, rest lengths) stays as written without expansion or simplification.
- LF line endings (`\n`), one final newline. Formatting twice changes nothing, and never changes the compiled bytes.

## Checker rules

`check(&Sheet)` enforces the rules below that `parse` does not already check, returning all problems sorted by `(line, column)`.

| Applies to | Rule |
|---|---|
| all | Grammar; known roles and tags; unique names; every section used; full bars; equal section lengths; ties match; a hairpin ends at a mark in its own direction; pitched notes C1–C7; at most 14 pitched parts |
| music | Order is `intro chorus verse chorus verse chorus outro`, or for a season genre (`holiday`, `carnival`, `valentine`) either that or the song form `intro chorus verse chorus outro`: the tune, a variation, the tune (`verse_<n>` counts as `verse`, `chorus_<n>` counts as `chorus`); a wrong order is reported against the ordinary form when the order has more than five sections and otherwise against the song form; 60–120 s; at least 4 parts sounding in every `chorus` and `verse` bar |
| win | Order is `intro main_1 main_2 outro`; 8–15 s; only the solo role, without fireworks, in `intro` and `outro` (`drums` or `brass`, matching the tag); at least 4 parts in every `main` bar; a `fireworks` part in the `main` sections |
| effect | At most 1 s |

- **Pitched notes `C1–C7`:** checked on pitched roles (`24..=96` MIDI inclusive) per source note or chord item (not duplicated by `*<count>` or `%`). Unpitched roles (`drums`, `fireworks`) are exempt.
- **Durations:** computed from `total_ticks` and `tempo` with exact integer bounds (`ticks_per_second = 8 * tempo` at 480 ticks per quarter note; `min * 8 * tempo <= total_ticks <= max * 8 * tempo`, inclusive at both borders).
- **Section suffix rule (`music`):** `verse` or `verse_<n>` (`n >= 1`, no leading zeros) counts as `verse`, and `chorus` or `chorus_<n>` (`n >= 1`, no leading zeros) counts as `chorus`, both in `order` and when checking `chorus` and `verse` bars; `intro` and `outro` match literally.
- **At least 4 parts sounding:** counts distinct `Role`s (excluding `fireworks`) that have at least one note overlapping the bar's tick range `[bar_start, bar_end)`, including notes held (tied) from an earlier bar. Multiple parts of the same role (such as `lead` and `lead_2`) count as one role; `drums` counts as one instrument; `fireworks` counts as none.
- **`win` solo and fireworks:** `intro` and `outro` may contain only parts of the solo role matching the tag (`drums` → `drums`, `trumpets` → `brass`), never `fireworks` or other roles, and each must have at least one sounding note of that role; `main_1` and `main_2` must each include a sounding `fireworks` part.
- **Piece ids (`cargo xtask mst check`):** the id of a sheet is its file stem. A `music` piece in a numbered series has the id `<series>_<number>`, in lower case, with a three-digit number from `001` (`menu_001`, `jazz_004`), so the manifest order matches the numbers. A number stays with its piece and a removed number is not given again. The piece of a `win` keeps the id of its win (`snowman_bow`, `trumpets_1`) and an `effect` keeps its id.

### Tags

| Kind (also an automatic tag) | Exactly one of | Further tags |
|---|---|---|
| `music` | `in-game`, `main-menu` | one genre, `jazz`, `pop`, `electro`, `calm` or a season genre (`holiday`, `carnival`, `valentine`): `in-game` needs it, `main-menu` may have it |
| `win` | `drums`, `trumpets` | the win tag of a season (`winter` for the season genre `holiday`, `confetti` for `carnival`) |
| `effect` | `board`, `interface` | `move`, `notice` |

- Only the seventeen tags listed in the table are valid in `tags` (since `kind` is added automatically outside the sheet); duplicate tags are rejected.
- A `main-menu` sheet without a genre is always in the draw of the main menu; one with a genre only while that genre is on. No music sheet has two genres. `win` sheets allow only a season win tag next to the tag of their solo; `effect` sheets allow zero or one of `move`, `notice`.

## Themes

`cargo xtask mst check` checks borrowed-melody themes referenced by the optional `theme = "<tune>"` field in `assets/audio/credits.toml` (not allowed on `origin = "own"`). Theme files live at `assets/audio/themes/<tune>.abc`, are never embedded in the game binary, and use a small single-voice subset of ABC:

- **Head fields:** `X:` (required first, positive integer), `T:` (required, non-empty, repeatable), `C:` or `O:` (at least one required, non-empty: author or country), `S:` (required, print with page or number), `Z:` (required, who wrote the notes down), optional `M:` (default `4/4`), optional `L:` (default `1/8` for meters `>= 3/4`, else `1/16`), optional `Q:` (ignored), and `K:` (required last, ending the head; major, minor and diatonic modes).
- **Body:** notes (`A`–`G`, `a`–`g`, `,`, `'`), lengths (integers, fractions, `/`, `//`), accidentals (`^`, `^^`, `_`, `__`, `=`, combined with the key signature and held for the same `(letter, octave)` until the bar line), rests (`z`), bar lines (`|`, `||`, `|]`, `[|`), repeats (`|:`, `:|`, `::`), whitespace and plain `%` comment lines (not `%%` directives). Any other sign is an error naming the file, line and column.
- **Matching:** for every pitched part in playback order, repeated contiguous notes inside a section are merged, chords use their top pitch, and long silent gaps (`>= 8.0` beats) split phrases. A weighted semi-global alignment matches the theme across candidate transpositions so key, octave, tempo and note-value scale cancel out. Extra sheet notes pay a skip penalty scaled by their duration relative to the part's median note length, so short grace notes cost little; matching durations relative to each sequence's median add a small bonus (`0.20` per note out of `1.20`) without blocking changed rhythms. The threshold constant `THEME_MATCH_MIN_SCORE` is `0.60`.
- **Warnings and errors:** a missing `assets/audio/themes/` folder is fine when no piece names a `theme`. A theme below `0.60` prints a `warning:` naming piece id, theme, score, limit and best place (`section`, `bar`, `part`), and the check still passes. Missing or unreadable theme files, `theme` on `origin = "own"`, invalid `theme` names, ABC syntax errors and `.abc` files that no piece names are errors.

## Author guide

1. **Write** the `.mst` file under `assets/audio/music/`, `assets/audio/win/`, or `assets/audio/<style>/` (using `title`, `description` for `music` and `win`, `kind`, `tags`, `tempo`, `time`, `parts`, and `order`).
2. **Format** with `cargo xtask mst fmt` (CI checks formatting with `--check`).
3. **Check** rules, formatting, and unique descriptions with `cargo xtask mst check`.
4. **Build** `.mid` files and `assets/audio/manifest.toml` with `cargo xtask mst build`.
5. **Timeline** with `cargo xtask mst timeline <id> [--json]` to print every section and bar in playback order with start and end times in milliseconds, beat count and playing parts (including expanded `%` repeats and ties). The end of the last bar equals the piece length computed from the integer MIDI tempo. Free effect sheets without `time` and `order` have no timeline.
6. **Render** WAV previews with `cargo xtask mst render <file.mst> [--style <id>]` (`--style <id>` may appear before or after `<file.mst>`). Without `--style` it renders every sound style to 16-bit 44100 Hz mono PCM WAVs under `target/audio/` using the engine's `0.5` gain for `music` and `1.0` gain for `win` and `effect`, followed by the soft limiter (`tanh`).

### Reading the numbers

Each file and section prints:

- `start` and `length` in seconds.
- `most voices`: peak simultaneous active voices (limit **32**; rendered with a probe limit of **64** so overflows are counted rather than cut).
- `peak before limiter`: maximum linear amplitude before the synth's `tanh` limiter (limit **1.0**).
- `loudness`: RMS level of the rendered WAV signal (after the engine gain and soft limiter) in **dBFS** (`20 * log10(rms)`). When rendering two or more styles, `style loudness spread` is the difference between the loudest and quietest style (limit **4.0 dB**).
- If the signal is not silent (`|sample| <= 1e-4`, about −80 dBFS) within **5.0 s** after the last note, the report prints a tail warning.

### When a limit fails

- **Too many voices (> 32):** shorten note durations or overlapping phrases, trim chord voicings or doubled parts, or reduce fast runs with long-release roles such as `pad` or `bell`.
- **Too loud (peak before limiter > 1.0):** lower dynamic marks (`mf`, `mp`, `p`) or explicit `@<vel>`, thin dense simultaneous hits/chords, or stagger accents across beats.
- **Styles too far apart (> 4.0 dB):** inspect per-section loudness in both styles to see which role dominates (for example `square` vs `triangle`/`sine` or a low-pass `cutoff` in one style), then balance the arrangement across roles or adjust section velocities.
- **A tail that does not end:** end the sheet with a rest (`R:<length>`) or soft release so active voices decay to silence cleanly before the tail limit.
