//! The scroll bar of a screen as its tests read it: the column and the cells of the thumb and the
//! groove, with the harness setup and the wheel input those tests share.

use ratatui::crossterm::event::{KeyModifiers, MouseEvent, MouseEventKind};

use crate::action::Screen;
use crate::caps::TerminalCaps;
use crate::input::Input;
use crate::screens::Effect;
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;

use super::{Harness, char_at_cell};
use crate::text;

/// Where the scroll bar of a screen is read from.
#[derive(Clone, Copy)]
pub enum BarFrame {
    /// The whole screen: the bar stands inside a list, so its column is the first bar glyph of a
    /// row.
    Screen,
    /// The screen without the Settings preview pane: the blanked pane ends the rows, so a bar
    /// glyph is the last character of its row.
    WithoutPane,
}

impl BarFrame {
    fn lines(self, h: &mut Harness) -> Vec<String> {
        match self {
            Self::Screen => h.lines(),
            Self::WithoutPane => h.lines_without_pane(),
        }
    }

    fn column_in(self, line: &str, (thumb, groove): (char, char)) -> Option<u16> {
        match self {
            Self::Screen => {
                let byte = line.find([thumb, groove])?;
                u16::try_from(text::width(&line[..byte])).ok()
            }
            Self::WithoutPane => {
                let trimmed = line.trim_end();
                let last = trimmed.chars().last()?;
                if last != thumb && last != groove {
                    return None;
                }
                u16::try_from(text::width(trimmed).saturating_sub(text::char_width(last))).ok()
            }
        }
    }
}

/// A harness whose storage holds `settings`, whose application shows `screen`, on a terminal of
/// `width` by `height` cells.
pub fn open_screen(
    settings: Settings,
    caps: TerminalCaps,
    width: u16,
    height: u16,
    screen: Screen,
) -> Harness {
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, caps, width, height);
    h.app.apply(Effect::Goto(screen));
    h
}

/// Sends a mouse event of `kind` at `column`, `row`: one wheel step or one press.
pub fn wheel(h: &mut Harness, kind: MouseEventKind, column: u16, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

/// The column the scroll bar is drawn in, in lines that were already drawn. The thumb tells it: the
/// ASCII groove is a colon, which the texts above the bar hold too.
pub fn bar_x_in(lines: &[String], (thumb, _): (char, char), frame: BarFrame) -> Option<u16> {
    let column = |line: &String| frame.column_in(line, (thumb, thumb));
    lines.iter().find_map(column)
}

/// The rows of the scroll bar of `h` with the glyph drawn there, top to bottom; empty when the
/// frame shows no bar.
pub fn bar_column(h: &mut Harness, glyphs: (char, char), frame: BarFrame) -> Vec<(u16, char)> {
    bar_column_in(&frame.lines(h), glyphs, frame)
}

/// [`bar_column`] for lines that were not drawn by a [`Harness`].
pub fn bar_column_in(lines: &[String], glyphs: (char, char), frame: BarFrame) -> Vec<(u16, char)> {
    let Some(x) = bar_x_in(lines, glyphs, frame) else {
        return Vec::new();
    };
    let (thumb, groove) = glyphs;
    let cells: Vec<(u16, char)> = lines
        .iter()
        .enumerate()
        .filter_map(|(row, line)| {
            let ch = char_at_cell(line, usize::from(x))?;
            (ch == thumb || ch == groove)
                .then(|| u16::try_from(row).ok().map(|r| (r, ch)))
                .flatten()
        })
        .collect();
    unbroken_run(&cells, thumb)
}

/// The cells of the unbroken run with the `thumb`: the ASCII groove is a colon, which a text in the same
/// column may hold too.
fn unbroken_run(cells: &[(u16, char)], thumb: char) -> Vec<(u16, char)> {
    let runs = cells.chunk_by(|above, below| above.0 + 1 == below.0);
    let with_thumb = |run: &&[(u16, char)]| run.iter().any(|(_, ch)| *ch == thumb);
    runs.into_iter().find(with_thumb).unwrap_or(cells).to_vec()
}
