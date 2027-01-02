//! Parser for the constrained ABC notation used by theme files.

use std::collections::HashMap;

use super::abc_head::{AbcError, AbcHead, is_plain_comment, parse_head};
use super::abc_tokens::{
    Cursor, letter_semitone, note_letter, parse_accidental, parse_length, parse_octave_shift,
};

const MIN_THEME_NOTES: usize = 2;
const MAX_THEME_NOTES: usize = 1024;
const MAX_MIDI_PITCH: i16 = 127;
const SEMITONES_PER_OCTAVE: i16 = 12;

/// A single sounding note from a theme after repeat expansion and accidental resolution.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ThemeNote {
    pub pitch: u8,
    pub beats: f64,
}

/// A parsed theme file: its header metadata and expanded sounding notes.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Theme {
    pub head: AbcHead,
    pub notes: Vec<ThemeNote>,
}

/// Parses an `.abc` theme file, rejecting any sign outside the supported subset.
pub(super) fn parse_abc(text: &str) -> Result<Theme, Vec<AbcError>> {
    let lines: Vec<&str> = text.lines().collect();
    let (head, body_start) = parse_head(&lines)?;
    let mut parser = BodyParser::new(&head);

    for (offset, raw) in lines[body_start..].iter().enumerate() {
        parser.parse_line(body_start + offset + 1, raw);
    }
    let notes = parser.finish(lines.len().max(1))?;
    if notes.len() < MIN_THEME_NOTES {
        return Err(vec![AbcError::new(
            body_start + 1,
            1,
            format!(
                "theme needs at least {MIN_THEME_NOTES} sounding notes, found {}",
                notes.len()
            ),
        )]);
    }
    Ok(Theme { head, notes })
}

struct BodyParser<'a> {
    head: &'a AbcHead,
    bar_accidentals: HashMap<(usize, i16), i8>,
    notes: Vec<ThemeNote>,
    repeat_start: usize,
    repeat_open: bool,
    errors: Vec<AbcError>,
}

impl<'a> BodyParser<'a> {
    fn new(head: &'a AbcHead) -> Self {
        Self {
            head,
            bar_accidentals: HashMap::new(),
            notes: Vec::new(),
            repeat_start: 0,
            repeat_open: false,
            errors: Vec::new(),
        }
    }

    fn parse_line(&mut self, line_no: usize, raw: &str) {
        let trimmed = raw.trim();
        if trimmed.is_empty() || is_plain_comment(trimmed) {
            return;
        }
        if trimmed.starts_with("%%") {
            self.errors.push(AbcError::new(
                line_no,
                1,
                format!("unsupported ABC directive `{trimmed}`"),
            ));
            return;
        }
        let mut cursor = Cursor::new(line_no, raw);
        while let Some(ch) = cursor.peek() {
            if ch.is_whitespace() {
                cursor.advance();
                continue;
            }
            self.parse_token(&mut cursor);
        }
    }

    fn parse_token(&mut self, cursor: &mut Cursor<'_>) {
        let Some(ch) = cursor.peek() else {
            return;
        };
        match ch {
            '|' | ':' | '[' => self.parse_bar_or_repeat(cursor),
            '^' | '_' | '=' | 'A'..='G' | 'a'..='g' => self.parse_note(cursor),
            'z' => self.parse_rest(cursor),
            _ => {
                let col = cursor.column;
                cursor.advance();
                self.errors.push(AbcError::new(
                    cursor.line,
                    col,
                    format!("unsupported ABC sign `{ch}`"),
                ));
            }
        }
    }

    fn parse_bar_or_repeat(&mut self, cursor: &mut Cursor<'_>) {
        let start_col = cursor.column;
        let ch = cursor.advance().unwrap_or('|');
        match (ch, cursor.peek()) {
            ('|', Some(':')) => {
                cursor.advance();
                self.open_repeat();
            }
            ('|', Some('|' | ']')) | ('[', Some('|')) => {
                cursor.advance();
                self.bar_accidentals.clear();
            }
            ('|', _) => self.bar_accidentals.clear(),
            (':', Some(':')) => {
                cursor.advance();
                self.close_repeat(start_col, cursor.line);
                self.open_repeat();
            }
            (':', Some('|')) => {
                cursor.advance();
                self.close_repeat(start_col, cursor.line);
            }
            _ => self.errors.push(AbcError::new(
                cursor.line,
                start_col,
                format!("unsupported ABC sign `{ch}`"),
            )),
        }
    }

    fn open_repeat(&mut self) {
        self.bar_accidentals.clear();
        self.repeat_start = self.notes.len();
        self.repeat_open = true;
    }

    fn close_repeat(&mut self, col: usize, line: usize) {
        self.bar_accidentals.clear();
        let slice_len = self.notes.len().saturating_sub(self.repeat_start);
        if self.notes.len().saturating_add(slice_len) > MAX_THEME_NOTES {
            self.errors.push(AbcError::new(
                line,
                col,
                format!("expanded theme exceeds {MAX_THEME_NOTES} notes"),
            ));
        } else if slice_len > 0 {
            let copy = self.notes[self.repeat_start..].to_vec();
            self.notes.extend(copy);
        }
        self.repeat_start = self.notes.len();
        self.repeat_open = false;
    }

    fn parse_note(&mut self, cursor: &mut Cursor<'_>) {
        let start_col = cursor.column;
        let explicit = parse_accidental(cursor, &mut self.errors);
        let Some(letter_ch) = cursor.peek().filter(|c| matches!(c, 'A'..='G' | 'a'..='g')) else {
            self.errors.push(AbcError::new(
                cursor.line,
                start_col,
                "accidental must precede a note letter (`A`-`G` or `a`-`g`)",
            ));
            return;
        };
        cursor.advance();
        let (letter, base_octave) = note_letter(letter_ch);
        let octave = base_octave + parse_octave_shift(cursor);
        let beats = match parse_length(cursor, self.head.unit_length) {
            Ok(beats) => beats,
            Err(err) => {
                self.errors.push(err);
                return;
            }
        };
        let semitone_offset = self.resolve_accidental(letter, octave, explicit);
        let midi =
            (octave + 1) * SEMITONES_PER_OCTAVE + letter_semitone(letter) + semitone_offset as i16;
        if !(0..=MAX_MIDI_PITCH).contains(&midi) {
            self.errors.push(AbcError::new(
                cursor.line,
                start_col,
                format!("note pitch is out of MIDI range 0..={MAX_MIDI_PITCH}"),
            ));
            return;
        }
        self.push_note(
            ThemeNote {
                pitch: midi as u8,
                beats,
            },
            cursor.line,
            start_col,
        );
    }

    fn resolve_accidental(&mut self, letter: usize, octave: i16, explicit: Option<i8>) -> i8 {
        if let Some(acc) = explicit {
            self.bar_accidentals.insert((letter, octave), acc);
            acc
        } else {
            self.bar_accidentals
                .get(&(letter, octave))
                .copied()
                .unwrap_or(self.head.key_accidentals[letter])
        }
    }

    fn parse_rest(&mut self, cursor: &mut Cursor<'_>) {
        cursor.advance();
        if let Err(err) = parse_length(cursor, self.head.unit_length) {
            self.errors.push(err);
        }
    }

    fn push_note(&mut self, note: ThemeNote, line: usize, col: usize) {
        if self.notes.len() >= MAX_THEME_NOTES {
            self.errors.push(AbcError::new(
                line,
                col,
                format!("expanded theme exceeds {MAX_THEME_NOTES} notes"),
            ));
            return;
        }
        self.notes.push(note);
    }

    fn finish(mut self, last_line: usize) -> Result<Vec<ThemeNote>, Vec<AbcError>> {
        if self.repeat_open {
            self.errors
                .push(AbcError::new(last_line, 1, "unclosed repeat marker `|:`"));
        }
        if self.errors.is_empty() {
            Ok(self.notes)
        } else {
            Err(self.errors)
        }
    }
}
