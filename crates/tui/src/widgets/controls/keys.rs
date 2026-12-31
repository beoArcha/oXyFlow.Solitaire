//! A key with its label, `Enter: Open`, and the line of them at the foot of a screen or a window.
//! Key names come only from the key table, so a key has one spelling everywhere.

use std::ops::Range;

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::Ground;
use super::button::row_width;
use crate::action::{Action, Nav};
use crate::i18n::tf;
use crate::input::{key_beside_text, primary_key};
use crate::text::columns_of;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::footer::{self, FooterMap, SEGMENT_GAP, Segment};

/// Label of the keys that move the choice in a list.
pub const CHOOSE_KEY: &str = "common.keys.choose";
/// Label of the keys that scroll a text.
pub const SCROLL_KEY: &str = "common.keys.scroll";
/// Label of the keys that change a volume.
pub const VOLUME_KEY: &str = "common.keys.volume";
/// Label of the key that moves the focus to the buttons.
pub const BUTTONS_KEY: &str = "common.keys.buttons";
/// Label of the key that moves the focus to the next element, whatever it is.
pub const NEXT_FIELD_KEY: &str = "settings.player.next_field";
/// Label of the keys that change a setting or control value.
pub const CHANGE_KEY: &str = "settings.footer.change";
/// Label of the key that toggles an on/off setting or switch.
pub const TOGGLE_KEY: &str = "settings.footer.toggle";
/// Label of the key that stops playback of a sound or preview.
pub const STOP_KEY: &str = "settings.footer.stop";

const HINT_KEY: &str = "common.keys.hint";
/// Stands between the names of keys that share one label.
const KEY_SEPARATOR: &str = "/";
/// Least columns between a key line and the note beside it.
const NOTE_GAP_COLUMNS: u16 = 2;

/// `keys: label`, with the punctuation of the language.
pub fn labelled(keys: &str, label: &str) -> String {
    tf(HINT_KEY, &[("keys", keys), ("label", label)])
}

/// The bytes of [`labelled`] that hold `keys`, wherever the language puts them.
fn keys_in_hint(keys: &str, label: &str) -> Range<usize> {
    const PLACE: &str = "\u{0}";
    let start = labelled(PLACE, label).find(PLACE).unwrap_or_default();
    start..start + keys.len()
}

/// The label of a button that also has a key of its own; an action without a key gives `label`.
pub fn keyed(action: impl Into<Action>, label: &str) -> String {
    primary_key(action).map_or_else(|| label.to_owned(), |key| labelled(&key, label))
}

/// The names of the keys of `actions`, as one entry or one button shows them: `Up/Down`.
pub(super) fn names<A: Into<Action> + Copy>(actions: &[A]) -> Option<String> {
    let names: Vec<String> = actions
        .iter()
        .filter_map(|action| primary_key(*action))
        .collect();
    (!names.is_empty()).then(|| names.join(KEY_SEPARATOR))
}

/// Columns that `note` takes from the row of a key line, the gap before it included.
pub fn note_columns(note: &str) -> u16 {
    match columns_of(note) {
        0 => 0,
        columns => columns.saturating_add(NOTE_GAP_COLUMNS),
    }
}

/// The keys that work now and that no button on the same screen or window names.
#[derive(Debug, Default)]
pub struct KeyLine {
    entries: Vec<Segment>,
    droppable: usize,
    /// The place of an entry, and its shorter form for a line that is too narrow.
    shorter: Option<(usize, Segment)>,
}

impl KeyLine {
    /// Adds the key of `action`; a click on it does the same as the key.
    pub fn one(self, action: impl Into<Action>, label: &str) -> Self {
        let action = action.into();
        self.push(primary_key(action), label, Some(action))
    }

    /// Like [`KeyLine::one`] beside an open text field, where a character is text and no shortcut.
    pub fn one_beside_text(self, action: impl Into<Action>, label: &str) -> Self {
        let action = action.into();
        self.push(key_beside_text(action), label, Some(action))
    }

    /// Adds keys that share one label. They differ in what they do, so a click does nothing.
    pub fn several<A: Into<Action> + Copy>(self, actions: &[A], label: &str) -> Self {
        self.push(names(actions), label, None)
    }

    /// Adds Left and Right with Enter, which all change a value. A click on `Enter` and the label does
    /// what Enter does; `Left/Right` before them is no mouse target, and gives way where the line is too
    /// narrow, because the arrows around the value show these two keys.
    pub fn sideways_and_enter(mut self, label: &str) -> Self {
        let enter = Action::Nav(Nav::Select);
        let alone = Self::default().one(enter, label).entries.pop();
        self.shorter = alone.map(|entry| (self.entries.len(), entry));
        self = self.several(&[Nav::Left, Nav::Right, Nav::Select], label);
        if let (Some(entry), Some(name)) = (self.entries.pop(), primary_key(enter)) {
            let target = entry.text.find(&name).unwrap_or_default();
            self.entries.push(entry.with_target(enter, target));
        }
        self
    }

    fn push(mut self, keys: Option<String>, label: &str, action: Option<Action>) -> Self {
        if let Some(keys) = keys {
            let text = labelled(&keys, label);
            let named = keys_in_hint(&keys, label);
            self.entries.push(Segment::keyed(text, named, action));
        }
        self
    }

    /// Lets the entries added so far give way, the first one first, when the line is too narrow.
    pub fn may_drop(mut self) -> Self {
        self.droppable = self.entries.len();
        self
    }

    /// Columns the line takes with every entry.
    pub fn width(&self) -> u16 {
        Self::columns(&self.entries)
    }

    /// Columns the line takes without the entries that may give way.
    pub fn least_width(&self) -> u16 {
        Self::columns(self.entries.get(self.droppable..).unwrap_or_default())
    }

    fn columns(entries: &[Segment]) -> u16 {
        let texts: Vec<u16> = entries
            .iter()
            .map(|entry| columns_of(&entry.text))
            .collect();
        row_width(&texts, columns_of(SEGMENT_GAP))
    }

    /// Draws the line centred in `row` and returns its mouse targets.
    pub fn draw(
        self,
        frame: &mut Frame,
        row: Rect,
        ground: Ground,
        ctx: &ViewCtx<'_>,
    ) -> FooterMap {
        self.draw_beside(frame, row, "", ground, ctx)
    }

    /// Draws the line in `row` with `note` at the right end. The line is centred in the whole row
    /// while both fit and moves left otherwise. Returns its mouse targets.
    pub fn draw_beside(
        mut self,
        frame: &mut Frame,
        row: Rect,
        note: &str,
        ground: Ground,
        ctx: &ViewCtx<'_>,
    ) -> FooterMap {
        let base = ctx.theme.style(Token::TextMuted, ground.token());
        let right = Paragraph::new(Line::styled(note, base)).alignment(Alignment::Right);
        frame.render_widget(right, row);
        let room = row.width.saturating_sub(note_columns(note));
        if self.least_width() > room
            && let Some((place, entry)) = self.shorter.take()
            && let Some(whole) = self.entries.get_mut(place)
        {
            *whole = entry;
        }
        let segments = footer::fit_row(self.entries, self.droppable, room, SEGMENT_GAP);
        let width: u16 = segments.iter().map(|part| columns_of(&part.text)).sum();
        let centred = row.width.saturating_sub(width) / 2;
        let left = centred.min(room.saturating_sub(width));
        let place = Rect::new(row.x + left, row.y, room - left, row.height);
        footer::draw(frame, place, &segments, Alignment::Left, base, ctx)
    }
}
