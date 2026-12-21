//! The text of a page as display rows: section headings, word-wrapped paragraphs and bullets, and
//! the controls with their keys read from the key table, so a rebound key shows up here too.

use oxysol_core::{GameFamily, GameOptions};

use super::super::help;
use super::pages::{Control, resolve_key};
use crate::action::{Action, BoardCommand, Nav};
use crate::i18n::{t, tf};
use crate::input::{binding_for, primary_key};
use crate::layout::InterfaceSize;
use crate::screens::game_ui::family_ui;
use crate::settings::WasteKey;
pub use crate::widgets::text::wrap;

/// Rows of text visible at once at 100 by 30 (the smallest window): the first value before any
/// event.
pub const VIEW_ROWS: usize = 20;
/// Columns of text per row at the default interface scale (`M`).
pub const TEXT_WIDTH: usize = InterfaceSize::M.scale().how_to_play.text_width;

const BULLET: &str = "- ";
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
    let lead_width = lead.chars().count();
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

fn push_heading(rows: &mut Vec<Row>, key: &str) {
    if !rows.is_empty() {
        rows.push(Row {
            lead: String::new(),
            text: String::new(),
            kind: Kind::Body,
        });
    }
    rows.push(Row {
        lead: String::new(),
        text: t(key).into_owned(),
        kind: Kind::Heading,
    });
}

fn push_paragraphs(
    rows: &mut Vec<Row>,
    rules: GameFamily,
    options: GameOptions,
    keys: &[&'static str],
    bullets: bool,
    params: &[(&str, &str)],
    text_width: usize,
) {
    let lead = if bullets { BULLET } else { "" };
    for key in keys
        .iter()
        .filter_map(|key| resolve_key(rules, options, key))
    {
        push_led(rows, lead, Kind::Body, &tf(key, params), text_width);
    }
}

fn control_text(control: &Control, waste_key: WasteKey) -> Option<&'static str> {
    if control.actions == [Action::Board(BoardCommand::WasteQuickMove)] {
        waste_key.plays().then(|| waste_key.display().rules_key)
    } else {
        Some(control.text)
    }
}

fn push_controls(
    rows: &mut Vec<Row>,
    list: &[Control],
    note: &str,
    waste_key: WasteKey,
    params: &[(&str, &str)],
    text_width: usize,
) {
    let entries: Vec<(&Control, &'static str)> = list
        .iter()
        .filter_map(|control| control_text(control, waste_key).map(|text| (control, text)))
        .collect();
    let keys: Vec<String> = entries
        .iter()
        .map(|(control, _)| keys_of(control.actions))
        .collect();
    let key_width = keys
        .iter()
        .map(|keys| keys.chars().count())
        .max()
        .unwrap_or(0)
        + KEY_GAP;
    for ((_, text), keys) in entries.iter().zip(&keys) {
        let lead = format!("{keys:<key_width$}");
        push_led(rows, &lead, Kind::Key, &tf(text, params), text_width);
    }
    push_led(rows, "", Kind::Body, &tf(note, params), text_width);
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
    let page = *family_ui(rules).page;
    let owned = placeholders();
    let params: Vec<(&str, &str)> = owned
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    let mut rows = Vec::new();
    push_heading(&mut rows, "rules.section.goal");
    push_paragraphs(
        &mut rows, rules, options, page.goal, false, &params, text_width,
    );
    push_heading(&mut rows, "rules.section.layout");
    push_paragraphs(
        &mut rows,
        rules,
        options,
        page.layout,
        true,
        &params,
        text_width,
    );
    push_heading(&mut rows, "rules.section.moves");
    push_paragraphs(
        &mut rows, rules, options, page.moves, true, &params, text_width,
    );
    push_heading(&mut rows, "rules.section.controls");
    push_controls(
        &mut rows,
        page.controls,
        page.controls_note,
        waste_key,
        &params,
        text_width,
    );
    push_heading(&mut rows, "rules.section.tips");
    push_paragraphs(
        &mut rows, rules, options, page.tips, true, &params, text_width,
    );
    rows
}
