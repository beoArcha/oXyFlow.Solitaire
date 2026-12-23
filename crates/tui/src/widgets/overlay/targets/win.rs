//! The places of the win screen.

use super::{Shown, button_regions};
use crate::headless::regions::Regions;
use crate::widgets::overlay::{WinDialog, win, win_controls};

pub(super) fn regions(dialog: &WinDialog, shown: &Shown<'_>, regions: &mut Regions) {
    let layout = win::layout_of(shown.area, shown.board, shown.now, dialog, shown.size);
    let controls = &layout.controls;
    let name = |index| win::dev_focus(index).0;
    if dialog.win.sound_controls_active() {
        let mut row = dialog.win.sound_row.clone();
        win_controls::record_slider(&mut row, &dialog.win, dialog.focus, controls.slider);
        row.dev_regions(name(win::WIN_SLIDER), false, regions);
    }
    if let Some(rect) = controls.skip {
        regions.button(name(win::SKIP), rect);
    }
    regions.button(name(win::MUTE_NOW), controls.mute_now);
    regions.button(name(win::MUTE_ALWAYS), controls.mute_always);
    if !dialog.win.sound_controls_active() {
        regions.entry(name(win::WIN_SLIDER), controls.slider);
    }
    let buttons = [win::NEW_GAME, win::SAME_SEED, win::MENU].map(name);
    button_regions(&buttons, &layout.geometry, regions);
}
