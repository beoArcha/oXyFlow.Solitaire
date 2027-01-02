//! Key signature, meter, tempo and rational unit-length parsers for ABC theme headers.

use super::abc_head::AbcError;

pub(super) const LETTERS_IN_OCTAVE: usize = 7;

const MAX_UNIT_DEN: u64 = 64;
const MAX_METER_PART: u64 = 64;

/// Order in which sharps are added around the circle of fifths (`F C G D A E B`).
const SHARP_ORDER: [usize; LETTERS_IN_OCTAVE] = [3, 0, 4, 1, 5, 2, 6];
/// Order in which flats are added around the circle of fifths (`B E A D G C F`).
const FLAT_ORDER: [usize; LETTERS_IN_OCTAVE] = [6, 2, 5, 1, 4, 0, 3];

/// Exact rational number reduced by greatest common divisor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Ratio {
    pub num: u64,
    pub den: u64,
}

impl Ratio {
    pub(super) fn new(num: u64, den: u64) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let g = gcd(num, den);
        Some(Self {
            num: num / g,
            den: den / g,
        })
    }

    pub(super) fn mul(self, other: Self) -> Option<Self> {
        let num = self.num.checked_mul(other.num)?;
        let den = self.den.checked_mul(other.den)?;
        Self::new(num, den)
    }

    pub(super) fn as_f64(self) -> f64 {
        self.num as f64 / self.den as f64
    }
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a.max(1)
}

pub(super) fn parse_meter(value: &str) -> Option<Ratio> {
    if value == "C" {
        return Ratio::new(4, 4);
    }
    if value == "C|" {
        return Ratio::new(2, 2);
    }
    let (num, den) = parse_fraction(value)?;
    let valid = (1..=MAX_METER_PART).contains(&num)
        && (1..=MAX_METER_PART).contains(&den)
        && den.is_power_of_two();
    valid.then(|| Ratio::new(num, den)).flatten()
}

pub(super) fn parse_unit_length(value: &str) -> Option<Ratio> {
    let (num, den) = parse_fraction(value)?;
    let valid = num == 1 && (1..=MAX_UNIT_DEN).contains(&den) && den.is_power_of_two();
    valid.then(|| Ratio::new(num, den)).flatten()
}

fn parse_fraction(value: &str) -> Option<(u64, u64)> {
    let (num_str, den_str) = value.split_once('/')?;
    let num = num_str.trim().parse::<u64>().ok()?;
    let den = den_str.trim().parse::<u64>().ok()?;
    Some((num, den))
}

pub(super) fn is_valid_tempo(value: &str) -> bool {
    if let Some((unit, bpm)) = value.split_once('=') {
        return parse_unit_length(unit.trim()).is_some()
            && bpm.trim().parse::<u32>().is_ok_and(|n| n >= 1);
    }
    value.parse::<u32>().is_ok_and(|n| n >= 1)
}

pub(super) fn parse_key_signature(
    value: &str,
    line: usize,
) -> Result<[i8; LETTERS_IN_OCTAVE], AbcError> {
    let mut chars = value.chars().peekable();
    let Some(tonic) = chars.next().filter(|c| matches!(c, 'A'..='G')) else {
        return Err(AbcError::new(
            line,
            1,
            format!("invalid key signature `K:{value}`"),
        ));
    };
    let mut tonic_fifths = major_fifths(tonic);
    if let Some(&acc) = chars.peek() {
        match acc {
            '#' => {
                tonic_fifths += 7;
                chars.next();
            }
            'b' => {
                tonic_fifths -= 7;
                chars.next();
            }
            _ => {}
        }
    }
    let mode_text: String = chars.collect();
    let mode_delta = parse_mode(mode_text.trim())
        .ok_or_else(|| AbcError::new(line, 1, format!("unsupported key mode in `K:{value}`")))?;
    let total_fifths = tonic_fifths + mode_delta;
    if !(-7..=7).contains(&total_fifths) {
        return Err(AbcError::new(
            line,
            1,
            format!("unsupported key signature `K:{value}`"),
        ));
    }
    Ok(accidentals_from_fifths(total_fifths))
}

fn major_fifths(tonic: char) -> i8 {
    match tonic {
        'F' => -1,
        'C' => 0,
        'G' => 1,
        'D' => 2,
        'A' => 3,
        'E' => 4,
        'B' => 5,
        _ => 0,
    }
}

fn parse_mode(raw: &str) -> Option<i8> {
    match raw.to_ascii_lowercase().as_str() {
        "" | "maj" | "major" | "ion" | "ionian" => Some(0),
        "m" | "min" | "minor" | "aeo" | "aeolian" => Some(-3),
        "dor" | "dorian" => Some(-2),
        "phr" | "phrygian" => Some(-4),
        "lyd" | "lydian" => Some(1),
        "mix" | "mixolydian" => Some(-1),
        "loc" | "locrian" => Some(-5),
        _ => None,
    }
}

fn accidentals_from_fifths(fifths: i8) -> [i8; LETTERS_IN_OCTAVE] {
    let mut table = [0i8; LETTERS_IN_OCTAVE];
    if fifths > 0 {
        for &letter in SHARP_ORDER.iter().take(fifths as usize) {
            table[letter] = 1;
        }
    } else if fifths < 0 {
        for &letter in FLAT_ORDER.iter().take(fifths.unsigned_abs() as usize) {
            table[letter] = -1;
        }
    }
    table
}
