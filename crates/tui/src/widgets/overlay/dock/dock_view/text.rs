//! The text of the three tabs of the docked window as display rows: the keys in two columns when
//! they fit (wrapping long combinations), the rules and the command line wrapped to the width.

use oxysol_core::{GameFamily, GameOptions};

use super::super::command_text;
use crate::action::Screen;
use crate::settings::WasteKey;
use crate::text::{pad_right, width as text_width, wrap};
use crate::widgets::overlay::help;
use crate::widgets::overlay::how_to_play::content::{self, Block, Kind, Row};
use crate::widgets::overlay::nav::HelpWindow;
use crate::widgets::overlay::tabs::HelpTab;

/// Indentation for wrapped detail and continuation lines in docked views.
pub(in crate::widgets::overlay::dock) const DETAIL_INDENT: &str = "  ";
const KEY_COLUMN: usize = 12;
/// Widest key column: a key longer than this still gets its own line above its description.
const MAX_KEY_COLUMN: usize = 15;
const KEY_GAP: usize = 2;

/// The wrapped lines of the active tab of `help` for a text area `width` columns wide.
pub fn body(help: &HelpWindow, width: u16) -> Vec<Row> {
    let width = usize::from(width).max(1);
    match help.tab {
        HelpTab::Keys => keys_body(help.keys.scope, help.waste_key, help.keys.best_move, width),
        HelpTab::Rules => rules_body(help.rules.rules, help.rules.options, help.waste_key, width),
        HelpTab::CommandLine => command_text::body(width),
    }
}

pub(in crate::widgets::overlay::dock) fn push(
    rows: &mut Vec<Row>,
    text: &str,
    width: usize,
    lead: &str,
    kind: Kind,
) {
    let lead_width = text_width(lead);
    let lines = wrap(text, width.saturating_sub(lead_width).max(1));
    if lines.is_empty() {
        rows.push(Row {
            lead: lead.to_owned(),
            text: String::new(),
            kind,
        });
        return;
    }
    for (index, line) in lines.into_iter().enumerate() {
        let lead = if index == 0 {
            lead.to_owned()
        } else {
            " ".repeat(lead_width)
        };
        rows.push(Row {
            lead,
            text: line,
            kind,
        });
    }
}

fn push_key_only(rows: &mut Vec<Row>, keys: &str, width: usize) {
    for line in wrap(keys, width.max(1)) {
        rows.push(Row {
            lead: line,
            text: String::new(),
            kind: Kind::Key,
        });
    }
}

fn push_key_row(rows: &mut Vec<Row>, keys: &str, text: &str, width: usize, key_column: usize) {
    let desc_width = width.saturating_sub(key_column);
    let fits_beside = text_width(keys) + KEY_GAP <= key_column
        && desc_width > 0
        && text
            .split_whitespace()
            .all(|word| text_width(word) <= desc_width);
    if !fits_beside {
        push_key_only(rows, keys, width);
        push(rows, text, width, DETAIL_INDENT, Kind::Body);
        return;
    }
    let lines = wrap(text, desc_width);
    if lines.is_empty() {
        rows.push(Row {
            lead: pad_right(keys, key_column),
            text: String::new(),
            kind: Kind::Key,
        });
        return;
    }
    for (index, line) in lines.into_iter().enumerate() {
        let (lead, kind) = if index == 0 {
            (pad_right(keys, key_column), Kind::Key)
        } else {
            (" ".repeat(key_column), Kind::Body)
        };
        rows.push(Row {
            lead,
            text: line,
            kind,
        });
    }
}

fn keys_body(scope: Screen, waste_key: WasteKey, best_move: bool, width: usize) -> Vec<Row> {
    let mut sections = help::sections_for_opts(scope, waste_key, best_move);
    if scope == Screen::MainMenu {
        sections.push(help::menu_game_section(waste_key));
    }
    let longest = sections
        .iter()
        .flat_map(|section| &section.rows)
        .map(|row| text_width(&row.keys))
        .max()
        .unwrap_or(0);
    let key_column = (longest + KEY_GAP).clamp(KEY_COLUMN, MAX_KEY_COLUMN);
    let mut rows = Vec::new();
    for (index, section) in sections.iter().enumerate() {
        if index > 0 {
            push(&mut rows, "", width, "", Kind::Body);
        }
        push(&mut rows, &section.title, width, "", Kind::Heading);
        for row in &section.rows {
            push_key_row(&mut rows, &row.keys, &row.text, width, key_column);
        }
    }
    rows
}

fn rules_body(
    rules: GameFamily,
    options: GameOptions,
    waste_key: WasteKey,
    width: usize,
) -> Vec<Row> {
    let mut rows = Vec::new();
    for block in content::blocks_for_mode(rules, options, waste_key) {
        match block {
            Block::Heading(title) => {
                if !rows.is_empty() {
                    push(&mut rows, "", width, "", Kind::Body);
                }
                push(&mut rows, &title, width, "", Kind::Heading);
            }
            Block::Paragraph(text) => push(&mut rows, &text, width, "", Kind::Body),
            Block::Bullet(text) => push(&mut rows, &text, width, content::BULLET, Kind::Body),
            Block::Controls { entries, note } => {
                for (keys, text) in entries {
                    push_key_only(&mut rows, &keys, width);
                    push(&mut rows, &text, width, DETAIL_INDENT, Kind::Body);
                }
                push(&mut rows, &note, width, "", Kind::Body);
            }
        }
    }
    rows
}
