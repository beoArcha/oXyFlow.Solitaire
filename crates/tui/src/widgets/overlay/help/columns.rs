//! Two-column layout of the Help window's Keys tab: per-section key column alignment, optional
//! blank rows between sections when they fit or already scroll, and the main-game keys shown when
//! Help is opened from the main menu.

use ratatui::text::{Line, Span};

use super::{LEFT_TOPICS, Section, binding_row, sections_for_opts};
use crate::action::{Action, BoardCommand, HelpGroup, Screen};
use crate::i18n::t;
use crate::input::KEY_TABLE;
use crate::settings::WasteKey;
use crate::text::{pad_right, width as text_width};
use crate::theme::Token;
use crate::view::ViewCtx;

/// The main keys of a game shown when Help is opened from the main menu.
const MENU_GAME_COMMANDS: [BoardCommand; 11] = [
    BoardCommand::Stock,
    BoardCommand::QuickMove,
    BoardCommand::Undo,
    BoardCommand::Redo,
    BoardCommand::Hint,
    BoardCommand::Guide,
    BoardCommand::Moves,
    BoardCommand::Options,
    BoardCommand::Pause,
    BoardCommand::NewGame,
    BoardCommand::Restart,
];

/// The section listing the main game keys for Help opened from the main menu.
pub(in crate::widgets::overlay) fn menu_game_section(waste_key: WasteKey) -> Section {
    let rows = MENU_GAME_COMMANDS
        .into_iter()
        .filter_map(|command| {
            let binding = KEY_TABLE
                .iter()
                .find(|entry| entry.action == Action::Board(command))?;
            binding_row(binding, waste_key, false)
        })
        .collect();
    Section {
        title: t("help.group.in_game").into_owned(),
        rows,
    }
}

/// Lines in `sections`, optionally with one blank row before each heading after the first.
pub(in crate::widgets::overlay) fn column_height(sections: &[Section], spaced: bool) -> usize {
    let rows: usize = sections.iter().map(|section| 1 + section.rows.len()).sum();
    let gaps = if spaced {
        sections.len().saturating_sub(1)
    } else {
        0
    };
    rows + gaps
}

/// Whether a blank row stands before each heading after the first: always when the page already
/// scrolls, otherwise only when every section still fits inside `view_rows` without scrolling.
pub(in crate::widgets::overlay) fn has_gaps(
    left: &[Section],
    right: &[Section],
    view_rows: usize,
) -> bool {
    let unspaced = column_height(left, false).max(column_height(right, false));
    let with_gaps = column_height(left, true).max(column_height(right, true));
    unspaced > view_rows || with_gaps <= view_rows
}

/// Whether row `index` in `sections` (with or without blank separator rows) is a heading.
pub(in crate::widgets::overlay) fn is_heading(
    sections: &[Section],
    spaced: bool,
    index: usize,
) -> bool {
    let mut at = 0_usize;
    for (pos, section) in sections.iter().enumerate() {
        if spaced && pos > 0 {
            if index == at {
                return false;
            }
            at += 1;
        }
        if index == at {
            return true;
        }
        at += 1 + section.rows.len();
        if index < at {
            return false;
        }
    }
    false
}

/// Key column width for a single section, including `key_padding`.
fn section_key_width(section: &Section, key_padding: usize) -> usize {
    section
        .rows
        .iter()
        .map(|row| text_width(&row.keys))
        .max()
        .unwrap_or(0)
        + key_padding
}

/// Width of a single section: its key column plus its longest description.
fn section_width(section: &Section, key_padding: usize) -> usize {
    let desc = section
        .rows
        .iter()
        .map(|row| text_width(&row.text))
        .max()
        .unwrap_or(0);
    section_key_width(section, key_padding) + desc
}

/// The two columns of help and the padding between each key and its description.
pub(in crate::widgets::overlay) struct Columns {
    pub(in crate::widgets::overlay) left: Vec<Section>,
    pub(in crate::widgets::overlay) right: Vec<Section>,
    key_padding: usize,
}

impl Columns {
    /// Splits `scope`'s sections into two columns, balancing the board and main menu views.
    pub(in crate::widgets::overlay) fn new_with(
        key_padding: usize,
        scope: Screen,
        waste_key: WasteKey,
        best_move: bool,
    ) -> Self {
        let mut sections = sections_for_opts(scope, waste_key, best_move);
        let (left, right) = if scope == Screen::Board {
            let mut right = sections.split_off(LEFT_TOPICS.min(sections.len()));
            if let Some(win) = right.pop() {
                sections.push(win);
            }
            (sections, right)
        } else if scope == Screen::MainMenu {
            let mut left = Vec::new();
            let mut right = Vec::new();
            let nav_title = t(HelpGroup::Navigation.title_key()).into_owned();
            let app_title = t(HelpGroup::General.title_key()).into_owned();
            for section in sections {
                if section.title == nav_title || section.title == app_title {
                    left.push(section);
                } else {
                    right.push(section);
                }
            }
            right.push(menu_game_section(waste_key));
            (left, right)
        } else {
            let mid = sections.len().div_ceil(2);
            let right = sections.split_off(mid);
            (sections, right)
        };
        Self {
            left,
            right,
            key_padding,
        }
    }

    pub(in crate::widgets::overlay) fn width_of(&self, sections: &[Section]) -> u16 {
        let widest = sections
            .iter()
            .map(|section| section_width(section, self.key_padding))
            .max()
            .unwrap_or(0);
        u16::try_from(widest).unwrap_or(u16::MAX)
    }

    pub(in crate::widgets::overlay) fn lines(
        &self,
        sections: &[Section],
        spaced: bool,
        ctx: &ViewCtx<'_>,
    ) -> Vec<Line<'static>> {
        let mut lines = Vec::new();
        for (index, section) in sections.iter().enumerate() {
            if spaced && index > 0 {
                lines.push(Line::raw(String::new()));
            }
            let key_width = section_key_width(section, self.key_padding);
            lines.push(Line::styled(section.title.clone(), ctx.theme.heading()));
            for row in &section.rows {
                lines.push(Line::from(vec![
                    Span::styled(
                        pad_right(&row.keys, key_width),
                        ctx.theme.style(Token::Accent, Token::Surface),
                    ),
                    Span::styled(row.text.clone(), ctx.theme.surface()),
                ]));
            }
        }
        lines
    }
}
