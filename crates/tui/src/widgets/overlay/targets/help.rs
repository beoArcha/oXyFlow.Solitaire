//! The places of the help window, centred or docked.

use ratatui::layout::Rect;

use super::{Shown, button_regions};
use crate::headless::regions::{Regions, key_name};
use crate::widgets::overlay::dialog::Geometry;
use crate::widgets::overlay::{HelpTab, HelpWindow, dock, help, how_to_play, tabs};

/// The prefix keeps the places of the help window apart from those of the screen beside it when
/// it is docked.
pub(super) fn regions(
    state: &HelpWindow,
    geometry: &Geometry,
    shown: &Shown<'_>,
    regions: &mut Regions,
) {
    let placed = tabs::top_tabs(tabs::top_row(geometry.body));
    for tab in HelpTab::ALL {
        let id = format!("help_window.{}", key_name(tab.label_key()));
        regions.tab(id, placed.rect(tab));
    }
    if !state.tab.has_sub_tabs() {
        regions.button("help_window.previous", placed.previous);
        regions.button("help_window.next", placed.next);
    }
    button_regions(&["help_window.close"], geometry, regions);
    if state.tab == HelpTab::Rules {
        let scale = &help::scale_in(shown.area, shown.size).how_to_play;
        let row = how_to_play::view::parts(geometry.body).game_tabs;
        let games = how_to_play::view::tabs_for_selected(row, scale, state.rules.rules);
        regions.button("help_window.rules.previous", games.previous);
        regions.button("help_window.rules.next", games.next);
        for (family, rect) in &games.games {
            regions.tab(format!("help_window.rules.{}", family.key()), *rect);
        }
    }
}

/// Names the places of the help window docked at `rect`, which keeps every click inside it.
pub(crate) fn docked_regions(help: &HelpWindow, rect: Rect, regions: &mut Regions) {
    regions.button("help_window.close", dock::close_rect(rect));
    let [previous, next] = dock::tab_arrows(help, rect);
    regions.button("help_window.previous", previous);
    regions.button("help_window.next", next);
    if let Some([previous, next]) = dock::game_arrows(help, rect) {
        regions.button("help_window.rules.previous", previous);
        regions.button("help_window.rules.next", next);
    }
    regions.cover(rect);
}
