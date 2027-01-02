//! Diagnostic problems reported while parsing `.mst` music sheets.

use std::fmt;

use thiserror::Error;

use crate::timing::{TICKS_PER_WHOLE, ticks_per_second};

/// Milliseconds per second, used when formatting out-of-range duration diagnostics.
const MILLIS_PER_SECOND: u64 = 1_000;

/// A single error found while parsing an `.mst` sheet, with 1-based line and character column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub line: usize,
    pub column: usize,
    pub kind: ProblemKind,
}

impl Problem {
    pub fn new(line: usize, column: usize, kind: ProblemKind) -> Self {
        Self { line, column, kind }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.kind)
    }
}

impl std::error::Error for Problem {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.kind)
    }
}

/// Classification and message for a [`Problem`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProblemKind {
    #[error("expected version header `mst 1`")]
    MissingVersion,
    #[error("unsupported version `{found}`, expected `1`")]
    UnsupportedVersion { found: String },
    #[error("invalid version header, expected `mst 1`")]
    InvalidVersionSyntax,
    #[error("duplicate version header")]
    DuplicateVersion,
    #[error("unknown header `{name}`")]
    UnknownHeader { name: String },
    #[error("duplicate `{name}` header")]
    DuplicateHeader { name: &'static str },
    #[error("missing `{name}` header")]
    MissingHeader { name: &'static str },
    #[error("header `{name}` must appear before sections or notes")]
    HeaderAfterBody { name: String },
    #[error("invalid `title` header, expected `title \"<text>\"`")]
    InvalidTitleSyntax,
    #[error("invalid `description` header, expected `description \"<text>\"`")]
    InvalidDescriptionSyntax,
    #[error("description has {found} characters, expected {min} to {max}")]
    DescriptionLength {
        found: usize,
        min: usize,
        max: usize,
    },
    #[error("`{kind}` sheet requires a `description` header")]
    DescriptionRequiredForKind { kind: &'static str },
    #[error("`description` header is not allowed for `{kind}` sheets")]
    DescriptionNotAllowedForKind { kind: &'static str },
    #[error("unknown kind `{found}`, expected `music`, `win`, or `effect`")]
    InvalidKind { found: String },
    #[error("invalid `{name}` header syntax")]
    InvalidHeaderArity { name: &'static str },
    #[error("invalid tag `{found}`")]
    InvalidTag { found: String },
    #[error("tempo `{found}` is out of range, expected 20 to 300")]
    TempoOutOfRange { found: String },
    #[error(
        "invalid time signature `{found}`, expected `<n>/<d>` with power-of-two denominator 1..=32"
    )]
    InvalidTimeSignature { found: String },
    #[error("unknown role `{found}`")]
    UnknownRole { found: String },
    #[error("invalid part name `{found}`, expected `<role>` or `<role>_<number>`")]
    InvalidPartName { found: String },
    #[error("duplicate part `{name}` in `parts`")]
    DuplicatePart { name: String },
    #[error("too many pitched parts ({count}), at most {max} allowed")]
    TooManyPitchedParts { count: usize, max: usize },
    #[error("order has {count} sections, at most {max} allowed")]
    OrderTooLong { count: usize, max: usize },
    #[error("`order` header is not allowed without `time`")]
    OrderWithoutTime,
    #[error("`{kind}` sheet requires a `time` header")]
    TimeRequiredForKind { kind: &'static str },
    #[error("invalid `section` syntax, expected `section <name>`")]
    InvalidSectionSyntax,
    #[error("invalid section name `{found}`")]
    InvalidSectionName { found: String },
    #[error("duplicate section `{name}`")]
    DuplicateSection { name: String },
    #[error("sections are not allowed without `time`")]
    SectionWithoutTime,
    #[error("section `{name}` in `order` is not defined")]
    UnknownSectionInOrder { name: String },
    #[error("sheet has no sections or notes")]
    EmptyBody,
    #[error("section `{name}` has no part lines")]
    EmptySection { name: String },
    #[error("part line must appear inside a `section`")]
    PartLineOutsideSection,
    #[error("part `{name}` is not declared in `parts`")]
    UndeclaredPart { name: String },
    #[error("part `{part}` in section `{section}` has {bars} bars, expected {expected}")]
    SectionLengthMismatch {
        section: String,
        part: String,
        bars: usize,
        expected: usize,
    },
    #[error("part line in a timed sheet must contain `| bar |`")]
    MissingBarLines,
    #[error("bar line must end with `|`")]
    UnclosedBar,
    #[error("bar lines `|` are not allowed without `time`")]
    BarLineWithoutTime,
    #[error("bar {bar} of {part} is empty")]
    EmptyBar { bar: usize, part: String },
    #[error("bar {bar} of {part} uses `%` with no previous bar")]
    RepeatBarWithoutPrevious { bar: usize, part: String },
    #[error("bar {bar} of {part} mixes `%` with other items")]
    RepeatBarWithItems { bar: usize, part: String },
    #[error("`%` is not allowed without `time`")]
    RepeatBarWithoutTime,
    #[error(
        "bar {bar} of {part} has {} beats, {numerator}/{denominator} needs {numerator}",
        format_beats(*.actual_ticks, *.denominator)
    )]
    BarDurationMismatch {
        bar: usize,
        part: String,
        actual_ticks: u32,
        numerator: u8,
        denominator: u8,
    },
    #[error("invalid item `{found}`")]
    InvalidItem { found: String },
    #[error("invalid target `{target}` for role `{role}`")]
    InvalidTargetForRole { target: String, role: &'static str },
    #[error("pitch `{note}` is outside MIDI range 0..=127")]
    PitchOutOfMidiRange { note: String },
    #[error("invalid length `{found}`, expected 1, 2, 4, 8, 16, or 32 with optional `.` or `t`")]
    InvalidLength { found: String },
    #[error("repeat count `{found}` is out of range, expected 1..={max}")]
    InvalidRepeatCount { found: String, max: usize },
    #[error("velocity `{found}` is out of range, expected 1..=127")]
    InvalidVelocity { found: String },
    #[error("tied note `{expected}` does not match next note `{found}`")]
    TiePitchMismatch { expected: String, found: String },
    #[error("tied note `{target}` cannot tie into a rest")]
    TieHitsRest { target: String },
    #[error("tie on `{target}` has no following note in this section")]
    UnclosedTie { target: String },
    #[error("a hairpin is already open; close it with a dynamic mark first")]
    HairpinAlreadyOpen,
    #[error("hairpin has no closing dynamic mark")]
    UnclosedHairpin,
    #[error("`{direction}` hairpin from `{from}` cannot end at `{to}`")]
    HairpinWrongDirection {
        direction: &'static str,
        from: &'static str,
        to: &'static str,
    },
    #[error("hairpin contains no notes or chords")]
    EmptyHairpin,
    #[error("sheet duration exceeds supported MIDI limits")]
    DurationOverflow,
    #[error("unknown tag `{tag}`")]
    UnknownTag { tag: String },
    #[error("duplicate tag `{tag}`")]
    DuplicateTag { tag: String },
    #[error("tag `{tag}` is not allowed for `{kind}` sheets")]
    TagNotAllowedForKind { tag: String, kind: &'static str },
    #[error("`{kind}` sheet requires one of {expected}")]
    MissingPrimaryTag {
        kind: &'static str,
        expected: &'static str,
    },
    #[error("`{kind}` sheet cannot combine {group}")]
    ConflictingPrimaryTags {
        kind: &'static str,
        group: &'static str,
    },
    #[error(
        "`in-game` music sheet requires one genre tag (`jazz`, `pop`, `electro`, `calm`, `holiday`, `carnival`, `valentine`)"
    )]
    MissingGenreTag,
    #[error("`music` sheet can only have one genre tag")]
    ConflictingGenreTags,
    #[error("`effect` sheet cannot combine `move` and `notice`")]
    ConflictingEffectTags,
    #[error("section `{name}` is never used in `order`")]
    UnusedSection { name: String },
    #[error("pitch `{note}` is outside playable range C1..=C7")]
    PitchOutOfPlayableRange { note: String },
    #[error("`{kind}` order must be `{expected}`")]
    InvalidOrderForKind {
        kind: &'static str,
        expected: String,
    },
    #[error(
        "{}",
        format_duration_error(kind, *.actual_ticks, *.tempo, *.min_seconds, *.max_seconds)
    )]
    DurationOutOfRange {
        kind: &'static str,
        actual_ticks: u32,
        tempo: u16,
        min_seconds: u32,
        max_seconds: u32,
    },
    #[error("bar {bar} of section `{section}` has {count} parts sounding, at least {min} required")]
    TooFewPartsInBar {
        section: String,
        bar: usize,
        count: usize,
        min: usize,
    },
    #[error("part `{part}` is not allowed in `{section}` (expected only `{expected_role}`)")]
    UnexpectedPartInWinSolo {
        section: String,
        part: String,
        expected_role: &'static str,
    },
    #[error("section `{section}` must contain at least one `{role}` note")]
    MissingWinSolo { section: String, role: &'static str },
    #[error("section `{section}` must include a sounding `fireworks` part")]
    MissingWinFireworks { section: String },
}

fn format_duration_error(
    kind: &'static str,
    actual_ticks: u32,
    tempo: u16,
    min_seconds: u32,
    max_seconds: u32,
) -> String {
    let dur = format_duration(actual_ticks, tempo, min_seconds, max_seconds);
    if min_seconds == 0 {
        format!("duration {dur} exceeds `{kind}` limit of {max_seconds} s")
    } else {
        format!(
            "duration {dur} is out of range for `{kind}`, expected {min_seconds}..={max_seconds} s"
        )
    }
}

fn format_duration(actual_ticks: u32, tempo: u16, min_seconds: u32, max_seconds: u32) -> String {
    let per_second = ticks_per_second(tempo).max(1);
    let ticks = u64::from(actual_ticks);
    if ticks.is_multiple_of(per_second) {
        return format!("{} s", ticks / per_second);
    }
    let mut millis = (ticks * MILLIS_PER_SECOND + per_second / 2) / per_second;
    let max_ms = u64::from(max_seconds) * MILLIS_PER_SECOND;
    let min_ms = u64::from(min_seconds) * MILLIS_PER_SECOND;
    if ticks > u64::from(max_seconds) * per_second && millis <= max_ms {
        millis = max_ms + 1;
    } else if ticks < u64::from(min_seconds) * per_second && millis >= min_ms {
        millis = min_ms.saturating_sub(1);
    }
    let whole = millis / MILLIS_PER_SECOND;
    let frac_str = format!("{:03}", millis % MILLIS_PER_SECOND);
    let trimmed = frac_str.trim_end_matches('0');
    if trimmed.is_empty() {
        format!("{whole} s")
    } else {
        format!("{whole}.{trimmed} s")
    }
}

fn format_beats(actual_ticks: u32, denominator: u8) -> String {
    let denom = u32::from(denominator);
    if denom == 0 {
        return "0".to_owned();
    }
    let beat_ticks = TICKS_PER_WHOLE / denom;
    if beat_ticks == 0 {
        return "0".to_owned();
    }
    if actual_ticks.is_multiple_of(beat_ticks) {
        return (actual_ticks / beat_ticks).to_string();
    }
    let value = f64::from(actual_ticks) / f64::from(beat_ticks);
    let formatted = format!("{value:.3}");
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    trimmed.to_owned()
}
