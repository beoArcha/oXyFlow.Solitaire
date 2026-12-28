//! The rows and buttons of the quick options a click reaches by name.

use super::{AID_START, EFFECTS, GAME_MUSIC, QuickOptions, SOUND, parts};
use crate::click_targets::{Regions, key_name};
use crate::settings::Aid;
use crate::widgets::overlay::dialog::Geometry;
use crate::widgets::overlay::quick_buttons::QuickButton;
use crate::widgets::overlay::quick_sound;

/// Names the places inside the box. The prefix keeps the best-move switch apart from the
/// button of the same name. A click on the answers only stops the solver.
pub(in crate::widgets::overlay) fn dev_regions(
    state: &QuickOptions,
    geometry: &Geometry,
    solver_works: bool,
    regions: &mut Regions,
) {
    let parts = parts(geometry.body);
    let row = |index: usize| parts.rows.get(index).copied().unwrap_or_default();
    quick_sound::dev_regions(state, [row(SOUND), row(GAME_MUSIC), row(EFFECTS)], regions);
    if solver_works {
        regions.button("answers", parts.answers);
    }
    for (offset, aid) in Aid::ALL.iter().enumerate() {
        let id = format!("option.{}", key_name(aid.label_key()));
        regions.entry(id, row(AID_START + offset));
    }
    let buttons = QuickButton::visible(state.aids.best_move);
    for (button, rect) in buttons.iter().zip(&geometry.buttons) {
        regions.button(button.dev_id(), *rect);
    }
}
