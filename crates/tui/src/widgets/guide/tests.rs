//! The guide's keys and legend: a usable key carries the available mark and never the focus
//! symbol, and the legend explains both marks in the current glyph set.

use std::time::Instant;

use oxysol_core::{DrawCount, StockKind, Variant};
use ratatui::text::Line;

use super::{Guide, available_mark, keys, legend, window_lines};
use crate::action::{BoardCommand, BoardInput, Nav};
use crate::app::FontFacts;
use crate::audio::AudioStatus;
use crate::glyphs::{Glyphs, is_wgl4};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::primary_key;
use crate::settings::{GlyphMode, Settings, WasteKey};
use crate::test_support::{TRUE_COLOR, contains_wrapped};
use crate::theme::{Theme, ThemeId};
use crate::view::ViewCtx;

const MODES: [GlyphMode; 2] = [GlyphMode::Unicode, GlyphMode::Ascii];
const KEYS_WIDTH: usize = 60;
const LEGEND_WIDTH: usize = 200;

fn context_with<R>(
    mode: GlyphMode,
    settings: Settings,
    check: impl FnOnce(&ViewCtx<'_>) -> R,
) -> R {
    let glyphs = Glyphs::new(mode);
    let theme = Theme::new(ThemeId::Dark, crate::caps::ColorDepth::TrueColor);
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &TRUE_COLOR,
        audio_status: AudioStatus::NoDevice,
        sound_styles: &[],
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: Instant::now(),
        font: FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    check(&ctx)
}

pub(super) fn with_ctx<R>(mode: GlyphMode, check: impl FnOnce(&ViewCtx<'_>) -> R) -> R {
    context_with(mode, Settings::for_caps(&TRUE_COLOR), check)
}

fn text(line: &Line<'_>) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

fn guide<'a>(usable: &'a [BoardInput], game: &'a [Line<'static>]) -> Guide<'a> {
    Guide {
        variant: Variant::Klondike(DrawCount::One),
        options: oxysol_core::GameOptions::DEFAULT,
        usable,
        undo_allowed: true,
        game,
        wins: &[],
        listed: &[],
    }
}

#[test]
fn usable_keys_carry_the_available_mark_and_never_the_focus_symbol() {
    for mode in MODES {
        with_ctx(mode, |ctx| {
            let usable = [
                BoardInput::Command(BoardCommand::Hint),
                BoardInput::Nav(Nav::Left),
            ];
            let game = [];
            let lines: Vec<String> = keys::keys(&guide(&usable, &game), KEYS_WIDTH, ctx)
                .iter()
                .map(text)
                .collect();
            let mark = available_mark(ctx);
            assert!(
                lines
                    .iter()
                    .all(|line| !line.contains('▶') && !line.starts_with(ctx.glyphs.focus_left)),
                "the Keys section shows the focus symbol: {lines:?}"
            );
            assert_eq!(
                lines.iter().filter(|line| line.starts_with(mark)).count(),
                2,
                "the usable keys are not all marked: {lines:?}"
            );
        });
    }
}

#[test]
fn the_keys_section_lists_n_as_new_game_in_every_locale() {
    for locale in Locale::offered() {
        set_locale(locale);
        for mode in MODES {
            with_ctx(mode, |ctx| {
                let usable = [BoardInput::Command(BoardCommand::NewGame)];
                let game = [];
                let lines: Vec<String> = keys::keys(&guide(&usable, &game), KEYS_WIDTH, ctx)
                    .iter()
                    .map(text)
                    .collect();
                let label = t("board.guide.new_game");
                let expected: Vec<&str> = std::iter::once("n")
                    .chain(label.split_whitespace())
                    .collect();
                let mark = available_mark(ctx);
                let listed = lines.iter().any(|line| {
                    let words: Vec<&str> = line.split_whitespace().collect();
                    words.first() == Some(&mark) && words[1..] == expected[..]
                });
                assert!(
                    listed,
                    "{locale:?} {mode:?}: no `n` row for new game in {lines:?}"
                );
            });
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_available_mark_is_wgl4_or_ascii() {
    with_ctx(GlyphMode::Unicode, |ctx| {
        let mark = available_mark(ctx);
        assert!(mark.chars().all(is_wgl4), "{mark:?} is not WGL4");
    });
    with_ctx(GlyphMode::Ascii, |ctx| {
        assert!(available_mark(ctx).is_ascii());
    });
}

#[test]
fn the_legend_explains_the_focus_symbol_and_the_available_mark() {
    for mode in MODES {
        with_ctx(mode, |ctx| {
            let shown: String = legend::lines(LEGEND_WIDTH, ctx).iter().map(text).collect();
            let focus = format!(
                "{} {}",
                ctx.glyphs.focus_left,
                t("board.guide.legend_focus")
            );
            let available = format!(
                "{} {}",
                available_mark(ctx),
                t("board.guide.legend_available")
            );
            assert!(shown.contains(&focus), "no focus entry in {shown:?}");
            assert!(
                shown.contains(&available),
                "no available entry in {shown:?}"
            );
        });
    }
}

#[test]
fn the_legend_draws_focus_and_picked_with_card_mark_styles() {
    with_ctx(GlyphMode::Unicode, |ctx| {
        let lines = legend::lines(LEGEND_WIDTH, ctx);
        let spans: Vec<_> = lines.iter().flat_map(|line| &line.spans).collect();
        let focus = spans
            .iter()
            .find(|span| span.content.as_ref() == ctx.glyphs.focus_left)
            .expect("focus symbol span");
        assert_eq!(
            focus.style,
            ctx.theme
                .card_frame_style(ctx.settings.card_face, crate::theme::Token::BorderFocus)
        );
        let picked = spans
            .iter()
            .find(|span| span.content.as_ref() == ctx.glyphs.selected)
            .expect("picked symbol span");
        assert_eq!(
            picked.style,
            ctx.theme
                .card_frame_style(ctx.settings.card_face, crate::theme::Token::Selection)
        );
    });
}

#[test]
fn the_legend_doubles_and_bolds_focus_in_low_vision() {
    let settings = Settings {
        low_vision: true,
        ..Settings::for_caps(&TRUE_COLOR)
    };
    context_with(GlyphMode::Unicode, settings, |ctx| {
        let lines = legend::lines(LEGEND_WIDTH, ctx);
        let doubled = format!("{}{}", ctx.glyphs.focus_left, ctx.glyphs.focus_left);
        let focus = lines
            .iter()
            .flat_map(|line| &line.spans)
            .find(|span| span.content.as_ref() == doubled)
            .expect("doubled focus symbol span");
        assert!(
            focus
                .style
                .add_modifier
                .contains(ratatui::style::Modifier::BOLD)
        );
    });
}

#[test]
fn every_guide_label_fits_the_window_in_every_offered_locale() {
    let static_keys = [
        "board.guide.game_title",
        "board.guide.goal_title",
        "board.guide.keys_title",
        "board.guide.mouse_title",
        "board.guide.legend_title",
        "board.guide.legend_focus",
        "board.guide.legend_picked",
        "board.guide.legend_target",
        "board.guide.legend_hint",
        "board.guide.legend_available",
        "board.guide.arrows",
        "board.guide.move",
        "board.guide.back",
        "board.guide.zoom",
        "board.guide.copy_seed",
        "board.guide.rules",
        "board.guide.help",
        "board.guide.winnable",
        "board.guide.winnable_title",
        "board.guide.winnable_note",
        "board.guide.hint_best",
        "board.guide.new_game",
        "board.guide.mouse.double_click",
        "board.guide.mouse.right_click",
    ];
    let mut failures = Vec::new();
    for locale in Locale::offered() {
        set_locale(locale);
        for variant in Variant::ALL {
            let wins = vec![
                tf("board.guide.win_deal", &[("level", "A"), ("moves", "60")]),
                tf("board.guide.win_here", &[("level", "A"), ("moves", "60")]),
            ];
            let settings = Settings::for_caps(&TRUE_COLOR);
            context_with(GlyphMode::Unicode, settings, |ctx| {
                let content = Guide {
                    variant,
                    options: oxysol_core::GameOptions::DEFAULT,
                    usable: &[],
                    undo_allowed: true,
                    game: &[],
                    wins: &wins,
                    listed: &[],
                };
                let width = crate::widgets::overlay::guide_window::TEXT_WIDTH;
                let lines = window_lines(&content, width, ctx);
                let drawn: Vec<String> = lines.iter().map(text).collect();
                let context = format!("{locale:?} {variant:?}");
                for line in &drawn {
                    if crate::text::width(line) > width {
                        failures.push(format!("{context}: line too wide: {line:?}"));
                    }
                }
                let joined = drawn.join("\n");
                for key in static_keys {
                    let expected = t(key);
                    if !contains_wrapped(&joined, &expected) {
                        failures.push(format!("{context}: missing {key} {expected:?}"));
                    }
                }
                let key = primary_key(BoardCommand::Winnable).unwrap_or_default();
                let level_note = tf("board.guide.level_note", &[("key", &key)]);
                if !contains_wrapped(&joined, &level_note) {
                    failures.push(format!("{context}: missing level_note {level_note:?}"));
                }
                for win in &wins {
                    if !contains_wrapped(&joined, win) {
                        failures.push(format!("{context}: missing win line {win:?}"));
                    }
                }
                let spec = variant.spec();
                let quick = if spec.waste_moves {
                    "board.guide.quick_waste"
                } else {
                    "board.guide.quick"
                };
                let mut expected_keys = vec![quick];
                if spec.runs {
                    expected_keys.push("board.guide.run");
                }
                let waste_only = spec.foundation == oxysol_core::FoundationOrder::None;
                expected_keys.push(if spec.pair_removal {
                    "board.guide.select_pair"
                } else if waste_only {
                    "board.guide.select_waste"
                } else {
                    "board.guide.select"
                });
                expected_keys.push(if waste_only {
                    "board.guide.mouse.click_waste"
                } else {
                    "board.guide.mouse.click"
                });
                if spec.stock == StockKind::DealRows {
                    expected_keys.push("board.guide.deal_row");
                } else if spec.stock == StockKind::RefillGrid {
                    expected_keys.push("board.guide.close_gaps");
                } else if variant.has_stock() {
                    expected_keys.push("board.guide.stock");
                }
                if variant.has_redeal() {
                    expected_keys.push("board.guide.redeal");
                }
                if spec.stock == StockKind::RefillGrid {
                    expected_keys.push("board.guide.mouse.close_gaps");
                } else if variant.has_stock() {
                    expected_keys.push("board.guide.mouse.stock");
                }
                if variant.has_redeal() {
                    expected_keys.push("board.guide.mouse.redeal");
                }
                for key in expected_keys {
                    let expected = t(key);
                    if !contains_wrapped(&joined, &expected) {
                        failures.push(format!("{context}: missing {key} {expected:?}"));
                    }
                }
                let goal = t(crate::game_ui::variant_ui::variant_ui(variant).goal_key);
                if !contains_wrapped(&joined, &goal) {
                    failures.push(format!("{context}: missing goal {goal:?}"));
                }
            });
        }
        let settings = Settings {
            waste_key: WasteKey::SemiAutomatic,
            best_move: false,
            ..Settings::for_caps(&TRUE_COLOR)
        };
        context_with(GlyphMode::Unicode, settings, |ctx| {
            let content = Guide {
                variant: Variant::Klondike(DrawCount::One),
                options: oxysol_core::GameOptions::DEFAULT,
                usable: &[],
                undo_allowed: true,
                game: &[],
                wins: &[],
                listed: &[],
            };
            let width = crate::widgets::overlay::guide_window::TEXT_WIDTH;
            let lines = window_lines(&content, width, ctx);
            let joined = lines.iter().map(text).collect::<Vec<_>>().join("\n");
            for key in [
                "board.guide.quick",
                "board.guide.waste_to_here",
                "board.guide.hint",
            ] {
                let expected = t(key);
                if !contains_wrapped(&joined, &expected) {
                    failures.push(format!(
                        "{locale:?} semi-automatic: missing {key} {expected:?}"
                    ));
                }
            }
        });
    }
    set_locale(Locale::EnUs);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
