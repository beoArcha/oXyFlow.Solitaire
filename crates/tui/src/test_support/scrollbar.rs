//! The scroll bar of a screen as its tests read it: the column and the cells of the thumb and the
//! groove, with the harness setup and the wheel input those tests share.

use ratatui::crossterm::event::{KeyModifiers, MouseEvent, MouseEventKind};

use crate::app::Screen;
use crate::caps::TerminalCaps;
use crate::input::Input;
use crate::screens::Effect;
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;

use super::Harness;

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
                let pos = line.chars().position(|ch| ch == thumb || ch == groove)?;
                u16::try_from(pos).ok()
            }
            Self::WithoutPane => {
                let trimmed = line.trim_end();
                let last = trimmed.chars().last()?;
                if last != thumb && last != groove {
                    return None;
                }
                u16::try_from(trimmed.chars().count().saturating_sub(1)).ok()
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

/// The column the scroll bar of `h` is drawn in, if the frame shows one.
pub fn bar_x(h: &mut Harness, glyphs: (char, char), frame: BarFrame) -> Option<u16> {
    bar_x_in(&frame.lines(h), glyphs, frame)
}

/// [`bar_x`] for lines that were not drawn by a [`Harness`].
pub fn bar_x_in(lines: &[String], glyphs: (char, char), frame: BarFrame) -> Option<u16> {
    lines.iter().find_map(|line| frame.column_in(line, glyphs))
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
    lines
        .iter()
        .enumerate()
        .filter_map(|(row, line)| {
            let ch = line.chars().nth(usize::from(x))?;
            (ch == thumb || ch == groove)
                .then(|| u16::try_from(row).ok().map(|r| (r, ch)))
                .flatten()
        })
        .collect()
}
