//! The `Keys`, `Mouse` and `Goal` sections of the guide panel: the keys in a table generated from
//! the key table, the mouse gestures and the goal of the game. Keys usable at this moment are
//! marked with a symbol and drawn bold, so they stand out without color.

use oxysol_core::Variant;
use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;
use ratatui::text::Line;

use super::{Guide, available_mark, wrapped_lines};
use crate::action::{BoardCommand, BoardInput};
use crate::board_entries::{
    BOARD_ENTRIES, BoardEntry, LabelRule, Requirement, Surface, stock_label_key,
};
use crate::game_ui::variant_ui::variant_ui;
use crate::i18n::{t, tf};
use crate::input::{binding_for, primary_key};
use crate::screens::ViewCtx;
use crate::settings::{QUICK_GUIDE_KEY, WasteKey};
use crate::text::{clip, pad_right, width as text_width, wrap};
use crate::theme::Token;

/// Columns between the key column and its label.
const KEY_GAP: usize = 2;
const MOUSE_CLICK: &str = "board.guide.mouse.click";
const MOUSE_DOUBLE: &str = "board.guide.mouse.double_click";
const MOUSE_STOCK: &str = "board.guide.mouse.stock";
const MOUSE_REDEAL: &str = "board.guide.mouse.redeal";
const MOUSE_RIGHT: &str = "board.guide.mouse.right_click";

struct Entry {
    actions: &'static [BoardInput],
    label: &'static str,
}

const fn entry(actions: &'static [BoardInput], label: &'static str) -> Entry {
    Entry { actions, label }
}

const QUICK_MOVE: &[BoardInput] = &[BoardInput::Command(BoardCommand::QuickMove)];
const WASTE_QUICK: &[BoardInput] = &[BoardInput::Command(BoardCommand::WasteQuickMove)];
const BOTH_QUICK: &[BoardInput] = &[
    BoardInput::Command(BoardCommand::QuickMove),
    BoardInput::Command(BoardCommand::WasteQuickMove),
];
const HINT_ONLY: &[BoardInput] = &[BoardInput::Command(BoardCommand::Hint)];
const HINT_AND_BEST: &[BoardInput] = &[
    BoardInput::Command(BoardCommand::Hint),
    BoardInput::Command(BoardCommand::BestMove),
];

fn push_quick_rows(rows: &mut Vec<Entry>, waste_moves: bool, waste_key: WasteKey) {
    let display = waste_key.display();
    match (waste_moves, waste_key) {
        (false, WasteKey::Off | WasteKey::SemiAutomatic | WasteKey::Automatic) => {
            rows.push(entry(QUICK_MOVE, QUICK_GUIDE_KEY));
        }
        (true, WasteKey::Off) => {
            rows.push(entry(QUICK_MOVE, display.guide_key));
        }
        (true, WasteKey::SemiAutomatic) => {
            rows.push(entry(QUICK_MOVE, QUICK_GUIDE_KEY));
            rows.push(entry(WASTE_QUICK, display.guide_key));
        }
        (true, WasteKey::Automatic) => {
            rows.push(entry(BOTH_QUICK, display.guide_key));
        }
    }
}

fn entries(
    variant: Variant,
    undo_allowed: bool,
    quick_move: bool,
    waste_key: WasteKey,
    best_move: bool,
) -> Vec<Entry> {
    let spec = variant.spec();
    let mut ordered: Vec<&BoardEntry> = BOARD_ENTRIES
        .iter()
        .filter(|item| item.guide.is_some())
        .collect();
    ordered.sort_by_key(|item| item.guide.map_or(u8::MAX, |guide| guide.order));
    let mut rows = Vec::new();
    for item in ordered {
        let Some(guide) = item.guide else {
            continue;
        };
        match item.requires {
            Requirement::Always | Requirement::WasteMoves => {}
            Requirement::Stock | Requirement::Redeal | Requirement::Runs => {
                if !item.requires.satisfied(variant) {
                    continue;
                }
            }
            Requirement::Undo => {
                if !undo_allowed {
                    continue;
                }
            }
        }
        match item.label {
            LabelRule::QuickMove => {
                if quick_move {
                    push_quick_rows(&mut rows, spec.waste_moves, waste_key);
                }
            }
            LabelRule::WasteQuickMove => {}
            LabelRule::Stock => {
                rows.push(entry(
                    guide.actions,
                    stock_label_key(spec.stock, Surface::Guide),
                ));
            }
            LabelRule::Select => {
                let label = if spec.pair_removal {
                    "board.guide.select_pair"
                } else {
                    "board.guide.select"
                };
                rows.push(entry(guide.actions, label));
            }
            LabelRule::Fixed {
                guide: Some(label), ..
            } => {
                if item.action == BoardInput::Command(BoardCommand::Hint) {
                    if best_move {
                        rows.push(entry(HINT_AND_BEST, "board.guide.hint_best"));
                    } else {
                        rows.push(entry(HINT_ONLY, label));
                    }
                    continue;
                }
                if item.action == BoardInput::Command(BoardCommand::BestMove) {
                    continue;
                }
                rows.push(entry(guide.actions, label));
            }
            LabelRule::Fixed { guide: None, .. } => {}
        }
    }
    rows
}

fn mouse_gestures(variant: Variant, quick_move: bool) -> Vec<&'static str> {
    let mut gestures = vec![MOUSE_CLICK];
    gestures.extend(quick_move.then_some(MOUSE_DOUBLE));
    gestures.extend(variant.has_stock().then_some(MOUSE_STOCK));
    gestures.extend(variant.has_redeal().then_some(MOUSE_REDEAL));
    gestures.push(MOUSE_RIGHT);
    gestures
}

fn is_arrow(action: BoardInput) -> bool {
    binding_for(action)
        .and_then(|binding| binding.keys.first())
        .is_some_and(|spec| {
            matches!(
                spec.code,
                KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right
            )
        })
}

/// The keys of a group of actions for display: `Arrows` when they are the four arrow keys, else
/// the primary key of each action joined by `/`.
fn keys_text(actions: &[BoardInput]) -> String {
    if actions.len() > 1 && actions.iter().all(|action| is_arrow(*action)) {
        return t("board.guide.arrows").into_owned();
    }
    actions
        .iter()
        .filter_map(|action| primary_key(*action))
        .collect::<Vec<_>>()
        .join("/")
}

fn row(
    entry: &Entry,
    key_width: usize,
    width: usize,
    guide: &Guide<'_>,
    ctx: &ViewCtx<'_>,
    wrapped: bool,
) -> Vec<Line<'static>> {
    let usable = entry
        .actions
        .iter()
        .any(|action| guide.usable.contains(action));
    let (marker, style) = if usable {
        (
            available_mark(ctx),
            ctx.theme
                .style(Token::Text, Token::Surface)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        (" ", ctx.theme.style(Token::TextMuted, Token::Surface))
    };
    let keys = pad_right(&keys_text(entry.actions), key_width);
    let prefix = format!("{marker} {keys}{}", " ".repeat(KEY_GAP));
    if !wrapped {
        let label_width = width.saturating_sub(text_width(&prefix));
        return vec![Line::styled(
            format!("{prefix}{}", clip(&t(entry.label), label_width)),
            style,
        )];
    }
    wrapped_lines(&prefix, &t(entry.label), width)
        .into_iter()
        .map(|text| Line::styled(text, style))
        .collect()
}

/// The lines of the `Goal` section below its heading.
pub(super) fn goal(variant: Variant, width: usize, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let plain = ctx.theme.style(Token::Text, Token::Surface);
    wrap(&t(variant_ui(variant).goal_key), width)
        .into_iter()
        .map(|text| Line::styled(text, plain))
        .collect()
}

/// The lines of the section about the winnable check, for the guide window: the wins found, what
/// "winnable" means and what a level says.
pub(super) fn winnable_note(
    wins: &[String],
    width: usize,
    ctx: &ViewCtx<'_>,
) -> Vec<Line<'static>> {
    let plain = ctx.theme.style(Token::Text, Token::Surface);
    let key = primary_key(BoardCommand::Winnable).unwrap_or_default();
    let notes = [
        t("board.guide.winnable_note").into_owned(),
        tf("board.guide.level_note", &[("key", &key)]),
    ];
    wins.iter()
        .chain(&notes)
        .flat_map(|text| wrap(text, width))
        .map(|text| Line::styled(text, plain))
        .collect()
}

/// The lines of the `Keys` section below its heading, the `n` row last.
#[cfg(test)]
pub(super) fn keys(guide: &Guide<'_>, width: usize, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let (mut lines, new_game) = key_parts(guide, width, ctx, true, &[]);
    lines.extend(new_game);
    lines
}

fn covered(entry: &Entry, listed: &[BoardInput]) -> bool {
    !listed.is_empty()
        && !entry.actions.is_empty()
        && entry.actions.iter().all(|action| listed.contains(action))
}

/// The lines of the `Keys` section without its last entry, and the lines of that `n` row.
pub(super) fn key_parts(
    guide: &Guide<'_>,
    width: usize,
    ctx: &ViewCtx<'_>,
    wrapped: bool,
    listed: &[BoardInput],
) -> (Vec<Line<'static>>, Vec<Line<'static>>) {
    let waste_key = ctx.settings.effective_waste_key();
    let rows = entries(
        guide.variant,
        guide.undo_allowed,
        ctx.settings.quick_move,
        waste_key,
        ctx.settings.best_move,
    );
    let key_width = rows
        .iter()
        .map(|entry| text_width(&keys_text(entry.actions)))
        .max()
        .unwrap_or(0);
    let last = rows.len().saturating_sub(1);
    let mut lines = Vec::new();
    let mut new_game = Vec::new();
    for (index, entry) in rows.iter().enumerate() {
        if covered(entry, listed) {
            continue;
        }
        let built = row(entry, key_width, width, guide, ctx, wrapped);
        if index == last {
            new_game = built;
        } else {
            lines.extend(built);
        }
    }
    (lines, new_game)
}

/// The lines of the `Mouse` section below its heading.
pub(super) fn mouse(variant: Variant, width: usize, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let muted = ctx.theme.style(Token::TextMuted, Token::Surface);
    mouse_gestures(variant, ctx.settings.quick_move)
        .iter()
        .flat_map(|key| wrap(&t(key), width))
        .map(|text| Line::styled(text, muted))
        .collect()
}

#[cfg(test)]
mod tests {
    use oxysol_core::StockKind;

    use super::*;

    #[test]
    fn guide_entries_follow_variant_spec_for_runs_stock_and_waste() {
        for variant in Variant::ALL {
            let spec = variant.spec();
            let rows = entries(variant, true, true, WasteKey::Automatic, true);
            let has_label = |label: &str| rows.iter().any(|row| row.label == label);
            let has_action =
                |action: BoardInput| rows.iter().any(|row| row.actions.contains(&action));

            assert_eq!(has_label("board.guide.run"), spec.runs, "{variant:?}");
            assert_eq!(
                has_label("board.guide.select_pair"),
                spec.pair_removal,
                "{variant:?}"
            );
            assert_eq!(
                has_action(BoardInput::Command(BoardCommand::WasteQuickMove)),
                spec.waste_moves,
                "{variant:?}"
            );
            match spec.stock {
                StockKind::None => {
                    assert!(
                        !has_action(BoardInput::Command(BoardCommand::Stock)),
                        "{variant:?}"
                    );
                }
                StockKind::DealRows => {
                    assert!(has_label("board.guide.deal_row"), "{variant:?}");
                }
                StockKind::DrawToWaste => {
                    assert!(has_label("board.guide.stock"), "{variant:?}");
                }
            }
        }
    }
}
