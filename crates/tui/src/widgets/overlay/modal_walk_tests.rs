//! The walk over one modal of every `Modal` variant: its size, its drawing, the focus index it
//! reports and the keys it answers.

use std::time::Instant;

use oxysol_core::GameFamily;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;

use super::render_tests::{assert_renders_cleanly, timed_board};
use super::{
    GraphicsCheck, GuideWindow, HelpTab, HelpWindow, HowToPlay, MovesWindow, PlayerWindow,
    QuickOptions, TextDialog,
};
use crate::Modal;
use crate::action::{Action, Nav};
use crate::app::SearchProgress;
use crate::i18n::{self, Locale};
use crate::screens::Effect;
use crate::settings::Settings;

const WALK_SIZE: (u16, u16) = (100, 30);

/// One open modal of every variant, with every help tab, both no-moves buttons and a capped search.
fn all_modals() -> Vec<Modal> {
    let settings = Settings::default();
    let search = SearchProgress {
        variant: oxysol_core::Variant::Klondike(oxysol_core::DrawCount::One),
        tried: 3,
        cap: 40,
        capped: true,
        can_play_unproven: true,
        focus: 0,
        frame: 0,
        seconds: None,
    };
    vec![
        Modal::help(),
        Modal::Help(HelpWindow::for_rules(HowToPlay::new(GameFamily::Klondike))),
        Modal::Help(HelpWindow::for_command_line()),
        Modal::Guide(GuideWindow::new(40)),
        Modal::Moves(MovesWindow::new(Vec::new())),
        Modal::Quick(QuickOptions::new(&settings, true)),
        Modal::Player(PlayerWindow::default()),
        Modal::win(),
        Modal::pause(true),
        Modal::confirm("board.confirm.quit", Effect::Quit),
        Modal::Text(TextDialog::GraphicsCheck(GraphicsCheck::new(
            &settings,
            false,
            Effect::None,
        ))),
        Modal::alert("common.error.storage"),
        Modal::Text(TextDialog::Search(search)),
        Modal::no_moves(true),
        Modal::no_moves(false),
        Modal::no_win(true),
        Modal::no_win(false),
    ]
}

/// The focused element the walk expects and whether Enter answers with an effect. The match is
/// exhaustive, so every new `Modal` variant has to decide both here.
fn focus_and_enter(modal: &Modal) -> (usize, bool) {
    match modal {
        Modal::Help(state) => match state.tab {
            HelpTab::Keys | HelpTab::Rules | HelpTab::CommandLine => (0, true),
        },
        Modal::Guide(_) => (0, true),
        Modal::Moves(state) => (state.focus, true),
        Modal::Quick(state) => (state.focus, false),
        Modal::Player(_) => (0, false),
        Modal::Win(dialog) => (dialog.focus, true),
        Modal::Text(dialog) => (dialog.focus_index(), true),
    }
}

#[test]
fn one_modal_of_every_variant_is_sized_drawn_and_answers_its_keys() {
    let now = Instant::now();
    let area = Rect::new(0, 0, WALK_SIZE.0, WALK_SIZE.1);
    let board = timed_board(now);
    for modal in all_modals() {
        let geometry = super::geometry(area, &modal, &board, now);
        assert!(
            geometry.frame.width > 0 && geometry.frame.height > 0,
            "{modal:?}"
        );
        assert!(
            geometry.frame.right() <= area.right() && geometry.frame.bottom() <= area.bottom(),
            "{modal:?} does not fit the screen"
        );
        assert_renders_cleanly(&modal, Locale::EnUs, true, WALK_SIZE);

        let (focus, enter_answers) = focus_and_enter(&modal);
        assert_eq!(super::focus_index(&modal), focus, "{modal:?}");

        let mut modal = modal;
        let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(
            super::handle(&mut modal, &enter, Some(Action::Nav(Nav::Select))).is_some(),
            enter_answers,
            "{modal:?} answers Enter wrongly"
        );
        let escape = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        assert!(
            super::handle(&mut modal, &escape, Some(Action::Nav(Nav::Back))).is_some(),
            "{modal:?} does not close on Esc"
        );
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn every_overlay_renders_in_every_locale_and_glyph_mode_at_the_main_size() {
    for modal in all_modals() {
        for locale in Locale::offered() {
            for unicode in [true, false] {
                assert_renders_cleanly(&modal, locale, unicode, WALK_SIZE);
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn every_overlay_renders_at_the_large_size_in_the_source_locale() {
    for modal in all_modals() {
        for unicode in [true, false] {
            assert_renders_cleanly(&modal, Locale::EnUs, unicode, (160, 50));
        }
    }
    i18n::set_locale(Locale::EnUs);
}
