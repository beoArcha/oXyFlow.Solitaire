//! Score notation parser.

use std::path::Path;

use super::MidiError;

/// Ticks per quarter note for MIDI output.
pub const TICKS_PER_QUARTER: u32 = 480;
const DEFAULT_VELOCITY: u8 = 96;

/// Parsed score file representation. The top-level program and events hold a legacy single-part score.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Score {
    pub tempo: u32,
    pub program: u8,
    pub events: Vec<ScoreEvent>,
    pub parts: Vec<Part>,
}

/// A named part with an independent MIDI program and channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    pub program: u8,
    pub channel: u8,
    pub events: Vec<ScoreEvent>,
}

/// An individual musical event in a score.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScoreEvent {
    Note {
        pitch: u8,
        duration_ticks: u32,
        velocity: u8,
    },
    Chord {
        pitches: Vec<u8>,
        duration_ticks: u32,
        velocity: u8,
    },
    Rest {
        duration_ticks: u32,
    },
}

#[derive(Clone, Copy)]
struct LineCtx<'a> {
    path: &'a Path,
    line: usize,
}

impl LineCtx<'_> {
    fn err(self, word: &str, message: impl Into<String>) -> MidiError {
        MidiError::syntax(self.path, self.line, word, message)
    }
}

#[derive(Debug)]
struct Dynamics {
    current: u8,
    envelope: Option<Envelope>,
}

#[derive(Debug)]
struct Envelope {
    start: u8,
    target: u8,
    total: usize,
    played: usize,
    line: usize,
    word: String,
}

impl Dynamics {
    fn new() -> Self {
        Self {
            current: DEFAULT_VELOCITY,
            envelope: None,
        }
    }

    fn ensure_idle(&self, ctx: LineCtx<'_>, word: &str) -> Result<(), MidiError> {
        if self.envelope.is_some() {
            let msg = "the preceding crescendo or diminuendo must finish first";
            return Err(ctx.err(word, msg));
        }
        Ok(())
    }

    fn set_velocity(
        &mut self,
        velocity: u8,
        ctx: LineCtx<'_>,
        word: &str,
    ) -> Result<(), MidiError> {
        self.ensure_idle(ctx, word)?;
        self.current = velocity;
        Ok(())
    }

    fn next_velocity(&mut self) -> u8 {
        let Some(envelope) = self.envelope.as_mut() else {
            return self.current;
        };
        let velocity = envelope.velocity();
        envelope.played += 1;
        if envelope.played == envelope.total {
            self.current = envelope.target;
            self.envelope = None;
        }
        velocity
    }

    fn finish(&self, file_path: &Path) -> Result<(), MidiError> {
        let Some(env) = &self.envelope else {
            return Ok(());
        };
        let msg = format!(
            "dynamics span expects {} notes or chords, but only {} follow",
            env.total, env.played
        );
        Err(MidiError::syntax(file_path, env.line, &env.word, msg))
    }
}

impl Envelope {
    fn velocity(&self) -> u8 {
        if self.total == 1 {
            return self.target;
        }
        let start = i64::from(self.start);
        let target = i64::from(self.target);
        let position = self.played as i64;
        let last = (self.total - 1) as i64;
        (start + (target - start) * position / last) as u8
    }
}

/// Parses a note token like `C4`, `F#3`, `Bb-1`, `D#9` into a MIDI pitch (0..=127).
pub(crate) fn parse_note(token: &str) -> Result<u8, &'static str> {
    let mut chars = token.chars();
    let letter = chars.next().ok_or("empty note")?;
    let base_semitone = match letter {
        'C' | 'c' => 0,
        'D' | 'd' => 2,
        'E' | 'e' => 4,
        'F' | 'f' => 5,
        'G' | 'g' => 7,
        'A' | 'a' => 9,
        'B' | 'b' => 11,
        _ => return Err("invalid note name (expected C, D, E, F, G, A, B)"),
    };
    let remaining: String = chars.collect();
    let (accidental, octave_str) = if let Some(stripped) = remaining.strip_prefix('#') {
        (1, stripped)
    } else if let Some(stripped) = remaining.strip_prefix(['b', 'B']) {
        (-1, stripped)
    } else {
        (0, remaining.as_str())
    };
    let octave: i32 = octave_str.parse().map_err(|_| "invalid octave in note")?;
    if !(-1..=9).contains(&octave) {
        return Err("octave out of range (-1..9)");
    }
    let pitch = (octave + 1) * 12 + base_semitone + accidental;
    if !(0..=127).contains(&pitch) {
        return Err("pitch outside MIDI range (0..127)");
    }
    Ok(pitch as u8)
}

/// Parses note length (1, 2, 4, 8, 16, 32 with optional trailing `.`) into tick duration.
pub(crate) fn parse_duration_ticks(len_str: &str) -> Result<u32, &'static str> {
    let (is_dotted, base_str) = match len_str.strip_suffix('.') {
        Some(stripped) => (true, stripped),
        None => (false, len_str),
    };
    let base_ticks = match base_str {
        "1" => TICKS_PER_QUARTER * 4,
        "2" => TICKS_PER_QUARTER * 2,
        "4" => TICKS_PER_QUARTER,
        "8" => TICKS_PER_QUARTER / 2,
        "16" => TICKS_PER_QUARTER / 4,
        "32" => TICKS_PER_QUARTER / 8,
        _ => return Err("invalid note length; expected 1, 2, 4, 8, 16, or 32"),
    };
    Ok(if is_dotted {
        base_ticks + base_ticks / 2
    } else {
        base_ticks
    })
}

fn parse_chord(token: &str) -> Result<Vec<u8>, &'static str> {
    let parts: Vec<&str> = token.split('+').collect();
    if parts.len() < 2 {
        return Err("chord must contain at least two notes separated by '+'");
    }
    let mut pitches = Vec::with_capacity(parts.len());
    for part in parts {
        if part.is_empty() {
            return Err("empty note in chord");
        }
        pitches.push(parse_note(part)?);
    }
    Ok(pitches)
}

fn parse_velocity(token: &str) -> Result<u8, &'static str> {
    let velocity: u8 = token
        .parse()
        .map_err(|_| "velocity must be an integer between 1 and 127")?;
    if !(1..=127).contains(&velocity) {
        return Err("velocity must be between 1 and 127");
    }
    Ok(velocity)
}

fn parse_u8_range(token: &str, max: u8, label: &str, ctx: LineCtx<'_>) -> Result<u8, MidiError> {
    let msg = || format!("{label} must be an integer between 0 and {max}");
    let value: u8 = token.parse().map_err(|_| ctx.err(token, msg()))?;
    if value > max {
        return Err(ctx.err(token, format!("{label} out of range (0..{max})")));
    }
    Ok(value)
}

fn dynamic_velocity(token: &str) -> Option<u8> {
    match token {
        "pp" => Some(16),
        "p" => Some(32),
        "mp" => Some(48),
        "mf" => Some(64),
        "f" => Some(96),
        "ff" => Some(127),
        _ => None,
    }
}

fn parse_token(token: &str, dynamics: &mut Dynamics) -> Result<ScoreEvent, &'static str> {
    let (target, suffix) = token.split_once(':').ok_or("missing ':' in score token")?;
    let (len_str, explicit_velocity) = match suffix.split_once('@') {
        Some((length, velocity)) if !velocity.contains('@') => {
            (length, Some(parse_velocity(velocity)?))
        }
        Some(_) => return Err("malformed velocity; expected <target>:<length>@<velocity>"),
        None => (suffix, None),
    };
    if target.is_empty() || len_str.is_empty() || len_str.contains(':') {
        return Err("malformed token; expected <target>:<length>[@<velocity>]");
    }
    let duration_ticks = parse_duration_ticks(len_str)?;
    if target.eq_ignore_ascii_case("r") {
        if explicit_velocity.is_some() {
            return Err("a rest cannot have a velocity");
        }
        return Ok(ScoreEvent::Rest { duration_ticks });
    }
    let envelope_velocity = dynamics.next_velocity();
    let velocity = explicit_velocity.unwrap_or(envelope_velocity);
    if target.contains('+') {
        Ok(ScoreEvent::Chord {
            pitches: parse_chord(target)?,
            duration_ticks,
            velocity,
        })
    } else {
        Ok(ScoreEvent::Note {
            pitch: parse_note(target)?,
            duration_ticks,
            velocity,
        })
    }
}

fn start_envelope(
    dynamics: &mut Dynamics,
    ctx: LineCtx<'_>,
    word: &str,
    target: &str,
    count: &str,
) -> Result<(), MidiError> {
    dynamics.ensure_idle(ctx, word)?;
    let target_velocity = dynamic_velocity(target)
        .ok_or_else(|| ctx.err(target, "expected a dynamic from `pp` to `ff`"))?;
    let total: usize = count
        .parse()
        .map_err(|_| ctx.err(count, "span length must be a positive integer"))?;
    if total == 0 {
        return Err(ctx.err(count, "span length must be greater than zero"));
    }
    if word == "crescendo" && target_velocity <= dynamics.current {
        return Err(ctx.err(target, "`crescendo` must move towards a higher dynamic"));
    }
    if word == "diminuendo" && target_velocity >= dynamics.current {
        return Err(ctx.err(target, "`diminuendo` must move towards a lower dynamic"));
    }
    dynamics.envelope = Some(Envelope {
        start: dynamics.current,
        target: target_velocity,
        total,
        played: 0,
        line: ctx.line,
        word: word.to_owned(),
    });
    Ok(())
}

fn parse_tokens(
    words: &[&str],
    ctx: LineCtx<'_>,
    dynamics: &mut Dynamics,
    events: &mut Vec<ScoreEvent>,
) -> Result<(), MidiError> {
    for token in words {
        let event = parse_token(token, dynamics).map_err(|msg| ctx.err(token, msg))?;
        events.push(event);
    }
    Ok(())
}

fn parse_music_line(
    words: &[&str],
    ctx: LineCtx<'_>,
    trimmed: &str,
    dynamics: &mut Dynamics,
    events: &mut Vec<ScoreEvent>,
) -> Result<(), MidiError> {
    match words {
        ["velocity", value] => {
            let velocity = parse_velocity(value).map_err(|msg| ctx.err(value, msg))?;
            dynamics.set_velocity(velocity, ctx, "velocity")?;
        }
        ["velocity", ..] => return Err(ctx.err(trimmed, "invalid `velocity <1..127>` syntax")),
        [word @ ("crescendo" | "diminuendo"), target, count] => {
            start_envelope(dynamics, ctx, word, target, count)?;
        }
        [word @ ("crescendo" | "diminuendo"), ..] => {
            let msg = format!("invalid `{word} <pp..ff> <note-count>` syntax");
            return Err(ctx.err(trimmed, msg));
        }
        [mark] => {
            if let Some(velocity) = dynamic_velocity(mark) {
                dynamics.set_velocity(velocity, ctx, mark)?;
            } else {
                parse_tokens(words, ctx, dynamics, events)?;
            }
        }
        _ => parse_tokens(words, ctx, dynamics, events)?,
    }
    Ok(())
}

struct ScoreBuilder {
    tempo: Option<u32>,
    legacy_program: Option<u8>,
    legacy_events: Vec<ScoreEvent>,
    dynamics: Dynamics,
    parts: Vec<Part>,
}

impl ScoreBuilder {
    fn new() -> Self {
        Self {
            tempo: None,
            legacy_program: None,
            legacy_events: Vec::new(),
            dynamics: Dynamics::new(),
            parts: Vec::new(),
        }
    }

    fn set_tempo(
        &mut self,
        words: &[&str],
        ctx: LineCtx<'_>,
        trimmed: &str,
    ) -> Result<(), MidiError> {
        let ["tempo", bpm_str] = words else {
            return Err(ctx.err(trimmed, "invalid `tempo <bpm>` header syntax"));
        };
        if self.tempo.is_some() {
            return Err(ctx.err(trimmed, "duplicate `tempo` header"));
        }
        let bpm: u32 = bpm_str
            .parse()
            .map_err(|_| ctx.err(bpm_str, "tempo must be a positive integer"))?;
        if bpm == 0 {
            return Err(ctx.err(bpm_str, "tempo must be greater than zero"));
        }
        self.tempo = Some(bpm);
        Ok(())
    }

    fn set_program(
        &mut self,
        words: &[&str],
        ctx: LineCtx<'_>,
        trimmed: &str,
    ) -> Result<(), MidiError> {
        let ["program", prog_str] = words else {
            return Err(ctx.err(trimmed, "invalid `program <n>` header syntax"));
        };
        if !self.parts.is_empty() {
            return Err(ctx.err(words[0], "cannot mix `program` and `part` headers"));
        }
        if self.legacy_program.is_some() {
            return Err(ctx.err(trimmed, "duplicate `program` header"));
        }
        self.legacy_program = Some(parse_u8_range(prog_str, 127, "program", ctx)?);
        Ok(())
    }

    fn start_part(
        &mut self,
        words: &[&str],
        ctx: LineCtx<'_>,
        trimmed: &str,
    ) -> Result<(), MidiError> {
        if self.legacy_program.is_some() {
            return Err(ctx.err(words[0], "cannot mix `program` and `part` headers"));
        }
        if self.tempo.is_none() {
            return Err(ctx.err(words[0], "`tempo` must precede `part` headers"));
        }
        let ["part", name, prog_str, chan_str] = words else {
            let msg = "invalid `part <name> <program> <channel>` header syntax";
            return Err(ctx.err(trimmed, msg));
        };
        if self.parts.iter().any(|part| part.name == *name) {
            return Err(ctx.err(name, "duplicate part name"));
        }
        let program = parse_u8_range(prog_str, 127, "part program", ctx)?;
        let channel = parse_u8_range(chan_str, 15, "part channel", ctx)?;
        if self.parts.iter().any(|part| part.channel == channel) {
            return Err(ctx.err(chan_str, "duplicate part channel"));
        }
        self.dynamics.finish(ctx.path)?;
        self.dynamics = Dynamics::new();
        self.parts.push(Part {
            name: (*name).to_owned(),
            program,
            channel,
            events: Vec::new(),
        });
        Ok(())
    }

    fn push_music(
        &mut self,
        words: &[&str],
        ctx: LineCtx<'_>,
        trimmed: &str,
    ) -> Result<(), MidiError> {
        let events = if let Some(part) = self.parts.last_mut() {
            &mut part.events
        } else {
            if self.tempo.is_none() || self.legacy_program.is_none() {
                let missing = if self.tempo.is_none() {
                    "tempo"
                } else {
                    "program"
                };
                let word = words.first().copied().unwrap_or(trimmed);
                let msg = format!("header `{missing}` must precede score tokens");
                return Err(ctx.err(word, msg));
            }
            &mut self.legacy_events
        };
        parse_music_line(words, ctx, trimmed, &mut self.dynamics, events)
    }

    fn finish(self, file_path: &Path) -> Result<Score, MidiError> {
        let tempo = self.tempo.ok_or_else(|| {
            MidiError::syntax(file_path, 1, "tempo", "missing `tempo <bpm>` header")
        })?;
        self.dynamics.finish(file_path)?;
        if self.parts.is_empty() {
            let program = self.legacy_program.ok_or_else(|| {
                MidiError::syntax(file_path, 1, "program", "missing `program <n>` header")
            })?;
            return Ok(Score {
                tempo,
                program,
                events: self.legacy_events,
                parts: Vec::new(),
            });
        }
        Ok(Score {
            tempo,
            program: 0,
            events: Vec::new(),
            parts: self.parts,
        })
    }
}

/// Parses a score file text into a `Score`.
pub fn parse_score(input: &str, file_path: &Path) -> Result<Score, MidiError> {
    let mut builder = ScoreBuilder::new();
    for (line_idx, raw_line) in input.lines().enumerate() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let ctx = LineCtx {
            path: file_path,
            line: line_idx + 1,
        };
        let words: Vec<&str> = trimmed.split_whitespace().collect();
        match words.first().copied() {
            Some("tempo") => builder.set_tempo(&words, ctx, trimmed)?,
            Some("program") => builder.set_program(&words, ctx, trimmed)?,
            Some("part") => builder.start_part(&words, ctx, trimmed)?,
            _ => builder.push_music(&words, ctx, trimmed)?,
        }
    }
    builder.finish(file_path)
}
