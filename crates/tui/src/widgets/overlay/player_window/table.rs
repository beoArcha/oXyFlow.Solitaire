//! The table of the pieces as text: its cells, the width of every column and one line of it.

use std::time::Duration;

use super::PieceRow;
use crate::i18n::t;
use crate::text::{pad_left, pad_right, width as text_width};

const YES_KEY: &str = "common.dialog.yes";
const NO_KEY: &str = "common.dialog.no";

/// Columns of the sign of the chosen piece, the sign of the playing one and the space after them.
pub(super) const SIGN_COLUMNS: usize = 3;
/// Spaces between two columns of the table.
const COLUMN_GAP: &str = "  ";
/// Cells of one table row: title, genre, place, allowed and length.
const COLUMNS: usize = 5;
const SECONDS_PER_MINUTE: u64 = 60;

pub(super) type Cells = [String; COLUMNS];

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
        "settings.player.place",
        "settings.player.allowed",
        "settings.player.length",
    ]
    .map(|key| t(key).into_owned())
}

pub(super) fn cells(row: &PieceRow, no_group: &str) -> Cells {
    let group = row
        .group_key
        .map_or_else(|| no_group.to_owned(), |key| t(key).into_owned());
    let allowed = if row.not_picked.is_none() {
        YES_KEY
    } else {
        NO_KEY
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
    let mut widths = headings().map(|heading| text_width(&heading));
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(cells(row, " ")) {
            *width = (*width).max(text_width(&cell));
        }
    }
    widths
}

/// One table line: every column padded to its width, the length at its right end.
pub(super) fn table_line(signs: &str, cells: &Cells, widths: &[usize; COLUMNS]) -> String {
    let [title, group, place, allowed, length] = cells;
    let [title_w, group_w, place_w, allowed_w, length_w] = widths;
    let texts = [
        pad_right(title, *title_w),
        pad_right(group, *group_w),
        pad_right(place, *place_w),
        pad_right(allowed, *allowed_w),
        pad_left(length, *length_w),
    ];
    format!("{signs}{}", texts.join(COLUMN_GAP))
}

/// The columns of a whole table line, signs and gaps included.
pub(super) fn table_width(rows: &[PieceRow]) -> usize {
    let gaps = text_width(COLUMN_GAP) * (COLUMNS - 1);
    SIGN_COLUMNS + column_widths(rows).iter().sum::<usize>() + gaps
}
