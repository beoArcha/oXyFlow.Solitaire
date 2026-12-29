//! The key-hint line of a screen and the `Do:` row of the board: a row of segments, where each
//! button is a mouse button and a click runs the same action as its key. The drawn columns of
//! every button are recorded, so the mouse meets the row as it is drawn. The button under the
//! pointer is shown in reverse video, so the hover is visible without color.

use std::ops::Range;

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use crate::action::Action;
#[cfg(test)]
use crate::action::{BoardCommand, Nav};
#[cfg(feature = "dev")]
use crate::click_targets::{Regions, key_name};
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::mouse::contains;
use crate::text::columns_of;
use crate::theme::{Theme, Token};
use crate::view::ViewCtx;

/// One piece of a row: text, and the action a click on it runs when it is a button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub text: String,
    /// Bytes of `text` that name its keys; they are drawn in the key style.
    keys: Range<usize>,
    pub action: Option<Action>,
}

impl Segment {
    /// Text that is shown but does nothing when clicked.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            keys: 0..0,
            action: None,
        }
    }

    /// A button: a click runs `action`.
    pub fn button(action: impl Into<Action>, text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            keys: 0..split_key(&text).0.len(),
            text,
            action: Some(action.into()),
        }
    }

    /// `text` whose bytes `keys` name its keys, and the action a click runs, if any.
    pub fn keyed(text: String, keys: Range<usize>, action: Option<Action>) -> Self {
        Self { text, keys, action }
    }
}

/// A button drawn on the last draw: its action and the columns it covers, `col_start` inclusive
/// and `col_end` exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FooterEntry {
    pub action: Action,
    pub col_start: u16,
    pub col_end: u16,
}

/// The buttons of the last draw of a row, all on `row`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FooterMap {
    pub row: u16,
    pub entries: Vec<FooterEntry>,
}

impl FooterMap {
    /// The action of the button at the cell `(column, row)`, or `None` when the cell misses.
    pub fn action_at(&self, cell: (u16, u16)) -> Option<Action> {
        let (column, row) = cell;
        if row != self.row {
            return None;
        }
        self.entries
            .iter()
            .find(|entry| column >= entry.col_start && column < entry.col_end)
            .map(|entry| entry.action)
    }
}

#[cfg(feature = "dev")]
impl Regions {
    /// The buttons of a key line, named after their actions. The prefix keeps them apart from the
    /// entries of the main menu that have the same names.
    pub(crate) fn footer(&mut self, map: &FooterMap) {
        for entry in &map.entries {
            let width = entry.col_end.saturating_sub(entry.col_start);
            self.button(
                format!("footer.{}", key_name(entry.action.label_key())),
                Rect::new(entry.col_start, map.row, width, 1),
            );
        }
    }
}

/// One entry of a key line: the action and the localization key of the label it has on that
/// screen. Each screen keeps its own table of these, so `Enter` reads `Open` in the menu and
/// `Change` in the settings.
pub type KeyHint = (Action, &'static str);

/// Columns between two hints of a key line.
pub const SEGMENT_GAP: &str = "   ";

/// The hint that Left and Right change the focused value.
pub fn arrows(ctx: &ViewCtx<'_>) -> Segment {
    let keys = format!("{} {}", ctx.glyphs.focus_right, ctx.glyphs.focus_left);
    Segment::plain(tf("settings.footer.arrows", &[("arrows", &keys)]))
}

/// The segments of a key line: each action as `key label`, separated by three spaces. Actions
/// without a key are left out.
pub fn key_segments(hints: &[KeyHint]) -> Vec<Segment> {
    let mut segments = Vec::with_capacity(hints.len() * 2);
    for (action, label) in hints {
        let Some(key) = primary_key(*action) else {
            continue;
        };
        if !segments.is_empty() {
            segments.push(Segment::plain(SEGMENT_GAP));
        }
        segments.push(Segment::button(*action, format!("{key} {}", t(label))));
    }
    segments
}

/// One button of a key line: the primary key of `action` from the key table and the localized
/// `label`, or `None` when the action has no key.
pub fn key_button(action: impl Into<Action>, label: &str) -> Option<Segment> {
    let action = action.into();
    let key = primary_key(action)?;
    Some(Segment::button(action, format!("{key} {}", t(label))))
}

/// The segments of a key line that fits `width` columns: while the row is wider than `width` and
/// `droppable` entries are left, the first droppable entry goes; the entries that stay are joined
/// with `gap` between them. The caller lists the droppable entries first, in the order they go,
/// and never lists an action among them, so the actions and the way back always stay visible and
/// clickable; their keys remain listed in the help window.
pub fn fit_row(entries: Vec<Segment>, droppable: usize, width: u16, gap: &str) -> Vec<Segment> {
    let gap_width = columns_of(gap);
    let row_width = |entries: &[Segment]| {
        entries
            .iter()
            .map(|segment| columns_of(&segment.text))
            .sum::<u16>()
            + gap_width * u16::try_from(entries.len().saturating_sub(1)).unwrap_or(u16::MAX)
    };
    let mut dropped = 0;
    while dropped < droppable && row_width(&entries[dropped..]) > width {
        dropped += 1;
    }
    let mut segments = Vec::with_capacity(entries.len() * 2);
    for (index, entry) in entries.into_iter().skip(dropped).enumerate() {
        if index > 0 {
            segments.push(Segment::plain(gap));
        }
        segments.push(entry);
    }
    segments
}

/// Draws `segments` in `area` and returns the buttons, or nothing while a window takes the keys
/// ([`ViewCtx::keys_covered`]): centred when `align` is [`Alignment::Center`], starting at the left
/// edge otherwise. `base` is the style of the text;
/// a button under the pointer is drawn with it reversed.
pub fn draw(
    frame: &mut Frame,
    area: Rect,
    segments: &[Segment],
    align: Alignment,
    base: Style,
    ctx: &ViewCtx<'_>,
) -> FooterMap {
    if ctx.keys_covered {
        return FooterMap::default();
    }
    draw_to(frame.buffer_mut(), area, segments, align, base, ctx)
}

/// Like [`draw`] but writes directly to `buf`, also under a window.
pub fn draw_to(
    buf: &mut Buffer,
    area: Rect,
    segments: &[Segment],
    align: Alignment,
    base: Style,
    ctx: &ViewCtx<'_>,
) -> FooterMap {
    let width: u16 = segments
        .iter()
        .map(|segment| columns_of(&segment.text))
        .sum();
    let mut x = match align {
        Alignment::Center => area.x + area.width.saturating_sub(width) / 2,
        Alignment::Left | Alignment::Right => area.x,
    };
    let key = key_part_style(ctx.theme, base);
    let mut map = FooterMap {
        row: area.y,
        entries: Vec::with_capacity(segments.len()),
    };
    #[cfg(feature = "dev")]
    let mut any_hovered = false;
    for segment in segments {
        let room = area.right().saturating_sub(x);
        let w = columns_of(&segment.text).min(room);
        if w == 0 {
            break;
        }
        let mut hover = Modifier::empty();
        if let Some(action) = segment.action {
            let over = ctx
                .pointer
                .is_some_and(|cell| contains(Rect::new(x, area.y, w, 1), cell));
            #[cfg(feature = "dev")]
            {
                any_hovered |= over;
            }
            if over {
                hover = Modifier::REVERSED;
            }
            map.entries.push(FooterEntry {
                action,
                col_start: x,
                col_end: x + w,
            });
        }
        let (head, label) = segment.text.split_at(segment.keys.end);
        let (before, key_text) = head.split_at(segment.keys.start);
        let line = Line::from(vec![
            Span::styled(before, base.add_modifier(hover)),
            Span::styled(key_text, key.add_modifier(hover)),
            Span::styled(label, base.add_modifier(hover)),
        ]);
        buf.set_line(x, area.y, &line, w);
        x += w;
    }
    #[cfg(feature = "dev")]
    crate::trace::record(
        crate::trace::TraceEntry::new(crate::trace::TraceRole::Footer, area, width, false)
            .with_hovered(any_hovered)
            .with_tag("footer"),
    );
    map
}

/// The text of a button split at its first space: the key, then the label with its space. A text
/// without a space is all key.
fn split_key(text: &str) -> (&str, &str) {
    match text.find(' ') {
        Some(at) => text.split_at(at),
        None => (text, ""),
    }
}

/// The style of the key part of a button: the accent foreground on the background of `base`, so
/// the key reads apart from its muted label. The label keeps `base`.
pub fn key_part_style(theme: &Theme, base: Style) -> Style {
    base.patch(Style::new().fg(theme.color(Token::Accent)))
}

/// The muted style of a key line on the background.
pub fn key_style(ctx: &ViewCtx<'_>) -> Style {
    ctx.theme.style(Token::TextMuted, Token::Background)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::caps::ColorDepth;
    use crate::theme::ThemeId;

    #[test]
    fn a_cell_inside_a_button_gives_its_action() {
        let map = FooterMap {
            row: 5,
            entries: vec![FooterEntry {
                action: Action::Board(BoardCommand::Hint),
                col_start: 3,
                col_end: 9,
            }],
        };
        assert_eq!(
            map.action_at((3, 5)),
            Some(Action::Board(BoardCommand::Hint))
        );
        assert_eq!(
            map.action_at((8, 5)),
            Some(Action::Board(BoardCommand::Hint))
        );
        assert_eq!(map.action_at((9, 5)), None);
        assert_eq!(map.action_at((4, 6)), None);
    }

    #[test]
    fn key_segments_pair_each_key_with_its_label_and_separate_them() {
        let segments = key_segments(&[
            (Action::Nav(Nav::Select), "help.action.select"),
            (Action::Nav(Nav::Back), "help.action.back"),
        ]);
        let texts: Vec<&str> = segments.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(texts, ["Enter Select", "   ", "Esc Back"]);
        assert_eq!(segments[0].action, Some(Action::Nav(Nav::Select)));
        assert_eq!(segments[1].action, None);
    }

    #[test]
    fn keys_and_labels_differ_in_every_theme_and_depth() {
        for id in ThemeId::ALL {
            for depth in [
                ColorDepth::Ansi16,
                ColorDepth::Ansi256,
                ColorDepth::TrueColor,
            ] {
                let theme = Theme::new(id, depth);
                for (fg, bg) in [
                    (Token::TextMuted, Token::Background),
                    (Token::Text, Token::Surface),
                ] {
                    let label = theme.style(fg, bg);
                    let key = key_part_style(&theme, label);
                    assert_ne!(key.fg, label.fg, "{id:?} {depth:?} {fg:?} on {bg:?}");
                    assert_eq!(key.bg, label.bg, "{id:?} {depth:?} {bg:?}");
                }
            }
        }
    }

    #[test]
    fn a_button_text_splits_at_its_first_space() {
        assert_eq!(split_key("Enter Select"), ("Enter", " Select"));
        assert_eq!(split_key("Shift+R Restart"), ("Shift+R", " Restart"));
        assert_eq!(split_key("Esc"), ("Esc", ""));
    }

    fn row_entries() -> Vec<Segment> {
        vec![
            Segment::plain("Up Down Select"),
            Segment::button(Nav::FocusNext, "Tab Buttons"),
            Segment::button(Nav::Select, "Enter Play again"),
            Segment::button(Nav::Back, "Esc Back"),
        ]
    }

    fn texts(segments: &[Segment]) -> Vec<&str> {
        segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect()
    }

    #[test]
    fn fit_row_keeps_the_whole_row_when_it_fits() {
        let fitted = fit_row(row_entries(), 2, 100, "  ");
        assert_eq!(
            texts(&fitted),
            [
                "Up Down Select",
                "  ",
                "Tab Buttons",
                "  ",
                "Enter Play again",
                "  ",
                "Esc Back"
            ]
        );
    }

    #[test]
    fn fit_row_drops_the_plain_hint_first_and_only_as_much_as_needed() {
        let fitted = fit_row(row_entries(), 2, 40, "  ");
        assert_eq!(
            texts(&fitted),
            ["Tab Buttons", "  ", "Enter Play again", "  ", "Esc Back"]
        );
        let fitted = fit_row(row_entries(), 2, 55, "  ");
        assert_eq!(
            texts(&fitted),
            [
                "Up Down Select",
                "  ",
                "Tab Buttons",
                "  ",
                "Enter Play again",
                "  ",
                "Esc Back"
            ]
        );
    }

    #[test]
    fn fit_row_drops_the_tab_hint_next_but_never_an_action() {
        let fitted = fit_row(row_entries(), 2, 30, "  ");
        assert_eq!(texts(&fitted), ["Enter Play again", "  ", "Esc Back"]);
        let fitted = fit_row(row_entries(), 2, 20, "  ");
        assert_eq!(texts(&fitted), ["Enter Play again", "  ", "Esc Back"]);
    }

    #[test]
    fn key_button_takes_its_key_from_the_key_table() {
        let button = key_button(Nav::Back, "help.action.back").expect("Esc is bound");
        assert_eq!(button.text, "Esc Back");
        assert_eq!(button.action, Some(Action::Nav(Nav::Back)));
        assert!(key_button(Nav::Up, "help.action.up").is_some());
    }
}
