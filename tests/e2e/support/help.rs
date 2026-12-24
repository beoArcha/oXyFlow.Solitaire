//! Reading the help window, centred or docked, as it is drawn.

use std::ops::Range;

use oxysol_tui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};
use ratatui::layout::Rect;

use super::harness::Harness;

/// The columns of the scroll bar and of the border at its right.
const BAR_AND_BORDER: u16 = 2;

/// More pages than any text of the window has.
const MOST_PAGES: usize = 20;

/// How the title starts: without the focus of a docked window and with it, and where the rules were
/// asked for directly.
const TITLES: [&str; 3] = ["╔ Help", "╔ ► Help", "╔ How to play"];

/// The names of the tabs, in their order.
pub(crate) const TABS: [&str; 3] = ["Keys", "Rules", "Command line"];

/// The place of the window with its border.
pub(crate) fn window(h: &mut Harness) -> Rect {
    let lines = h.lines();
    let is_top = |line: &String| TITLES.iter().any(|title| line.contains(title));
    let top = lines.iter().position(is_top).expect("the window is open");
    let byte = lines[top].rfind("╔ ").expect("it has a corner");
    let left = lines[top][..byte].chars().count();
    let at = |row: usize, sign: char| {
        let columns = lines[row].chars().enumerate().skip(left);
        columns
            .filter(|cell| cell.1 == sign)
            .map(|cell| cell.0)
            .next()
    };
    let right = at(top, '╗').expect("the title ends");
    let bottom = (top..lines.len()).find(|row| lines[*row].chars().nth(left) == Some('╚'));
    let bottom = bottom.expect("the window ends");
    let [x, y, right, bottom] =
        [left, top, right, bottom].map(|edge| u16::try_from(edge).expect("the screen is small"));
    Rect::new(x, y, right - x + 1, bottom - y + 1)
}

/// The lines inside the border.
fn inside(h: &mut Harness) -> Vec<String> {
    let window = window(h);
    let rows = usize::from(window.y + 1)..usize::from(window.bottom() - 1);
    let columns = usize::from(window.width - 2);
    let lines = h.lines().into_iter().enumerate();
    lines
        .filter(|(row, _)| rows.contains(row))
        .map(|(_, line)| {
            let cells = line.chars().skip(usize::from(window.x + 1));
            cells.take(columns).collect()
        })
        .collect()
}

/// The first and the last visible line and the count of all, as the window names them.
pub(crate) fn position(h: &mut Harness) -> (usize, usize, usize) {
    let lines = inside(h);
    let found = lines.iter().rev().find_map(|line| read_position(line));
    found.expect("the window names the visible lines")
}

fn read_position(line: &str) -> Option<(usize, usize, usize)> {
    let (range, total) = line.rsplit_once(" / ")?;
    let (from, to) = range.rsplit(' ').next()?.split_once('-')?;
    let total = total.trim().parse().ok()?;
    Some((from.parse().ok()?, to.parse().ok()?, total))
}

/// The visible lines of the text, without the scroll bar. A heading that would stand alone at the
/// end of the page is not drawn, and the window does not count it.
pub(crate) fn text(h: &mut Harness) -> Vec<String> {
    let (from, to, _) = position(h);
    let lines = inside(h);
    let is_docked = !lines[0].contains('[');
    let rows_above = if is_docked || tab(h) == "Rules" { 2 } else { 1 };
    let shown = lines.iter().skip(rows_above).take(to + 1 - from);
    shown
        .map(|line| line.trim_end_matches(['█', '░', ' ']).to_owned())
        .collect()
}

/// Every line of the text, read page by page. The pages overlap, and the later one counts: the last
/// row of a page does not show a heading.
pub(crate) fn whole_text(h: &mut Harness) -> Vec<String> {
    h.press(KeyCode::Home);
    let mut all = Vec::new();
    for _ in 0..MOST_PAGES {
        let (from, to, total) = position(h);
        let page = text(h);
        assert!(from <= all.len() + 1, "a page is left out");
        all.truncate(from - 1);
        all.extend(page);
        if to == total {
            break;
        }
        h.press(KeyCode::PageDown);
    }
    assert_eq!(all.len(), position(h).2, "the pages reach the end");
    all
}

/// The tab that is shown, by its brackets or, in a docked window, between its arrows.
pub(crate) fn tab(h: &mut Harness) -> &'static str {
    let lines = inside(h);
    let is_shown = |tab: &&&str| {
        lines[0].contains(&format!("[{tab}]")) || lines[0].contains(&format!("◄ {tab} ►"))
    };
    TABS.iter().find(is_shown).expect("the window has tabs")
}

/// The game whose rules are shown.
pub(crate) fn game(h: &mut Harness) -> String {
    let row = inside(h).swap_remove(1);
    let name = match row.split_once('[') {
        Some((_, rest)) => rest.split(']').next(),
        None => Some(row.trim_matches([' ', '◄', '►'])),
    };
    name.expect("the name ends").to_owned()
}

/// Clicks the arrow at the left or the right end of the top `row` inside the window.
pub(crate) fn click_arrow(h: &mut Harness, row: u16, forward: bool) {
    let window = window(h);
    let line = inside(h).swap_remove(usize::from(row));
    let sign = if forward { '►' } else { '◄' };
    let column = line.chars().position(|cell| cell == sign);
    let column = column.and_then(|column| u16::try_from(column).ok());
    h.click(
        window.x + 1 + column.expect("the row has arrows"),
        window.y + 1 + row,
    );
}

/// The column of the scroll bar and its rows.
fn scroll_bar(h: &mut Harness) -> (u16, Range<u16>) {
    let window = window(h);
    let column = window.right() - BAR_AND_BORDER;
    let buffer = h.buffer();
    let is_bar = |row: &u16| ["█", "░"].contains(&buffer[(column, *row)].symbol());
    let rows: Vec<u16> = (window.y..window.bottom()).filter(is_bar).collect();
    let (Some(first), Some(last)) = (rows.first(), rows.last()) else {
        return (column, 0..0);
    };
    (column, *first..last + 1)
}

/// Asserts that the text of the open window scrolls by every key and by the wheel, and stops at
/// both ends.
pub(crate) fn assert_scrolls(h: &mut Harness) {
    h.press(KeyCode::End);
    let (last, end, total) = position(h);
    assert!(last > 1 && end == total);
    h.press(KeyCode::Home);
    for (key, first) in [
        (KeyCode::Up, 1),
        (KeyCode::Down, 2),
        (KeyCode::Up, 1),
        (KeyCode::End, last),
        (KeyCode::Down, last),
        (KeyCode::PageDown, last),
        (KeyCode::Home, 1),
        (KeyCode::PageUp, 1),
    ] {
        let before = text(h);
        let start = position(h).0;
        h.press(key);
        assert_eq!(position(h).0, first, "{key:?}");
        assert_eq!(text(h) == before, start == first, "{key:?}");
    }
    h.press(KeyCode::PageDown);
    assert!(position(h).0 > 2);
    h.press(KeyCode::PageUp);
    assert_eq!(position(h).0, 1);

    let window = window(h);
    let cell = (window.x + 3, window.y + 5);
    h.mouse(MouseEventKind::ScrollDown, cell);
    assert!(position(h).0 > 1);
    h.mouse(MouseEventKind::ScrollUp, cell);
    assert_eq!(position(h).0, 1);
}

/// Drags the scroll thumb from the top of the bar `rows` down and lets it go.
pub(crate) fn drag_thumb(h: &mut Harness, rows: u16) {
    let (column, bar) = scroll_bar(h);
    let left = MouseButton::Left;
    h.mouse(MouseEventKind::Down(left), (column, bar.start));
    h.mouse(MouseEventKind::Drag(left), (column, bar.start + rows));
    h.mouse(MouseEventKind::Up(left), (column, bar.start + rows));
}

/// Asserts that a click on the scroll bar turns a page and dragging its thumb scrolls.
pub(crate) fn assert_scroll_bar_works(h: &mut Harness) {
    h.press(KeyCode::Home);
    let total = position(h).2;
    let (column, rows) = scroll_bar(h);
    h.click(column, rows.end - 1);
    assert!(position(h).0 > 1);
    h.press(KeyCode::Home);
    let left = MouseButton::Left;
    h.mouse(MouseEventKind::Down(left), (column, rows.start));
    h.mouse(MouseEventKind::Drag(left), (column, rows.end - 1));
    assert_eq!(position(h).1, total);
    h.mouse(MouseEventKind::Drag(left), (column, rows.start));
    h.mouse(MouseEventKind::Up(left), (column, rows.start));
    assert_eq!(position(h).0, 1);
}
