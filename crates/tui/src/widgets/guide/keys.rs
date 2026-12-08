//! The `Keys`, `Mouse` and `Goal` sections of the guide panel: the keys in a table generated from
//! the key table, the mouse gestures and the goal of the game. Keys usable at this moment are
//! marked with a symbol and drawn bold, so they stand out without color.

use oxysol_core::{StockKind, Variant};
use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;
use ratatui::text::Line;

use super::{Guide, available_mark};
use crate::action::Action;
use crate::i18n::t;
use crate::input::{binding_for, primary_key};
use crate::screens::{ViewCtx, variant_ui};
use crate::settings::WasteKey;
use crate::theme::Token;
use crate::widgets::text::{clip, wrap};

const KEY_GAP: usize = 2;
const MARKER_WIDTH: usize = 2;
const MOUSE_CLICK: &str = "board.guide.mouse.click";
const MOUSE_DOUBLE: &str = "board.guide.mouse.double_click";
const MOUSE_STOCK: &str = "board.guide.mouse.stock";
const MOUSE_RIGHT: &str = "board.guide.mouse.right_click";

struct Entry {
    actions: &'static [Action],
    label: &'static str,
}

const fn entry(actions: &'static [Action], label: &'static str) -> Entry {
    Entry { actions, label }
}

fn entries(
    variant: Variant,
    undo_allowed: bool,
    quick_move: bool,
    waste_key: WasteKey,
) -> Vec<Entry> {
    let spec = variant.spec();
    let mut rows = vec![
        entry(
            &[Action::Up, Action::Down, Action::Left, Action::Right],
            "board.guide.move",
        ),
        entry(
            &[Action::Select],
            if spec.pair_removal {
                "board.guide.select_pair"
            } else {
                "board.guide.select"
            },
        ),
        entry(&[Action::Back], "board.guide.back"),
    ];
    if quick_move {
        match (spec.waste_moves, waste_key.display()) {
            (true, Some(display)) if waste_key == WasteKey::SemiAutomatic => {
                rows.push(entry(&[Action::QuickMove], "board.guide.quick"));
                rows.push(entry(&[Action::WasteQuickMove], display.guide_key));
            }
            (true, Some(display)) => {
                rows.push(entry(
                    &[Action::QuickMove, Action::WasteQuickMove],
                    display.guide_key,
                ));
            }
            _ => rows.push(entry(&[Action::QuickMove], "board.guide.quick")),
        }
    }
    if spec.runs {
        rows.push(entry(
            &[Action::RunMore, Action::RunLess],
            "board.guide.run",
        ));
    }
    rows.push(entry(
        &[Action::ZoomIn, Action::ZoomOut, Action::ZoomAuto],
        "board.guide.zoom",
    ));
    match spec.stock {
        StockKind::None => {}
        StockKind::DealRows => rows.push(entry(&[Action::Stock], "board.guide.deal_row")),
        StockKind::DrawToWaste => rows.push(entry(&[Action::Stock], "board.guide.stock")),
    }
    if undo_allowed {
        rows.push(entry(
            &[Action::Undo, Action::Redo],
            "board.guide.undo_redo",
        ));
    }
    rows.extend([
        entry(&[Action::Hint], "board.guide.hint"),
        entry(&[Action::Winnable], "board.guide.winnable"),
        entry(&[Action::CopySeed], "board.guide.copy_seed"),
        entry(&[Action::Rules], "board.guide.rules"),
        entry(&[Action::Help], "board.guide.help"),
        entry(&[Action::NewGame], "board.guide.new_game"),
    ]);
    rows
}

fn mouse_gestures(variant: Variant, quick_move: bool) -> Vec<&'static str> {
    let mut gestures = vec![MOUSE_CLICK];
    gestures.extend(quick_move.then_some(MOUSE_DOUBLE));
    gestures.extend(variant.has_stock().then_some(MOUSE_STOCK));
    gestures.push(MOUSE_RIGHT);
    gestures
}

fn is_arrow(action: Action) -> bool {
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
fn keys_text(actions: &[Action]) -> String {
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
) -> Line<'static> {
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
    let keys = keys_text(entry.actions);
    let label_width = width.saturating_sub(MARKER_WIDTH + key_width + KEY_GAP);
    let text = format!(
        "{marker} {keys:<key_width$}{}{}",
        " ".repeat(KEY_GAP),
        clip(&t(entry.label), label_width)
    );
    Line::styled(text, style)
}

/// The lines of the `Goal` section below its heading.
pub(super) fn goal(variant: Variant, width: usize, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let plain = ctx.theme.style(Token::Text, Token::Surface);
    wrap(&t(variant_ui(variant).goal_key), width)
        .into_iter()
        .map(|text| Line::styled(text, plain))
        .collect()
}

/// The lines of the section that says what "winnable" means, for the guide window.
pub(super) fn winnable_note(width: usize, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let plain = ctx.theme.style(Token::Text, Token::Surface);
    wrap(&t("board.guide.winnable_note"), width)
        .into_iter()
        .map(|text| Line::styled(text, plain))
        .collect()
}

/// The lines of the `Keys` section below its heading, the `n` row last.
pub(super) fn keys(guide: &Guide<'_>, width: usize, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let waste_key = ctx.settings.effective_waste_key();
    let rows = entries(
        guide.variant,
        guide.undo_allowed,
        ctx.settings.quick_move,
        waste_key,
    );
    let key_width = rows
        .iter()
        .map(|entry| keys_text(entry.actions).chars().count())
        .max()
        .unwrap_or(0);
    rows.iter()
        .map(|entry| row(entry, key_width, width, guide, ctx))
        .collect()
}

/// The lines of the `Mouse` section below its heading.
pub(super) fn mouse(variant: Variant, width: usize, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let muted = ctx.theme.style(Token::TextMuted, Token::Surface);
    mouse_gestures(variant, ctx.settings.quick_move)
        .iter()
        .map(|key| Line::styled(clip(&t(key), width), muted))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guide_entries_follow_variant_spec_for_runs_stock_and_waste() {
        for variant in Variant::ALL {
            let spec = variant.spec();
            let rows = entries(variant, true, true, WasteKey::Automatic);
            let has_label = |label: &str| rows.iter().any(|row| row.label == label);
            let has_action = |action: Action| rows.iter().any(|row| row.actions.contains(&action));

            assert_eq!(has_label("board.guide.run"), spec.runs, "{variant:?}");
            assert_eq!(
                has_label("board.guide.select_pair"),
                spec.pair_removal,
                "{variant:?}"
            );
            assert_eq!(
                has_action(Action::WasteQuickMove),
                spec.waste_moves,
                "{variant:?}"
            );
            match spec.stock {
                StockKind::None => {
                    assert!(!has_action(Action::Stock), "{variant:?}");
                }
                StockKind::DealRows => {
                    assert!(has_label("board.guide.deal_row"), "{variant:?}");
                }
                StockKind::DrawToWaste => {
                    assert!(has_label("board.guide.stock"), "{variant:?}");
                }
            }
        }
        assert!(
            !entries(Variant::Golf, true, true, WasteKey::Automatic)
                .iter()
                .any(|row| row.label == "board.guide.run")
        );
    }
}
