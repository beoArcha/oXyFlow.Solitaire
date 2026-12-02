//! Target pitch and hit parsing for pitched parts, drums and fireworks.

use oxysol_music::{Hit, Role};

use crate::problems::ProblemKind;

pub(crate) fn parse_target(target: &str, role: Option<Role>) -> Result<Vec<u8>, ProblemKind> {
    let parts: Vec<&str> = target.split('+').collect();
    if parts.iter().any(|p| p.is_empty()) {
        return Err(ProblemKind::InvalidTargetForRole {
            target: target.to_owned(),
            role: role.map_or("pitched", Role::name),
        });
    }
    let mut pitches = Vec::with_capacity(parts.len());
    for part in parts {
        let pitch = match role {
            Some(Role::Drums) => {
                parse_drum_hit(part).map_err(|()| invalid_target(part, "drums"))?
            }
            Some(Role::Fireworks) => {
                parse_firework_hit(part).map_err(|()| invalid_target(part, "fireworks"))?
            }
            Some(r) => parse_pitched_note(part, r.name())?,
            None => parse_pitched_note(part, "pitched")?,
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
        .saturating_add(1)
        .saturating_mul(12)
        .saturating_add(base_semitone)
        .saturating_add(accidental);
    if (0..=127).contains(&pitch) {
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
    !digits.is_empty() && !digits.starts_with('0') && digits.bytes().all(|b| b.is_ascii_digit())
}
