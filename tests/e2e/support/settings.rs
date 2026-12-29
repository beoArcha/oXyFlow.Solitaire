//! Reading and changing the rows of the Settings screen as they are drawn.

use oxysol_tui::caps::ColorDepth;
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::theme::{Theme, ThemeId, Token};
use ratatui::buffer::Cell;
use ratatui::style::Color;

use super::harness::Harness;
use super::play::Hand;

/// The signs of the focused row and around its value, in Unicode and in ASCII.
const MARKERS: [char; 2] = ['►', '>'];
const BACK_ARROWS: [char; 2] = ['◄', '<'];

/// Where the dots between a label and its value begin.
const LEADER: &str = " ..";

/// The column right of every list that has the preview beside it at 100 columns.
const LIST_END: u16 = 42;

/// A drawn row: its label, its value without arrows, and whether it has the focus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) label: String,
    pub(crate) value: String,
    pub(crate) focused: bool,
}

fn strip_changed_mark(label: &str) -> &str {
    let trimmed = label.trim_start();
    trimmed
        .strip_prefix("• ")
        .or_else(|| trimmed.strip_prefix("* "))
        .unwrap_or(trimmed)
        .trim_start()
}

fn read_row(line: &str) -> Option<Row> {
    let (label, rest) = line.split_once(LEADER)?;
    let label = strip_changed_mark(label);
    let rest = rest.trim_start_matches('.').trim_start();
    let value = rest.strip_prefix(BACK_ARROWS).unwrap_or(rest).trim_start();
    let value = value.trim_end().trim_end_matches(['█', '░']).trim_end();
    let value = value.split("  ").next().unwrap_or_default().trim_end();
    Some(Row {
        label: label.trim_start_matches(MARKERS).trim_start().to_owned(),
        value: value.trim_end_matches(MARKERS).trim_end().to_owned(),
        focused: label.starts_with(MARKERS),
    })
}

/// The rows the active tab shows, from top to bottom.
pub(crate) fn rows(h: &mut Harness) -> Vec<Row> {
    h.lines().iter().filter_map(|line| read_row(line)).collect()
}

/// The labels of [`rows`].
pub(crate) fn labels(h: &mut Harness) -> Vec<String> {
    rows(h).into_iter().map(|row| row.label).collect()
}

/// The label of the focused row.
pub(crate) fn focused_row(h: &mut Harness) -> Option<String> {
    let row = rows(h).into_iter().find(|row| row.focused)?;
    Some(row.label)
}

/// The value the row `label` shows.
pub(crate) fn value(h: &mut Harness, label: &str) -> String {
    let row = rows(h).into_iter().find(|row| row.label == label);
    row.expect("the tab shows the row").value
}

/// Opens Settings from the main menu on `tab`.
pub(crate) fn open_settings(h: &mut Harness, tab: &str) {
    h.click_on("Settings");
    show_tab(h, tab);
}

/// Shows `tab` of the open Settings screen.
pub(crate) fn show_tab(h: &mut Harness, tab: &str) {
    h.press_until(KeyCode::Tab, |h| active_tab(h) == tab);
}

/// The tab between the square brackets of the tab bar.
pub(crate) fn active_tab(h: &mut Harness) -> String {
    let bar = h.lines().into_iter().find(|line| line.contains(" │ "));
    let bar = bar.expect("the screen has a tab bar");
    let (_, rest) = bar.split_once('[').expect("a tab is active");
    let (tab, _) = rest.split_once(']').expect("the name ends");
    tab.to_owned()
}

/// Moves the focus down to the row `label`.
pub(crate) fn focus_row(h: &mut Harness, label: &str) {
    h.press_until(KeyCode::Down, |h| focused_row(h).as_deref() == Some(label));
}

/// Clicks the label of the row `label`.
pub(crate) fn click_row(h: &mut Harness, label: &str) {
    h.click_on(&format!("{label}{LEADER}"));
}

/// The color of the text of the row `label`.
pub(crate) fn ink(h: &mut Harness, label: &str) -> Color {
    let cell = h.find(&format!("{label}{LEADER}")).expect("the row shows");
    h.buffer()[cell].fg
}

/// The color of muted text in the theme and at the color depth a harness starts with.
pub(crate) fn muted() -> Color {
    Theme::new(ThemeId::Dark, ColorDepth::TrueColor).color(Token::TextMuted)
}

/// The colors of the tab bar, letter and ground of each cell.
pub(crate) fn bar_colors(h: &mut Harness) -> Vec<(Color, Color)> {
    let (_, row) = h.find(" │ ").expect("the screen has a tab bar");
    let buffer = h.buffer();
    let columns = 0..buffer.area.width;
    let cells = columns.map(|column| &buffer[(column, row)]);
    cells.map(|cell| (cell.fg, cell.bg)).collect()
}

/// The drawn line of the row `label`.
pub(crate) fn row_line(h: &mut Harness, label: &str) -> String {
    let (_, row) = h.find(&format!("{label}{LEADER}")).expect("the row shows");
    h.lines().swap_remove(usize::from(row))
}

/// The first cell with `sign` right of the label of the row `label`.
pub(crate) fn row_cell(h: &mut Harness, label: &str, sign: char) -> (u16, u16) {
    sign_cell(h, label, &[sign])
}

fn sign_cell(h: &mut Harness, label: &str, signs: &[char]) -> (u16, u16) {
    let (start, row) = h.find(&format!("{label}{LEADER}")).expect("the row shows");
    let line = &h.lines()[usize::from(row)];
    let after_label = usize::from(start) + label.chars().count();
    let mut cells = line.chars().enumerate().skip(after_label);
    let found = cells.find(|(_, sign)| signs.contains(sign));
    let (column, _) = found.expect("the row has the sign");
    (u16::try_from(column).expect("the row is short"), row)
}

/// The cells of the preview beside the list, between its title and its captions.
pub(crate) fn preview(h: &mut Harness) -> Vec<Cell> {
    let (_, top) = h.find("Preview").expect("the tab has a preview");
    let (_, bottom) = h.find("carried").expect("the preview has captions");
    let buffer = h.buffer();
    (top..bottom)
        .flat_map(|row| (LIST_END..buffer.area.width).map(move |column| (column, row)))
        .map(|cell| buffer[cell].clone())
        .collect()
}

impl Hand {
    /// Takes the next value of the row `label`, or the one before: by the arrow keys, or by a click
    /// on the arrow beside the value.
    pub(crate) fn step(self, h: &mut Harness, label: &str, forward: bool) {
        focus_row(h, label);
        if self == Self::Keys {
            h.press(if forward {
                KeyCode::Right
            } else {
                KeyCode::Left
            });
            return;
        }
        let signs = if forward { MARKERS } else { BACK_ARROWS };
        let (column, row) = sign_cell(h, label, &signs);
        h.click(column, row);
    }
}
