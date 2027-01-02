//! Pictures of a scene put together from drawings while the game is compiled, for a scene in which
//! the same things move through many pictures.

use super::CelebrationFrame;

const COLUMNS: usize = 41;
const ROWS: usize = 9;
/// The longest mark of WGL4 in UTF-8.
const MARK_BYTES: usize = 3;
const BLANK: [u8; MARK_BYTES] = [b' ', 0, 0];

/// One thing in a scene, in both drawing modes, with the cell of its top left corner. A blank is
/// see-through.
#[derive(Clone, Copy)]
pub(super) struct Drawing {
    pub(super) column: usize,
    pub(super) row: usize,
    pub(super) unicode: &'static [&'static str],
    pub(super) ascii: &'static [&'static str],
}

impl Drawing {
    pub(super) const fn at(self, column: usize, row: usize) -> Self {
        Self {
            column,
            row,
            ..self
        }
    }
}

/// The marks of one picture in UTF-8. A drawing that leaves the picture does not compile.
#[derive(Clone, Copy)]
pub(super) struct Picture {
    marks: [[[u8; MARK_BYTES]; COLUMNS]; ROWS],
    unicode: bool,
}

impl Picture {
    pub(super) const fn empty(unicode: bool) -> Self {
        Self {
            marks: [[BLANK; COLUMNS]; ROWS],
            unicode,
        }
    }

    /// The picture with `drawing` over it.
    pub(super) const fn with(mut self, drawing: Drawing) -> Self {
        let lines = if self.unicode {
            drawing.unicode
        } else {
            drawing.ascii
        };
        let mut line = 0;
        while line < lines.len() {
            self = self.with_line(drawing.column, drawing.row + line, lines[line].as_bytes());
            line += 1;
        }
        self
    }

    const fn with_line(mut self, column: usize, row: usize, line: &[u8]) -> Self {
        let mut column = column;
        let mut start = 0;
        while start < line.len() {
            let length = mark_length(line[start]);
            if line[start] != b' ' {
                self.marks[row][column] = mark_at(line, start, length);
            }
            start += length;
            column += 1;
        }
        self
    }
}

/// The bytes of a mark in UTF-8, told by its first byte.
const fn mark_length(first: u8) -> usize {
    match first {
        0..0x80 => 1,
        0x80..0xE0 => 2,
        _ => 3,
    }
}

const fn mark_at(line: &[u8], start: usize, length: usize) -> [u8; MARK_BYTES] {
    let mut mark = [0; MARK_BYTES];
    let mut byte = 0;
    while byte < length {
        mark[byte] = line[start + byte];
        byte += 1;
    }
    mark
}

const fn row_length(row: &[[u8; MARK_BYTES]; COLUMNS]) -> usize {
    let mut length = 0;
    let mut column = 0;
    while column < COLUMNS {
        length += mark_length(row[column][0]);
        column += 1;
    }
    length
}

pub(super) const fn text_length(pictures: &[Picture]) -> usize {
    let mut length = 0;
    let mut row = 0;
    while row < pictures.len() * ROWS {
        length += row_length(&pictures[row / ROWS].marks[row % ROWS]);
        row += 1;
    }
    length
}

/// All rows of all pictures, one after another.
pub(super) const fn text<const LENGTH: usize>(pictures: &[Picture]) -> [u8; LENGTH] {
    let mut text = [0; LENGTH];
    let mut end = 0;
    let mut cell = 0;
    while cell < pictures.len() * ROWS * COLUMNS {
        let row = cell / COLUMNS;
        let mark = pictures[row / ROWS].marks[row % ROWS][cell % COLUMNS];
        let mut byte = 0;
        while byte < mark_length(mark[0]) {
            text[end] = mark[byte];
            end += 1;
            byte += 1;
        }
        cell += 1;
    }
    text
}

/// Cuts the result of [`text`] back into the rows of each picture.
pub(super) const fn lines<const COUNT: usize>(
    pictures: &[Picture; COUNT],
    text: &'static [u8],
) -> [[&'static str; ROWS]; COUNT] {
    let mut lines = [[""; ROWS]; COUNT];
    let mut rest = text;
    let mut row = 0;
    while row < COUNT * ROWS {
        let (line, after) = rest.split_at(row_length(&pictures[row / ROWS].marks[row % ROWS]));
        if let Ok(line) = std::str::from_utf8(line) {
            lines[row / ROWS][row % ROWS] = line;
        }
        rest = after;
        row += 1;
    }
    lines
}

pub(super) const fn frames<const COUNT: usize>(
    unicode: &'static [[&'static str; ROWS]; COUNT],
    ascii: &'static [[&'static str; ROWS]; COUNT],
) -> [CelebrationFrame; COUNT] {
    let mut frames = [CelebrationFrame {
        unicode: &[],
        ascii: &[],
    }; COUNT];
    let mut index = 0;
    while index < COUNT {
        frames[index] = CelebrationFrame {
            unicode: &unicode[index],
            ascii: &ascii[index],
        };
        index += 1;
    }
    frames
}

/// The `$count` frames of a scene, from a `const fn(unicode: bool) -> [Picture; $count]`.
macro_rules! frames_of {
    ($pictures:path, $count:expr) => {{
        use $crate::celebration::stage::{Picture, frames, lines, text, text_length};

        const UNICODE: [Picture; $count] = $pictures(true);
        const ASCII: [Picture; $count] = $pictures(false);
        const UNICODE_TEXT: [u8; text_length(&UNICODE)] = text(&UNICODE);
        const ASCII_TEXT: [u8; text_length(&ASCII)] = text(&ASCII);
        const UNICODE_LINES: [[&str; 9]; $count] = lines(&UNICODE, &UNICODE_TEXT);
        const ASCII_LINES: [[&str; 9]; $count] = lines(&ASCII, &ASCII_TEXT);
        frames(&UNICODE_LINES, &ASCII_LINES)
    }};
}
pub(super) use frames_of;
