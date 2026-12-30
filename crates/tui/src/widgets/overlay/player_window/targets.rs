//! The places of the player window a click reaches by name.

use ratatui::layout::Rect;

use super::bar;
use super::rows::record_sound;
use super::view::{list_area, row_areas};
use super::{PlayerButton, PlayerWindow};
use crate::click_targets::Regions;
use crate::widgets::overlay::dialog::Geometry;
use crate::widgets::scrollbar;
use crate::widgets::slider::Slider;

/// A piece is named `piece.<id>`, by the id it has in the music manifest.
pub(in crate::widgets::overlay) fn dev_regions(
    state: &PlayerWindow,
    area: Rect,
    geometry: &Geometry,
    regions: &mut Regions,
) {
    let list = list_area(geometry.body);
    let metrics = state.metrics(area);
    if metrics.scrolls() {
        regions.cover(scrollbar::track_of(list));
    }
    let (timbre, sound, position) = row_areas(geometry.body);
    let mut progress = Slider::default();
    bar::record_bar(&mut progress, state, position);
    if state.playing.is_some() {
        regions.slider("progress", progress.track());
    } else {
        regions.entry("progress", position);
    }
    if state.available {
        let mut row = state.sound_row.clone();
        record_sound(&mut row, state.sound, sound);
        row.dev_regions("sound", false, regions);
    } else {
        regions.entry("sound", sound);
    }
    regions.entry("timbre", timbre);
    for (button, rect) in PlayerButton::ALL.iter().zip(&geometry.buttons) {
        regions.button(button_id(*button), *rect);
    }
    let shown = state.rows.iter().skip(metrics.offset);
    for (piece, line) in shown.zip(list.rows()) {
        regions.entry(format!("piece.{}", piece.id), line);
    }
}

const fn button_id(button: PlayerButton) -> &'static str {
    match button {
        PlayerButton::Previous => "previous",
        PlayerButton::Toggle => "toggle",
        PlayerButton::Next => "next",
        PlayerButton::Close => "close",
    }
}
