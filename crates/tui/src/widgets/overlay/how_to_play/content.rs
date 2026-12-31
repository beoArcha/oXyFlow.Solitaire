//! The text of a page as unwrapped blocks and display rows: section headings, paragraphs and
//! bullets, and the controls with their keys read from the key table, so a rebound key shows up
//! here too.

use oxysol_core::{GameFamily, GameOptions};

use super::super::help;
use crate::action::{Action, BoardCommand, Nav};
use crate::game_ui::family_ui;
use crate::game_ui::pages::{Control, resolve_key};
use crate::i18n::{t, tf};
use crate::input::{binding_for, primary_key};
use crate::layout::InterfaceSize;
use crate::settings::WasteKey;
use crate::text;
pub use crate::text::wrap;

/// Rows of text visible at once at 100 by 30 (the smallest window): the first value before any
/// event.
pub const VIEW_ROWS: usize = 20;
/// Columns of text per row at the default interface scale (`M`).
pub const TEXT_WIDTH: usize = InterfaceSize::M.scale().how_to_play.text_width;

/// What stands before each item of a list.
pub const BULLET: &str = "- ";
const KEY_GAP: usize = 2;
const GROUP_SEPARATOR: &str = "/";

/// How a row is styled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Heading,
    Body,
    Key,
}

/// One display row: a lead (bullet or keys, or blanks for a continuation) and the text after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub lead: String,
    pub text: String,
    pub kind: Kind,
}

/// One unwrapped block of a page, before the window wraps it to its text width.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading(String),
    Paragraph(String),
    Bullet(String),
    Controls {
        entries: Vec<(String, String)>,
        note: String,
    },
}

fn placeholders() -> Vec<(&'static str, String)> {
    [
        ("stock", Action::Board(BoardCommand::Stock)),
        ("redeal", Action::Board(BoardCommand::Redeal)),
        ("hint", Action::Board(BoardCommand::Hint)),
        ("undo", Action::Board(BoardCommand::Undo)),
        ("quick", Action::Board(BoardCommand::QuickMove)),
        ("rules", Action::Nav(Nav::Rules)),
    ]
    .into_iter()
    .map(|(name, action)| (name, primary_key(action).unwrap_or_default()))
    .collect()
}

/// The keys of `actions` for display: every key of a lone action (`Enter / Space`), the primary
/// key of each action of a group (`Left/Right/Up/Down`).
pub fn keys_of(actions: &[Action]) -> String {
    match actions {
        [single] => binding_for(*single)
            .map(|binding| {
                binding
                    .keys
                    .iter()
                    .map(|spec| spec.display())
                    .collect::<Vec<_>>()
                    .join(help::KEY_SEPARATOR)
            })
            .unwrap_or_default(),
        many => many
            .iter()
            .filter_map(|action| primary_key(*action))
            .collect::<Vec<_>>()
            .join(GROUP_SEPARATOR),
    }
}

fn push_led(rows: &mut Vec<Row>, lead: &str, kind: Kind, text: &str, text_width: usize) {
    let lead_width = text::width(lead);
    let lines = wrap(text, text_width.saturating_sub(lead_width).max(1));
    for (index, line) in lines.into_iter().enumerate() {
        let first = index == 0;
        rows.push(Row {
            lead: if first {
                lead.to_owned()
            } else {
                " ".repeat(lead_width)
            },
            text: line,
            kind: if first { kind } else { Kind::Body },
        });
    }
}

fn push_heading(rows: &mut Vec<Row>, title: &str) {
    if !rows.is_empty() {
        rows.push(Row {
            lead: String::new(),
            text: String::new(),
            kind: Kind::Body,
        });
    }
    rows.push(Row {
        lead: String::new(),
        text: title.to_owned(),
        kind: Kind::Heading,
    });
}

fn block_paragraphs(
    blocks: &mut Vec<Block>,
    rules: GameFamily,
    options: GameOptions,
    keys: &[&'static str],
    bullets: bool,
    params: &[(&str, &str)],
) {
    for key in keys
        .iter()
        .filter_map(|key| resolve_key(rules, options, key))
    {
        let text = tf(key, params);
        blocks.push(if bullets {
            Block::Bullet(text)
        } else {
            Block::Paragraph(text)
        });
    }
}

fn control_text(
    control: &Control,
    waste_key: WasteKey,
    options: GameOptions,
) -> Option<&'static str> {
    if control.actions == [Action::Board(BoardCommand::WasteQuickMove)] {
        waste_key.plays().then(|| waste_key.display().rules_key)
    } else if control.text == crate::game_ui::pages::CLOSE_GAPS_KEY
        && options.monte_carlo_auto_close
    {
        None
    } else {
        Some(control.text)
    }
}

/// Every unwrapped block of the page of `rules` under `options` and `waste_key`.
pub(crate) fn blocks_for_mode(
    rules: GameFamily,
    options: GameOptions,
    waste_key: WasteKey,
) -> Vec<Block> {
    let page = *family_ui(rules).page;
    let owned = placeholders();
    let params: Vec<(&str, &str)> = owned
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    let mut blocks = Vec::new();
    blocks.push(Block::Heading(t("rules.section.goal").into_owned()));
    block_paragraphs(&mut blocks, rules, options, page.goal, false, &params);
    blocks.push(Block::Heading(t("rules.section.layout").into_owned()));
    block_paragraphs(&mut blocks, rules, options, page.layout, true, &params);
    blocks.push(Block::Heading(t("rules.section.moves").into_owned()));
    block_paragraphs(&mut blocks, rules, options, page.moves, true, &params);
    blocks.push(Block::Heading(t("rules.section.controls").into_owned()));
    let entries = page
        .controls
        .iter()
        .filter_map(|control| control_text(control, waste_key, options).map(|text| (control, text)))
        .map(|(control, text)| (keys_of(control.actions), tf(text, &params)))
        .collect();
    let note = resolve_key(rules, options, page.controls_note)
        .map_or_else(String::new, |key| tf(key, &params));
    blocks.push(Block::Controls { entries, note });
    blocks.push(Block::Heading(t("rules.section.tips").into_owned()));
    block_paragraphs(&mut blocks, rules, options, page.tips, true, &params);
    blocks
}

/// Every row of the page of `rules` at the default interface scale with default options.
#[cfg(test)]
pub fn rows(rules: GameFamily) -> Vec<Row> {
    rows_for(rules, TEXT_WIDTH)
}

/// Every row of the page of `rules` under `options` at the default interface scale.
#[cfg(test)]
pub fn rows_with_options(rules: GameFamily, options: GameOptions) -> Vec<Row> {
    rows_for_options(rules, options, TEXT_WIDTH)
}

/// Every row of the page of `rules` with default options, word-wrapped to `text_width` columns.
#[cfg(test)]
pub fn rows_for(rules: GameFamily, text_width: usize) -> Vec<Row> {
    rows_for_options(rules, GameOptions::DEFAULT, text_width)
}

/// Every row of the page of `rules` under `options`, word-wrapped to `text_width` columns.
#[cfg(test)]
pub fn rows_for_options(rules: GameFamily, options: GameOptions, text_width: usize) -> Vec<Row> {
    rows_for_mode(rules, options, WasteKey::Automatic, text_width)
}

/// Every row of the page of `rules` under `options` and `waste_key`, word-wrapped to `text_width`.
pub fn rows_for_mode(
    rules: GameFamily,
    options: GameOptions,
    waste_key: WasteKey,
    text_width: usize,
) -> Vec<Row> {
    let mut rows = Vec::new();
    for block in blocks_for_mode(rules, options, waste_key) {
        match block {
            Block::Heading(title) => push_heading(&mut rows, &title),
            Block::Paragraph(text) => push_led(&mut rows, "", Kind::Body, &text, text_width),
            Block::Bullet(text) => push_led(&mut rows, BULLET, Kind::Body, &text, text_width),
            Block::Controls { entries, note } => {
                let key_width = entries
                    .iter()
                    .map(|(keys, _)| text::width(keys))
                    .max()
                    .unwrap_or(0)
                    + KEY_GAP;
                for (keys, text) in entries {
                    let lead = text::pad_right(&keys, key_width);
                    push_led(&mut rows, &lead, Kind::Key, &text, text_width);
                }
                push_led(&mut rows, "", Kind::Body, &note, text_width);
            }
        }
    }
    rows
}
