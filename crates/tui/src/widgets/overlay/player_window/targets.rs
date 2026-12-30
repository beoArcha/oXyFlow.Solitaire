//! The places of the player window a click reaches by name.

use ratatui::layout::Rect;

use super::bar;
use super::eq;
use super::rows::{record_sound, switch_gap_columns};
use super::speed;
use super::view::{list_area, row_areas};
use super::{PlayerButton, PlayerWindow};
use crate::audio::EQ_BANDS;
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
    let show_bands = state.shows_eq_bands();
    let list = list_area(geometry.body, show_bands);
    let metrics = state.metrics(area);
    if metrics.scrolls() {
        regions.cover(scrollbar::track_of(list));
    }
    let areas = row_areas(geometry.body, show_bands);
    let mut progress = Slider::default();
    bar::record_bar(&mut progress, state, areas.position);
    if state.playing.is_some() {
        regions.slider("progress", progress.track());
    } else {
        regions.entry("progress", areas.position);
    }
    let pad = " ".repeat(switch_gap_columns(state.sound, true));
    let mut speed_slider = Slider::default();
    speed::record_speed(&mut speed_slider, state, &pad, areas.speed);
    if state.available {
        regions.slider("speed", speed_slider.track());
    } else {
        regions.entry("speed", areas.speed);
    }
    if state.available {
        let mut row = state.sound_row.clone();
        record_sound(&mut row, state.sound, areas.sound);
        row.dev_regions("sound", false, regions);
    } else {
        regions.entry("sound", areas.sound);
    }
    regions.entry("timbre", areas.timbre);
    regions.entry("equalizer", areas.equalizer);
    if show_bands {
        for (band, &rect) in areas.bands.iter().take(EQ_BANDS).enumerate() {
            let id = format!("eq_band.{band}");
            if state.available {
                let mut slider = Slider::default();
                eq::record_band(&mut slider, state, band, rect);
                regions.slider(id, slider.track());
            } else {
                regions.entry(id, rect);
            }
        }
    }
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
