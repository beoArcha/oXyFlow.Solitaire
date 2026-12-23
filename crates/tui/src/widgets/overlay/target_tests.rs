//! What the names in the dialogs that only a played game opens do when they are clicked.

use std::time::Instant;

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::targets::{Shown, dev_regions};
use super::{Modal, QuickOptions, TextDialog, WinDialog, handle_mouse};
use crate::action::{BoardCommand, BoardInput, Screen};
use crate::app::{SearchCommand, SearchProgress};
use crate::audio::AudioStatus;
use crate::headless::regions::Regions;
use crate::headless::targets::{Target, TargetKind};
use crate::layout::InterfaceSize;
use crate::screens::Effect;
use crate::screens::board::BoardScreen;
use crate::settings::Settings;

const AREA: Rect = Rect::new(0, 0, 100, 30);

fn targets(modal: &Modal, solver_works: bool) -> Vec<Target> {
    let mut regions = Regions::default();
    let shown = Shown {
        area: AREA,
        board: &BoardScreen::new(),
        now: Instant::now(),
        size: InterfaceSize::default(),
        solver_works,
    };
    dev_regions(modal, &shown, &mut regions);
    regions.targets()
}

fn kind_of(modal: &Modal, id: &str) -> Option<TargetKind> {
    let found = targets(modal, false)
        .into_iter()
        .find(|target| target.id == id);
    found.map(|target| target.kind)
}

fn click(mut modal: Modal, id: &str) -> Option<Effect> {
    let offered = targets(&modal, false);
    let target = offered.iter().find(|target| target.id == id)?;
    let press = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: target.x,
        row: target.y,
        modifiers: KeyModifiers::NONE,
    };
    handle_mouse(
        &mut modal,
        AREA,
        &BoardScreen::new(),
        Instant::now(),
        &press,
    )
}

fn undo() -> Effect {
    Effect::Board(BoardInput::Command(BoardCommand::Undo))
}

#[test]
fn a_win_with_sound_offers_the_volume_slider_and_its_switch() {
    let mut dialog = WinDialog::default();
    dialog.win.audio_status = AudioStatus::Ready;
    dialog.win.sound_enabled = true;
    let modal = Modal::Win(dialog);

    assert_eq!(kind_of(&modal, "win_volume"), Some(TargetKind::Slider));
    assert_eq!(
        kind_of(&modal, "win_volume.switch"),
        Some(TargetKind::Button)
    );
}

#[test]
fn a_win_without_sound_offers_the_volume_as_a_row_only() {
    let modal = Modal::Win(WinDialog::default());

    assert_eq!(kind_of(&modal, "win_volume"), Some(TargetKind::Entry));
    assert_eq!(kind_of(&modal, "win_volume.switch"), None);
}

#[test]
fn the_menu_button_of_a_win_leads_to_the_menu() {
    let effect = click(Modal::Win(WinDialog::default()), "menu");

    assert_eq!(effect, Some(Effect::Goto(Screen::MainMenu)));
}

#[test]
fn the_buttons_of_the_no_moves_dialog_do_what_their_names_say() {
    let dialog = |can_undo| Modal::Text(TextDialog::NoMoves { can_undo, focus: 0 });

    assert_eq!(click(dialog(true), "undo"), Some(undo()));
    assert_eq!(click(dialog(false), "restart"), Some(Effect::Restart));
}

#[test]
fn the_buttons_of_the_no_win_dialog_do_what_their_names_say() {
    let dialog = |can_undo| Modal::Text(TextDialog::NoWin { can_undo, focus: 0 });

    assert_eq!(click(dialog(true), "undo"), Some(undo()));
    assert_eq!(click(dialog(false), "restart"), Some(Effect::Restart));
}

#[test]
fn the_buttons_of_the_deal_search_do_what_their_names_say() {
    for (id, command) in [
        ("play_unproven", SearchCommand::PlayUnproven),
        ("more", SearchCommand::More),
        ("cancel", SearchCommand::Cancel),
    ] {
        let search = Modal::Text(TextDialog::Search(SearchProgress {
            variant: Variant::Klondike(DrawCount::One),
            tried: 40,
            cap: 40,
            capped: true,
            can_play_unproven: true,
            focus: 0,
            frame: 0,
            seconds: None,
        }));

        assert_eq!(click(search, id), Some(Effect::SearchStep(command)));
    }
}

#[test]
fn the_quick_options_offer_the_answers_only_while_the_solver_works() {
    let modal = Modal::Quick(QuickOptions::new(&Settings::default(), true));
    let offers = |solver_works| {
        let offered = targets(&modal, solver_works);
        offered.iter().any(|target| target.id == "answers")
    };

    assert!(offers(true));
    assert!(!offers(false));
}
