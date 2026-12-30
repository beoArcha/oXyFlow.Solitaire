//! What the board and the side panels record, checked by the linter: cut frames and cut text.

use std::time::Instant;

use oxysol_core::{DrawCount, PileRef, SuitCount, Variant, deal};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;

use super::tests::{base_snapshot, codes};
use super::{LayoutWarning, LintCode, LintInput, check};
use crate::action::{BoardCommand, BoardInput};
use crate::app::FontFacts;
use crate::audio::AudioStatus;
use crate::game_ui::family_ui;
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale};
use crate::layout::{BoardGeometry, InterfaceSize, Room, compute_for_scale};
use crate::settings::{AuraStyle, DockSide, GlyphMode, Settings};
use crate::test_support::TRUE_COLOR;
use crate::theme::{Theme, ThemeId};
use crate::trace::capture;
use crate::view::ViewCtx;
use crate::widgets::aura;
use crate::widgets::footer::{self, Segment};
use crate::widgets::guide::{self, Guide};
use crate::widgets::moves::{self, MoveEntry};
use crate::widgets::overlay::HelpWindow;
use crate::widgets::overlay::dock::{self, DockState, dock_view};
use crate::widgets::pile::{CardPos, Marks};

const VIEWPORT: Rect = Rect::new(0, 0, 200, 60);

fn lint(
    settings: &Settings,
    draw: impl FnOnce(&mut ratatui::Frame<'_>, &ViewCtx<'_>),
) -> Vec<LayoutWarning> {
    let glyphs = Glyphs::new(GlyphMode::Unicode);
    let theme = Theme::new(ThemeId::Dark, crate::caps::ColorDepth::TrueColor);
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings,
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
    let mut terminal = Terminal::new(TestBackend::new(VIEWPORT.width, VIEWPORT.height)).unwrap();
    let (_, trace) = capture(VIEWPORT, || {
        terminal.draw(|frame| draw(frame, &ctx)).unwrap();
    });
    check(&LintInput {
        trace: &trace,
        snapshot: &base_snapshot(),
        buffer: terminal.backend().buffer(),
        prev_snapshot: None,
        frame_id: 1,
    })
}

fn spider(area: Rect, margin: u16) -> BoardGeometry {
    let variant = Variant::Spider(SuitCount::Four);
    let piles = deal(variant, 1).piles();
    let room = Room { area, margin };
    let board = family_ui(variant.family()).board;
    compute_for_scale(board, variant, &piles, room, None, false, InterfaceSize::M)
}

fn aura_of_the_stock(area: Rect, settings: &Settings) -> Vec<LayoutWarning> {
    let geometry = spider(area, settings.aura_rings());
    let marks = Marks {
        focus: Some(CardPos {
            pile: PileRef::Stock,
            index: 0,
        }),
        ..Marks::default()
    };
    lint(settings, |frame, ctx| {
        aura::draw(frame.buffer_mut(), area, &geometry, &marks, ctx);
    })
}

/// A key line of 100 columns.
const FULL_ROW: &str = "s: turn stock | h: hint | Shift+R: restart | o: options | p: pause | v: moves | Esc: menu | ?: keys.";

/// The width at which ten columns of the smallest cards leave no cell beside them.
const FULL_WIDTH: u16 = 80;

#[test]
fn a_card_at_the_edge_of_the_board_has_its_frame_cut() {
    for aura_style in [AuraStyle::Halo, AuraStyle::Frame] {
        let settings = Settings {
            aura_style,
            ..Settings::for_caps(&TRUE_COLOR)
        };

        let cut = aura_of_the_stock(Rect::new(0, 0, FULL_WIDTH, 40), &settings);
        let whole = aura_of_the_stock(Rect::new(0, 0, FULL_WIDTH + 1, 40), &settings);

        assert_eq!(
            codes(&cut),
            [LintCode::RectClipOrOverflow],
            "{aura_style:?}"
        );
        assert_eq!(codes(&whole), [], "{aura_style:?}");
    }
}

#[test]
fn a_board_without_an_aura_needs_no_room_for_one() {
    let settings = Settings {
        aura_style: AuraStyle::MarksOnly,
        ..Settings::for_caps(&TRUE_COLOR)
    };

    let found = aura_of_the_stock(Rect::new(0, 0, FULL_WIDTH, 40), &settings);

    assert_eq!(codes(&found), []);
}

fn guide_with(fact: &'static str, width: u16) -> Vec<LayoutWarning> {
    lint(&Settings::for_caps(&TRUE_COLOR), |frame, ctx| {
        let guide = Guide {
            variant: Variant::Klondike(DrawCount::One),
            options: oxysol_core::GameOptions::DEFAULT,
            usable: &[],
            undo_allowed: true,
            game: &[Line::raw(fact)],
            wins: &[],
            listed: &[],
        };
        guide::draw(frame.buffer_mut(), Rect::new(0, 0, width, 60), &guide, ctx);
    })
}

#[test]
fn a_guide_panel_reports_the_texts_it_cuts() {
    let fact = "This deal: winnable, very hard, 212 moves";

    let narrow = guide_with(fact, 40);
    let wide = guide_with(fact, 60);

    assert_eq!(codes(&narrow), [LintCode::RectClipOrOverflow]);
    assert_eq!(codes(&wide), []);
}

#[test]
fn a_guide_panel_wraps_a_key_label_instead_of_cutting_it() {
    let narrow = guide_with("Moves: 0", 26);

    let cut = narrow.iter().filter(|warning| {
        warning.code == LintCode::RectClipOrOverflow && warning.message.contains("guide_panel")
    });
    assert_eq!(cut.count(), 0, "{narrow:?}");
}

fn moves_panel(area: Rect) -> Vec<LayoutWarning> {
    let entry = |command, label: &str, reason: Option<&str>| MoveEntry {
        action: BoardInput::Command(command),
        label: label.to_owned(),
        key: "Shift+D".to_owned(),
        active: reason.is_none(),
        reason: reason.map(str::to_owned),
    };
    let entries = [
        entry(BoardCommand::Redeal, "Deal the cards again", None),
        entry(BoardCommand::Undo, "Undo", Some("Undo is off in this game")),
    ];
    lint(&Settings::for_caps(&TRUE_COLOR), |frame, ctx| {
        moves::draw(frame.buffer_mut(), area, &entries, None, ctx);
    })
}

#[test]
fn a_moves_panel_wraps_a_long_label_and_reason_when_it_has_the_rows() {
    let narrow = moves_panel(Rect::new(0, 0, 28, 20));
    let wide = moves_panel(Rect::new(0, 0, 40, 20));

    assert_eq!(codes(&narrow), []);
    assert_eq!(codes(&wide), []);
}

#[test]
fn a_moves_panel_reports_a_shortened_label_when_the_rows_are_missing() {
    let short = moves_panel(Rect::new(0, 0, 28, 3));

    assert!(
        short.iter().any(|warning| {
            warning.code == LintCode::RectClipOrOverflow
                && warning.message.starts_with("Text `moves_panel`")
        }),
        "{short:?}"
    );
}

#[test]
fn a_moves_panel_reports_the_entries_below_its_last_row() {
    let short = moves_panel(Rect::new(0, 0, 40, 3));

    assert_eq!(codes(&short), [LintCode::RectClipOrOverflow]);
}

fn docked_help(width: u16, focused: bool) -> Vec<LayoutWarning> {
    lint(&Settings::for_caps(&TRUE_COLOR), |frame, ctx| {
        let rect = Rect::new(VIEWPORT.width - width, 0, width, VIEWPORT.height);
        let help = HelpWindow::for_command_line();
        let state = DockState {
            focused,
            ..DockState::default()
        };
        dock_view::draw_help(frame, rect, &help, &state, DockSide::Right, ctx);
    })
}

fn cut_on_row(warnings: &[LayoutWarning], row: u16) -> bool {
    warnings
        .iter()
        .any(|warning| warning.code == LintCode::RectClipOrOverflow && warning.rect.y == row)
}

#[test]
fn docked_help_reports_a_footer_cut_by_its_close_button() {
    let narrow = docked_help(15, false);
    let wide = docked_help(60, false);

    assert!(cut_on_row(&narrow, VIEWPORT.height - 2), "{narrow:?}");
    assert_eq!(codes(&wide), []);
}

#[test]
fn a_docked_title_may_be_shortened_but_not_squeezed_out() {
    let shortened = docked_help(22, true);
    let squeezed = docked_help(21, true);

    assert!(!cut_on_row(&shortened, 0), "{shortened:?}");
    assert!(cut_on_row(&squeezed, 0), "{squeezed:?}");
}

#[test]
fn the_narrowest_docked_help_is_clean_in_every_language() {
    let mut reported = Vec::new();
    for locale in Locale::offered() {
        set_locale(locale);
        for focused in [false, true] {
            for warning in docked_help(dock::MIN_WIDTH, focused) {
                reported.push(format!(
                    "{} focused={focused}: {}",
                    locale.id(),
                    warning.message
                ));
            }
        }
    }
    set_locale(Locale::EnUs);
    assert!(reported.is_empty(), "{reported:#?}");
}

#[test]
fn a_guide_panel_too_short_for_its_keys_reports_its_height() {
    let of_height = |height| {
        lint(&Settings::for_caps(&TRUE_COLOR), |frame, ctx| {
            let guide = Guide {
                variant: Variant::Klondike(DrawCount::One),
                options: oxysol_core::GameOptions::DEFAULT,
                usable: &[],
                undo_allowed: true,
                game: &[Line::raw("Moves: 0")],
                wins: &[],
                listed: &[],
            };
            guide::draw(frame.buffer_mut(), Rect::new(0, 0, 60, height), &guide, ctx);
        })
    };

    let without_keys = of_height(5);
    let whole = of_height(60);

    assert_eq!(codes(&without_keys), [LintCode::RectClipOrOverflow]);
    assert_eq!(codes(&whole), []);
}

#[test]
fn a_row_drawn_against_a_real_panel_touches_its_border() {
    let beside_the_panel = |text: &'static str| {
        lint(&Settings::for_caps(&TRUE_COLOR), |frame, ctx| {
            let row = Rect::new(0, 5, 100, 1);
            let segments = [Segment::plain(text)];
            let style = ctx.theme.base();
            footer::draw(frame, row, &segments, Alignment::Left, style, ctx);
            let panel = Rect::new(100, 0, 40, 20);
            moves::draw(frame.buffer_mut(), panel, &[], None, ctx);
        })
    };

    let full = beside_the_panel(FULL_ROW);
    let shorter = beside_the_panel(&FULL_ROW[1..]);

    assert_eq!(codes(&full), [LintCode::TextTouchesBorder]);
    assert_eq!(codes(&shorter), []);
}
