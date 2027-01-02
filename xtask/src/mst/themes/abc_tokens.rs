//! Low-level cursor and token helpers for the ABC body parser.

use super::abc_fields::Ratio;
use super::abc_head::AbcError;

const UPPERCASE_OCTAVE: i16 = 4;
const LOWERCASE_OCTAVE: i16 = 5;
const BEATS_PER_WHOLE: u64 = 4;

pub(super) struct Cursor<'a> {
    pub line: usize,
    pub column: usize,
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl<'a> Cursor<'a> {
    pub(super) fn new(line: usize, text: &'a str) -> Self {
        Self {
            line,
            column: 1,
            chars: text.chars().peekable(),
        }
    }

    pub(super) fn peek(&mut self) -> Option<char> {
        self.chars.peek().copied()
    }

    pub(super) fn advance(&mut self) -> Option<char> {
        let ch = self.chars.next()?;
        self.column += 1;
        Some(ch)
    }
}

pub(super) fn parse_accidental(cursor: &mut Cursor<'_>, errors: &mut Vec<AbcError>) -> Option<i8> {
    let start_col = cursor.column;
    match cursor.peek()? {
        '^' => {
            cursor.advance();
            if cursor.peek() == Some('^') {
                cursor.advance();
                Some(2)
            } else {
                Some(1)
            }
        }
        '_' => {
            cursor.advance();
            if cursor.peek() == Some('_') {
                cursor.advance();
                Some(-2)
            } else {
                Some(-1)
            }
        }
        '=' => {
            cursor.advance();
            if matches!(cursor.peek(), Some('^' | '_' | '=')) {
                errors.push(AbcError::new(
                    cursor.line,
                    start_col,
                    "invalid accidental combination",
                ));
            }
            Some(0)
        }
        _ => None,
    }
}

pub(super) fn parse_octave_shift(cursor: &mut Cursor<'_>) -> i16 {
    let mut shift = 0i16;
    while let Some(ch) = cursor.peek() {
        match ch {
            '\'' => shift += 1,
            ',' => shift -= 1,
            _ => break,
        }
        cursor.advance();
    }
    shift
}

pub(super) fn parse_length(cursor: &mut Cursor<'_>, unit_length: Ratio) -> Result<f64, AbcError> {
    let start_col = cursor.column;
    let num_part = parse_digits(cursor);
    let mut slash_count = 0u32;
    while cursor.peek() == Some('/') {
        cursor.advance();
        slash_count += 1;
    }
    let den_part = if slash_count > 0 {
        parse_digits(cursor)
    } else {
        None
    };

    let factor = length_factor(num_part, slash_count, den_part)
        .ok_or_else(|| AbcError::new(cursor.line, start_col, "invalid note length"))?;
    let whole_fraction = unit_length
        .mul(factor)
        .ok_or_else(|| AbcError::new(cursor.line, start_col, "note length overflows"))?;
    Ok(whole_fraction.as_f64() * BEATS_PER_WHOLE as f64)
}

fn length_factor(num_part: Option<u64>, slash_count: u32, den_part: Option<u64>) -> Option<Ratio> {
    if slash_count == 0 {
        let num = num_part.unwrap_or(1);
        return (num >= 1).then(|| Ratio::new(num, 1)).flatten();
    }
    let num = num_part.unwrap_or(1);
    if num == 0 {
        return None;
    }
    let den = match den_part {
        Some(value) if value >= 1 => value,
        Some(_) => return None,
        None => 1u64.checked_shl(slash_count)?,
    };
    Ratio::new(num, den)
}

fn parse_digits(cursor: &mut Cursor<'_>) -> Option<u64> {
    let mut digits = String::new();
    while let Some(ch) = cursor.peek().filter(char::is_ascii_digit) {
        digits.push(ch);
        cursor.advance();
    }
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u64>().ok()
    }
}

pub(super) fn note_letter(ch: char) -> (usize, i16) {
    let octave = if ch.is_ascii_uppercase() {
        UPPERCASE_OCTAVE
    } else {
        LOWERCASE_OCTAVE
    };
    let letter = match ch.to_ascii_uppercase() {
        'C' => 0,
        'D' => 1,
        'E' => 2,
        'F' => 3,
        'G' => 4,
        'A' => 5,
        'B' => 6,
        _ => 0,
    };
    (letter, octave)
}

pub(super) fn letter_semitone(letter: usize) -> i16 {
    const OFFSETS: [i16; 7] = [0, 2, 4, 5, 7, 9, 11];
    OFFSETS[letter]
}
