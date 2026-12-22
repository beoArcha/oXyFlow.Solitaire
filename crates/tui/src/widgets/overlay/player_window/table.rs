//! The table of the pieces as text: its cells, the width of every column and one line of it.

use std::time::Duration;

use super::PieceRow;
use crate::i18n::t;
use crate::settings::{VALUE_OFF_KEY, VALUE_ON_KEY};

/// Columns of the sign of the chosen piece, the sign of the playing one and the space after them.
pub(super) const SIGN_COLUMNS: usize = 3;
/// Spaces between two columns of the table.
const COLUMN_GAP: &str = "  ";
/// Cells of one table row: title, genre, place, allowed and length.
const COLUMNS: usize = 5;
const SECONDS_PER_MINUTE: u64 = 60;

pub(super) type Cells = [String; COLUMNS];

pub(super) fn columns_of(text: &str) -> usize {
    text.chars().count()
}

/// `1:47` for a piece of 107 seconds.
pub(super) fn clock(time: Duration) -> String {
    let seconds = time.as_secs();
    format!(
        "{}:{:02}",
        seconds / SECONDS_PER_MINUTE,
        seconds % SECONDS_PER_MINUTE
    )
}

pub(super) fn headings() -> Cells {
    [
        "settings.player.title_column",
        "settings.player.genre",
        "settings.row.music_place",
        "settings.player.allowed",
        "settings.player.length",
    ]
    .map(|key| t(key).into_owned())
}

pub(super) fn cells(row: &PieceRow, no_group: &str) -> Cells {
    let group = row
        .group_key
        .map_or_else(|| no_group.to_owned(), |key| t(key).into_owned());
    let allowed = if row.allowed {
        VALUE_ON_KEY
    } else {
        VALUE_OFF_KEY
    };
    [
        row.title.clone(),
        group,
        t(row.place_key).into_owned(),
        t(allowed).into_owned(),
        clock(row.length),
    ]
}

/// The widest cell of every column, headings included.
pub(super) fn column_widths(rows: &[PieceRow]) -> [usize; COLUMNS] {
    let mut widths = headings().map(|heading| columns_of(&heading));
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(cells(row, " ")) {
            *width = (*width).max(columns_of(&cell));
        }
    }
    widths
}

/// One table line: every column padded to its width, the length at its right end.
pub(super) fn table_line(signs: &str, cells: &Cells, widths: &[usize; COLUMNS]) -> String {
    let [title, group, place, allowed, length] = cells;
    let [title_w, group_w, place_w, allowed_w, length_w] = widths;
    let gap = COLUMN_GAP;
    format!(
        "{signs}{title:<title_w$}{gap}{group:<group_w$}{gap}{place:<place_w$}{gap}\
         {allowed:<allowed_w$}{gap}{length:>length_w$}"
    )
}

/// The columns of a whole table line, signs and gaps included.
pub(super) fn table_width(rows: &[PieceRow]) -> usize {
    let gaps = columns_of(COLUMN_GAP) * (COLUMNS - 1);
    SIGN_COLUMNS + column_widths(rows).iter().sum::<usize>() + gaps
}
