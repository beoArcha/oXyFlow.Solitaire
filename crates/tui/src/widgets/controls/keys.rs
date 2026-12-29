//! A key with its label, `Enter: Open`, and the line of them at the foot of a screen or a window.
//! Key names come only from the key table, so a key has one spelling everywhere.

use std::ops::Range;

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};

use super::Ground;
use super::button::row_width;
use crate::action::{Action, Nav};
use crate::i18n::tf;
use crate::input::primary_key;
use crate::text::columns_of;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::footer::{self, FooterMap, SEGMENT_GAP, Segment};

/// Label of the keys that move the choice in a list.
pub const CHOOSE_KEY: &str = "common.keys.choose";

const HINT_KEY: &str = "common.keys.hint";
/// Stands between the names of keys that share one label.
const KEY_SEPARATOR: &str = "/";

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

/// The keys that work now and that no button on the same screen or window names.
#[derive(Debug, Default)]
pub struct KeyLine {
    entries: Vec<Segment>,
    droppable: usize,
}

impl KeyLine {
    /// Adds the key of `action`; a click on it does the same as the key.
    pub fn one(self, action: impl Into<Action>, label: &str) -> Self {
        let action = action.into();
        self.push(primary_key(action), label, Some(action))
    }

    /// Adds keys that share one label. They differ in what they do, so a click does nothing.
    pub fn several(self, actions: &[Nav], label: &str) -> Self {
        self.push(names(actions), label, None)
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
        let texts: Vec<u16> = self
            .entries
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
        let segments = footer::fit_row(self.entries, self.droppable, row.width, SEGMENT_GAP);
        let base = ctx.theme.style(Token::TextMuted, ground.token());
        footer::draw(frame, row, &segments, Alignment::Center, base, ctx)
    }
}
