//! Target pitch and hit parsing for pitched parts, drums and fireworks.

use oxysol_music::{Hit, Role};

use crate::headers::is_plain_digits;
use crate::problems::ProblemKind;

/// Role label reported in diagnostics when a part's role is unknown.
const PITCHED_ROLE_FALLBACK: &str = "pitched";
/// Semitones per octave in equal temperament.
const SEMITONES_PER_OCTAVE: i32 = 12;
/// Offset added to written octave so `C-1` maps to MIDI key 0 (`C4` = 60).
const MIDI_OCTAVE_OFFSET: i32 = 1;
/// Lowest valid MIDI key number.
const MIN_MIDI_PITCH: i32 = 0;
/// Highest valid MIDI key number.
const MAX_MIDI_PITCH: i32 = 127;

pub(crate) fn parse_target(target: &str, role: Option<Role>) -> Result<Vec<u8>, ProblemKind> {
    let parts: Vec<&str> = target.split('+').collect();
    if parts.iter().any(|p| p.is_empty()) {
        return Err(ProblemKind::InvalidTargetForRole {
            target: target.to_owned(),
            role: role.map_or(PITCHED_ROLE_FALLBACK, Role::name),
        });
    }
    let mut pitches = Vec::with_capacity(parts.len());
    for part in parts {
        let pitch = match role {
            Some(Role::Drums) => {
                parse_drum_hit(part).map_err(|()| invalid_target(part, Role::Drums.name()))?
            }
            Some(Role::Fireworks) => parse_firework_hit(part)
                .map_err(|()| invalid_target(part, Role::Fireworks.name()))?,
            Some(r) => parse_pitched_note(part, r.name())?,
            None => parse_pitched_note(part, PITCHED_ROLE_FALLBACK)?,
        };
        pitches.push(pitch);
    }
    Ok(pitches)
}

fn invalid_target(target: &str, role: &'static str) -> ProblemKind {
    ProblemKind::InvalidTargetForRole {
        target: target.to_owned(),
        role,
    }
}

fn parse_drum_hit(part: &str) -> Result<u8, ()> {
    let hit = match part {
        "k" => Hit::Kick,
        "s" => Hit::Snare,
        "t" => Hit::Tom,
        "h" => Hit::Hat,
        "c" => Hit::Cymbal,
        _ => return Err(()),
    };
    Ok(hit.gm_key())
}

fn parse_firework_hit(part: &str) -> Result<u8, ()> {
    let hit = match part {
        "r" => Hit::Rocket,
        "b" => Hit::Burst,
        _ => return Err(()),
    };
    Ok(hit.gm_key())
}

fn parse_pitched_note(part: &str, role_name: &'static str) -> Result<u8, ProblemKind> {
    let mut chars = part.chars();
    let Some(letter) = chars.next() else {
        return Err(invalid_target(part, role_name));
    };
    let base_semitone = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return Err(invalid_target(part, role_name)),
    };
    let rest = chars.as_str();
    let (accidental, oct_str) = if let Some(s) = rest.strip_prefix('#') {
        (1i32, s)
    } else if let Some(s) = rest.strip_prefix('b') {
        (-1i32, s)
    } else {
        (0i32, rest)
    };
    if !is_valid_octave_syntax(oct_str) {
        return Err(invalid_target(part, role_name));
    }
    let Ok(octave) = oct_str.parse::<i32>() else {
        return Err(ProblemKind::PitchOutOfMidiRange {
            note: part.to_owned(),
        });
    };
    let pitch = octave
        .saturating_add(MIDI_OCTAVE_OFFSET)
        .saturating_mul(SEMITONES_PER_OCTAVE)
        .saturating_add(base_semitone)
        .saturating_add(accidental);
    if (MIN_MIDI_PITCH..=MAX_MIDI_PITCH).contains(&pitch) {
        Ok(pitch as u8)
    } else {
        Err(ProblemKind::PitchOutOfMidiRange {
            note: part.to_owned(),
        })
    }
}

fn is_valid_octave_syntax(oct_str: &str) -> bool {
    if oct_str == "0" {
        return true;
    }
    let digits = oct_str.strip_prefix('-').unwrap_or(oct_str);
    is_plain_digits(digits)
}
