//! ABC header parsing and required-field validation for theme files.

use std::collections::BTreeSet;

use super::abc_fields::{
    LETTERS_IN_OCTAVE, Ratio, is_valid_tempo, parse_key_signature, parse_meter, parse_unit_length,
};

/// A parse or validation error inside an `.abc` theme file, with 1-based location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AbcError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl AbcError {
    pub(super) fn new(line: usize, column: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            column,
            message: message.into(),
        }
    }
}

const DEFAULT_METER: Ratio = Ratio { num: 4, den: 4 };
const DEFAULT_UNIT_LONG: Ratio = Ratio { num: 1, den: 8 };
const DEFAULT_UNIT_SHORT: Ratio = Ratio { num: 1, den: 16 };
const LONG_UNIT_METER_NUM: u64 = 3;
const LONG_UNIT_METER_DEN: u64 = 4;

/// Metadata and musical defaults parsed from the ABC tune head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AbcHead {
    pub title: String,
    pub author: Option<String>,
    pub origin: Option<String>,
    pub source: String,
    pub transcriber: String,
    pub meter: Ratio,
    pub unit_length: Ratio,
    pub key_accidentals: [i8; LETTERS_IN_OCTAVE],
}

#[derive(Default)]
struct HeadBuilder {
    reference_seen: bool,
    titles: Vec<String>,
    author: Option<String>,
    origin: Option<String>,
    source: Option<String>,
    transcriber: Option<String>,
    meter: Option<Ratio>,
    unit_length: Option<Ratio>,
    tempo_seen: bool,
    seen_single: BTreeSet<char>,
}

/// Parses the ABC tune header up to and including the closing `K:` line.
/// Returns the parsed head and the 0-based index of the first body line.
pub(super) fn parse_head(lines: &[&str]) -> Result<(AbcHead, usize), Vec<AbcError>> {
    let mut builder = HeadBuilder::default();
    let mut errors = Vec::new();
    let mut saw_first_field = false;

    for (idx, raw) in lines.iter().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || is_plain_comment(trimmed) {
            continue;
        }
        if trimmed.starts_with("%%") {
            errors.push(AbcError::new(
                line_no,
                1,
                format!("unsupported ABC directive `{trimmed}`"),
            ));
            continue;
        }
        let Some((key, value)) = split_field(trimmed) else {
            errors.push(AbcError::new(
                line_no,
                1,
                format!("expected an ABC header field before `K:`, found `{trimmed}`"),
            ));
            continue;
        };
        if !saw_first_field {
            saw_first_field = true;
            if key != 'X' {
                errors.push(AbcError::new(
                    line_no,
                    1,
                    "the first ABC header field must be `X:`",
                ));
            }
        }
        if key == 'K' {
            match parse_key_signature(value, line_no) {
                Ok(key_accidentals) => {
                    return finish_head(builder, key_accidentals, idx + 1, line_no, errors);
                }
                Err(err) => {
                    errors.push(err);
                    return Err(errors);
                }
            }
        }
        builder.apply_field(key, value, line_no, &mut errors);
    }

    errors.push(AbcError::new(
        lines.len().max(1),
        1,
        "missing required `K:` field ending the ABC head",
    ));
    Err(errors)
}

pub(super) fn is_plain_comment(trimmed: &str) -> bool {
    trimmed.starts_with('%') && !trimmed.starts_with("%%")
}

fn split_field(line: &str) -> Option<(char, &str)> {
    let mut chars = line.chars();
    let key = chars.next()?;
    if !key.is_ascii_alphabetic() {
        return None;
    }
    let colon = chars.next()?;
    if colon != ':' {
        return None;
    }
    Some((key, chars.as_str().trim()))
}

impl HeadBuilder {
    fn apply_field(&mut self, key: char, value: &str, line: usize, errors: &mut Vec<AbcError>) {
        if key != 'T' && !self.seen_single.insert(key) {
            errors.push(AbcError::new(
                line,
                1,
                format!("duplicate ABC header field `{key}:`"),
            ));
            return;
        }
        match key {
            'X' => self.set_reference(value, line, errors),
            'T' => push_non_empty(&mut self.titles, value, 'T', line, errors),
            'C' => set_non_empty(&mut self.author, value, 'C', line, errors),
            'O' => set_non_empty(&mut self.origin, value, 'O', line, errors),
            'S' => set_non_empty(&mut self.source, value, 'S', line, errors),
            'Z' => set_non_empty(&mut self.transcriber, value, 'Z', line, errors),
            'M' => self.set_meter(value, line, errors),
            'L' => self.set_unit_length(value, line, errors),
            'Q' => self.set_tempo(value, line, errors),
            _ => errors.push(AbcError::new(
                line,
                1,
                format!("unsupported ABC header field `{key}:`"),
            )),
        }
    }

    fn set_reference(&mut self, value: &str, line: usize, errors: &mut Vec<AbcError>) {
        if value.parse::<u32>().is_ok_and(|n| n >= 1) {
            self.reference_seen = true;
        } else {
            errors.push(AbcError::new(
                line,
                1,
                format!("`X:` must be a positive integer, found `{value}`"),
            ));
        }
    }

    fn set_meter(&mut self, value: &str, line: usize, errors: &mut Vec<AbcError>) {
        match parse_meter(value) {
            Some(ratio) => self.meter = Some(ratio),
            None => errors.push(AbcError::new(line, 1, format!("invalid meter `M:{value}`"))),
        }
    }

    fn set_unit_length(&mut self, value: &str, line: usize, errors: &mut Vec<AbcError>) {
        match parse_unit_length(value) {
            Some(ratio) => self.unit_length = Some(ratio),
            None => errors.push(AbcError::new(
                line,
                1,
                format!("invalid unit note length `L:{value}`"),
            )),
        }
    }

    fn set_tempo(&mut self, value: &str, line: usize, errors: &mut Vec<AbcError>) {
        if value.is_empty() || !is_valid_tempo(value) {
            errors.push(AbcError::new(line, 1, format!("invalid tempo `Q:{value}`")));
        } else {
            self.tempo_seen = true;
        }
    }
}

fn push_non_empty(
    target: &mut Vec<String>,
    value: &str,
    key: char,
    line: usize,
    errors: &mut Vec<AbcError>,
) {
    if value.is_empty() {
        errors.push(AbcError::new(
            line,
            1,
            format!("ABC header field `{key}:` must not be empty"),
        ));
    } else {
        target.push(value.to_owned());
    }
}

fn set_non_empty(
    target: &mut Option<String>,
    value: &str,
    key: char,
    line: usize,
    errors: &mut Vec<AbcError>,
) {
    if value.is_empty() {
        errors.push(AbcError::new(
            line,
            1,
            format!("ABC header field `{key}:` must not be empty"),
        ));
    } else {
        *target = Some(value.to_owned());
    }
}

fn finish_head(
    builder: HeadBuilder,
    key_accidentals: [i8; LETTERS_IN_OCTAVE],
    body_start: usize,
    key_line: usize,
    mut errors: Vec<AbcError>,
) -> Result<(AbcHead, usize), Vec<AbcError>> {
    validate_required(&builder, key_line, &mut errors);
    if !errors.is_empty() {
        return Err(errors);
    }
    let meter = builder.meter.unwrap_or(DEFAULT_METER);
    let unit_length = builder
        .unit_length
        .unwrap_or_else(|| default_unit_for_meter(meter));
    let head = AbcHead {
        title: builder.titles.into_iter().next().unwrap_or_default(),
        author: builder.author,
        origin: builder.origin,
        source: builder.source.unwrap_or_default(),
        transcriber: builder.transcriber.unwrap_or_default(),
        meter,
        unit_length,
        key_accidentals,
    };
    Ok((head, body_start))
}

fn validate_required(builder: &HeadBuilder, key_line: usize, errors: &mut Vec<AbcError>) {
    if !builder.reference_seen {
        errors.push(AbcError::new(key_line, 1, "missing required `X:` field"));
    }
    if builder.titles.is_empty() {
        errors.push(AbcError::new(key_line, 1, "missing required `T:` field"));
    }
    if builder.author.is_none() && builder.origin.is_none() {
        errors.push(AbcError::new(
            key_line,
            1,
            "missing required author or country (`C:` or `O:`)",
        ));
    }
    if builder.source.is_none() {
        errors.push(AbcError::new(
            key_line,
            1,
            "missing required `S:` field (print with page or number)",
        ));
    }
    if builder.transcriber.is_none() {
        errors.push(AbcError::new(
            key_line,
            1,
            "missing required `Z:` field (who wrote the notes down)",
        ));
    }
}

fn default_unit_for_meter(meter: Ratio) -> Ratio {
    let lhs = u128::from(meter.num) * u128::from(LONG_UNIT_METER_DEN);
    let rhs = u128::from(LONG_UNIT_METER_NUM) * u128::from(meter.den);
    if lhs >= rhs {
        DEFAULT_UNIT_LONG
    } else {
        DEFAULT_UNIT_SHORT
    }
}
