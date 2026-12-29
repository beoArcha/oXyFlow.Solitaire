//! Parsing of individual bar items (notes, chords, hits, rests, dynamics, hairpins).

use oxysol_music::Role;

use crate::bars::target::parse_target;
use crate::headers::is_plain_digits;
use crate::problems::{Problem, ProblemKind};
use crate::timing::TICKS_PER_WHOLE;
use crate::tokens::Token;

/// Maximum repetition count allowed on one bar item (`*N`).
pub const MAX_REPEAT_COUNT: usize = 256;

/// Minimum non-zero MIDI note-on velocity (`1..=127`).
pub(crate) const MIN_MIDI_VELOCITY: u8 = 1;
/// Maximum MIDI note-on velocity (`1..=127`).
pub(crate) const MAX_MIDI_VELOCITY: u8 = 127;
/// Target token denoting a rest (`R:<length>`).
const REST_SYMBOL: &str = "R";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dynamic {
    Pp,
    P,
    Mp,
    Mf,
    F,
    Ff,
}

impl Dynamic {
    const ALL: [Self; 6] = [Self::Pp, Self::P, Self::Mp, Self::Mf, Self::F, Self::Ff];

    pub const fn velocity(self) -> u8 {
        match self {
            Self::Pp => 16,
            Self::P => 32,
            Self::Mp => 48,
            Self::Mf => 64,
            Self::F => 96,
            Self::Ff => MAX_MIDI_VELOCITY,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Pp => "pp",
            Self::P => "p",
            Self::Mp => "mp",
            Self::Mf => "mf",
            Self::F => "f",
            Self::Ff => "ff",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.name() == s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HairpinDir {
    Crescendo,
    Diminuendo,
}

impl HairpinDir {
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Crescendo => "<",
            Self::Diminuendo => ">",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        [Self::Crescendo, Self::Diminuendo]
            .into_iter()
            .find(|d| d.symbol() == s)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BarItemKind {
    Sound {
        pitches: Vec<u8>,
        target_text: String,
        duration_ticks: u32,
        tied: bool,
        count: usize,
        explicit_velocity: Option<u8>,
    },
    Rest {
        duration_ticks: u32,
    },
    Mark(Dynamic),
    HairpinStart(HairpinDir),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BarItem {
    pub kind: BarItemKind,
    pub line: usize,
    pub column: usize,
}

impl BarItem {
    pub fn total_ticks(&self) -> Option<u32> {
        match &self.kind {
            BarItemKind::Sound {
                duration_ticks,
                count,
                ..
            } => u32::try_from(*count)
                .ok()
                .and_then(|c| duration_ticks.checked_mul(c)),
            BarItemKind::Rest { duration_ticks } => Some(*duration_ticks),
            BarItemKind::Mark(_) | BarItemKind::HairpinStart(_) => Some(0),
        }
    }
}

pub(crate) fn parse_item(tok: &Token, role: Option<Role>) -> Result<BarItem, Problem> {
    let err = |kind| Problem::new(tok.line, tok.column, kind);
    let Some(word) = tok.as_word() else {
        return Err(err(ProblemKind::InvalidItem {
            found: tok.text_lossy().to_owned(),
        }));
    };
    if let Some(dynamic) = Dynamic::from_str(word) {
        return Ok(BarItem {
            kind: BarItemKind::Mark(dynamic),
            line: tok.line,
            column: tok.column,
        });
    }
    if let Some(dir) = HairpinDir::from_str(word) {
        return Ok(BarItem {
            kind: BarItemKind::HairpinStart(dir),
            line: tok.line,
            column: tok.column,
        });
    }
    let Some((target, rest)) = word.split_once(':') else {
        return Err(err(ProblemKind::InvalidItem {
            found: word.to_owned(),
        }));
    };
    if target.is_empty() || rest.is_empty() || rest.contains(':') {
        return Err(err(ProblemKind::InvalidItem {
            found: word.to_owned(),
        }));
    }
    if target == REST_SYMBOL {
        let duration_ticks = parse_rest_length(rest, word).map_err(err)?;
        return Ok(BarItem {
            kind: BarItemKind::Rest { duration_ticks },
            line: tok.line,
            column: tok.column,
        });
    }
    let (duration_ticks, tied, count, explicit_velocity) = parse_note_suffix(rest).map_err(err)?;
    let pitches = parse_target(target, role).map_err(err)?;
    Ok(BarItem {
        kind: BarItemKind::Sound {
            pitches,
            target_text: target.to_owned(),
            duration_ticks,
            tied,
            count,
            explicit_velocity,
        },
        line: tok.line,
        column: tok.column,
    })
}

fn parse_rest_length(rest: &str, full_token: &str) -> Result<u32, ProblemKind> {
    if rest.contains(['~', '*', '@']) {
        return Err(ProblemKind::InvalidItem {
            found: full_token.to_owned(),
        });
    }
    parse_length(rest)
}

fn parse_note_suffix(rest: &str) -> Result<(u32, bool, usize, Option<u8>), ProblemKind> {
    let (without_vel, explicit_velocity) = match rest.split_once('@') {
        Some((left, vel_str)) => (left, Some(parse_velocity(vel_str)?)),
        None => (rest, None),
    };
    let (without_count, count) = match without_vel.split_once('*') {
        Some((left, count_str)) => (left, parse_repeat_count(count_str)?),
        None => (without_vel, 1),
    };
    let (len_str, tied) = match without_count.strip_suffix('~') {
        Some(left) => (left, true),
        None => (without_count, false),
    };
    let duration_ticks = parse_length(len_str)?;
    Ok((duration_ticks, tied, count, explicit_velocity))
}

fn parse_velocity(vel_str: &str) -> Result<u8, ProblemKind> {
    let parsed = is_plain_digits(vel_str)
        .then(|| vel_str.parse::<u8>().ok())
        .flatten()
        .filter(|&v| (MIN_MIDI_VELOCITY..=MAX_MIDI_VELOCITY).contains(&v));
    parsed.ok_or_else(|| ProblemKind::InvalidVelocity {
        found: vel_str.to_owned(),
    })
}

fn parse_repeat_count(count_str: &str) -> Result<usize, ProblemKind> {
    let parsed = is_plain_digits(count_str)
        .then(|| count_str.parse::<usize>().ok())
        .flatten()
        .filter(|&c| (1..=MAX_REPEAT_COUNT).contains(&c));
    parsed.ok_or_else(|| ProblemKind::InvalidRepeatCount {
        found: count_str.to_owned(),
        max: MAX_REPEAT_COUNT,
    })
}

fn parse_length(len_str: &str) -> Result<u32, ProblemKind> {
    let (base_str, modifier) = if let Some(base) = len_str.strip_suffix('.') {
        (base, LengthMod::Dotted)
    } else if let Some(base) = len_str.strip_suffix('t') {
        (base, LengthMod::Triplet)
    } else {
        (len_str, LengthMod::Plain)
    };
    let divisor = match base_str {
        "1" => 1,
        "2" => 2,
        "4" => 4,
        "8" => 8,
        "16" => 16,
        "32" => 32,
        _ => {
            return Err(ProblemKind::InvalidLength {
                found: len_str.to_owned(),
            });
        }
    };
    let base = TICKS_PER_WHOLE / divisor;
    let ticks = match modifier {
        LengthMod::Plain => base,
        LengthMod::Dotted => base + base / 2,
        LengthMod::Triplet => (base * 2) / 3,
    };
    Ok(ticks)
}

#[derive(Clone, Copy)]
enum LengthMod {
    Plain,
    Dotted,
    Triplet,
}
