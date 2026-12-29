//! What the key line and the `Do:` row of the board share: a row of segments, where each button is a
//! mouse button and a click runs the same action as its key. The drawn columns of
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
    /// Byte of `text` where the part that a click runs starts.
    target: usize,
}

impl Segment {
    /// Text that is shown but does nothing when clicked.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            keys: 0..0,
            action: None,
            target: 0,
        }
    }

    /// A part of the `Do:` row that starts with its key: a click runs `action`.
    pub fn button(action: impl Into<Action>, text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            keys: 0..split_key(&text).0.len(),
            text,
            action: Some(action.into()),
            target: 0,
        }
    }

    /// `text` whose bytes `keys` name its keys, and the action a click runs, if any.
    pub fn keyed(text: String, keys: Range<usize>, action: Option<Action>) -> Self {
        Self {
            text,
            keys,
            action,
            target: 0,
        }
    }

    /// Runs `action` on a click from byte `target` of the text on.
    pub fn with_target(self, action: Action, target: usize) -> Self {
        Self {
            action: Some(action),
            target,
            ..self
        }
    }

    /// The text in pieces of one style each, with the byte where each starts.
    fn pieces(&self, base: Style, key: Style) -> [(usize, &str, Style); 4] {
        let Range { start, end } = self.keys;
        let middle = self.target.clamp(start, end);
        let piece = |from: usize, to: usize, style| (from, &self.text[from..to], style);
        [
            piece(0, start, base),
            piece(start, middle, key),
            piece(middle, end, key),
            piece(end, self.text.len(), base),
        ]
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

/// Columns between two hints of a key line.
pub const SEGMENT_GAP: &str = "   ";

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
            let before = columns_of(&segment.text[..segment.target]).min(w);
            let target = Rect::new(x + before, area.y, w - before, 1);
            let over = ctx.pointer.is_some_and(|cell| contains(target, cell));
            #[cfg(feature = "dev")]
            {
                any_hovered |= over;
            }
            if over {
                hover = Modifier::REVERSED;
            }
            if !target.is_empty() {
                map.entries.push(FooterEntry {
                    action,
                    col_start: target.x,
                    col_end: target.right(),
                });
            }
        }
        let line: Line = segment
            .pieces(base, key)
            .into_iter()
            .map(|(from, text, style)| {
                let on = if from >= segment.target {
                    hover
                } else {
                    Modifier::empty()
                };
                Span::styled(text, style.add_modifier(on))
            })
            .collect();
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
}
