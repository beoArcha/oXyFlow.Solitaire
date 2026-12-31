//! The possible moves panel: a framed list of every board action as a button. An action that can
//! be run now is active (bold, `•`/`o`); one that cannot stays listed, muted and marked with
//! `×`/`x`, with its reason on the row below when the panel is tall enough. The same entries
//! fill the moves window of a Compact screen. The list is built by the board from the legal
//! moves; nothing is decided here.

mod moves_panel;

pub(crate) use self::moves_panel::WINDOW_TITLE_KEY;
pub use self::moves_panel::draw;

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use crate::action::BoardInput;
use crate::text::{clip, width as text_width};
use crate::theme::{Theme, Token};
use crate::view::ViewCtx;
use crate::widgets::focus::marker;

/// One board action in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveEntry {
    pub action: BoardInput,
    pub label: String,
    pub key: String,
    pub active: bool,
    /// Why the entry is inactive; `None` for an active entry.
    pub reason: Option<String>,
}

/// The active entries of the last draw: the rows a click runs.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PanelMap {
    hits: Vec<(Rect, BoardInput)>,
}

impl PanelMap {
    /// Records that `rect` runs `action` when clicked.
    pub(in crate::widgets) fn push_hit(&mut self, rect: Rect, action: BoardInput) {
        self.hits.push((rect, action));
    }

    /// The rectangles of the last draw that take a click.
    #[cfg(feature = "dev")]
    pub(crate) fn hits(&self) -> &[(Rect, BoardInput)] {
        &self.hits
    }

    /// The action of the active entry at `cell`; inactive entries and the frame give `None`.
    pub fn action_at(&self, cell: (u16, u16)) -> Option<BoardInput> {
        self.hits
            .iter()
            .find(|(rect, _)| crate::mouse::contains(*rect, cell))
            .map(|(_, action)| *action)
    }
}

/// The row of the panel that carries the title, its top border; a click on it hides the panel.
pub fn title_row(area: Rect) -> Rect {
    Rect::new(area.x, area.y, area.width, area.height.min(1))
}

fn entry_head(entry: &MoveEntry, focused: bool, marker_gap: &str, ctx: &ViewCtx<'_>) -> String {
    let sign = if focused {
        marker(ctx, true)
    } else if entry.active {
        ctx.glyphs.entry_on
    } else {
        ctx.glyphs.entry_off
    };
    format!("{sign}{marker_gap} ")
}

/// The text of the entry row: marker, `marker_gap`, sign, label, and the key at the right end.
/// The label is clipped so that the key always stays.
pub fn row_text(
    entry: &MoveEntry,
    focused: bool,
    marker_gap: &str,
    width: usize,
    ctx: &ViewCtx<'_>,
) -> String {
    let head = entry_head(entry, focused, marker_gap, ctx);
    let key_width = text_width(&entry.key);
    let room = width.saturating_sub(text_width(&head) + key_width + 1);
    let label = clip(&entry.label, room);
    let used = text_width(&head) + text_width(&label) + key_width;
    let gap = " ".repeat(width.saturating_sub(used).max(1));
    format!("{head}{label}{gap}{}", entry.key)
}

/// The style of an entry that cannot run now and of its reason. It is the muted text on the
/// surface in plain weight: the dim attribute made the text too faint on the dark background, so
/// the entry carries its state in the `×` mark and the reason, not in faintness.
pub fn unavailable_style(theme: &Theme) -> Style {
    theme.style(Token::TextMuted, Token::Surface)
}

/// The style of an entry row: the focus style while it has the focus, otherwise bold text when it can
/// run and the unavailable style when not, reversed under the pointer.
pub fn entry_style(entry: &MoveEntry, focused: bool, hovered: bool, ctx: &ViewCtx<'_>) -> Style {
    if focused {
        return ctx.theme.focus();
    }
    let style = if entry.active {
        ctx.theme
            .style(Token::Text, Token::Surface)
            .add_modifier(Modifier::BOLD)
    } else {
        unavailable_style(ctx.theme)
    };
    if hovered {
        style.add_modifier(Modifier::REVERSED)
    } else {
        style
    }
}

/// The entries with the available ones first; the order inside each group is kept.
pub fn available_first(entries: &[MoveEntry]) -> Vec<MoveEntry> {
    let mut ordered = entries.to_vec();
    ordered.sort_by_key(|entry| !entry.active);
    ordered
}

#[cfg(test)]
mod tests {
    use ratatui::style::{Color, Modifier, Style};

    use super::{MoveEntry, available_first, unavailable_style};
    use crate::action::{BoardCommand, BoardInput, Nav};
    use crate::theme::{Theme, ThemeId, Token};

    fn entry(action: BoardInput, active: bool) -> MoveEntry {
        MoveEntry {
            action,
            label: String::new(),
            key: String::new(),
            active,
            reason: (!active).then(String::new),
        }
    }

    fn rgb_of(color: Option<Color>) -> [u8; 3] {
        match color {
            Some(Color::Rgb(r, g, b)) => [r, g, b],
            other => panic!("expected a true-colour value, found {other:?}"),
        }
    }

    #[test]
    fn the_unavailable_style_reaches_the_contrast_target_in_every_theme() {
        for id in ThemeId::ALL {
            let theme = Theme::new(id, crate::caps::ColorDepth::TrueColor);
            let style = unavailable_style(&theme);
            let ratio = crate::theme::contrast::contrast_ratio(rgb_of(style.fg), rgb_of(style.bg));
            assert!(
                ratio >= id.contrast_target(),
                "{id:?}: unavailable text is {ratio}"
            );
        }
    }

    #[test]
    fn the_unavailable_style_is_not_dimmed_in_any_theme() {
        for id in ThemeId::ALL {
            let theme = Theme::new(id, crate::caps::ColorDepth::TrueColor);
            let style: Style = unavailable_style(&theme);
            assert!(
                !style.add_modifier.contains(Modifier::DIM),
                "{id:?}: the dim attribute is set"
            );
        }
    }

    #[test]
    fn the_unavailable_style_is_the_muted_token_on_the_surface() {
        let theme = Theme::new(ThemeId::Dark, crate::caps::ColorDepth::TrueColor);
        assert_eq!(
            unavailable_style(&theme),
            theme.style(Token::TextMuted, Token::Surface)
        );
    }

    #[test]
    fn available_entries_come_first_and_keep_their_order() {
        let stock = BoardInput::Command(BoardCommand::Stock);
        let select = BoardInput::Nav(Nav::Select);
        let hint = BoardInput::Command(BoardCommand::Hint);
        let undo = BoardInput::Command(BoardCommand::Undo);
        let redo = BoardInput::Command(BoardCommand::Redo);
        let entries = [
            entry(stock, false),
            entry(select, true),
            entry(hint, false),
            entry(undo, true),
            entry(redo, false),
        ];
        let ordered = available_first(&entries);
        let actions: Vec<BoardInput> = ordered.iter().map(|entry| entry.action).collect();
        assert_eq!(actions, [select, undo, stock, hint, redo]);
    }

    #[test]
    fn ordering_leaves_the_input_untouched() {
        let stock = BoardInput::Command(BoardCommand::Stock);
        let select = BoardInput::Nav(Nav::Select);
        let entries = [entry(stock, false), entry(select, true)];
        let _ordered = available_first(&entries);
        assert_eq!(entries[0].action, stock);
    }
}
