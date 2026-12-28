//! What is stored about the seasons, and the switch.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Season;
use crate::settings::Settings;

/// The turn before the first one. An entry with it is void, but it is there, so a merge writes it.
const NO_TURN: u32 = 0;

/// The stored state of the seasons by [`Season::id`]. A season that is not here is off, and one that
/// this version does not know is kept as it is.
///
/// Windows that are open at the same time merge their settings key by key, and such a merge never
/// removes a key. Nothing is therefore said by a missing key: a season that goes off stays here
/// with `on = false`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Seasons(BTreeMap<String, SeasonState>);

/// The stored state of one season.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SeasonState {
    pub on: bool,
    /// Counts up each time any season is turned on, so the highest number is the season that was
    /// turned on last. It is no time, so a clock that goes back cannot change the order.
    turn: u32,
    /// The settings the player changed while the season was on, each with the turn of that moment.
    /// The season leaves these alone until its next turn, which makes the older entries void.
    changed: BTreeMap<String, u32>,
}

impl SeasonState {
    pub(super) fn leaves_alone(&self, setting: &str) -> bool {
        self.changed.get(setting) == Some(&self.turn)
    }
}

impl Seasons {
    pub fn is_on(&self, season: &Season) -> bool {
        self.0.get(season.id).is_some_and(|state| state.on)
    }

    /// The same seasons, all of them off.
    #[must_use]
    pub(crate) fn all_off(&self) -> Self {
        let mut seasons = self.clone();
        for state in seasons.0.values_mut() {
            state.on = false;
        }
        seasons
    }

    /// The seasons of `list` that are on, the one turned on last at the end.
    pub(super) fn in_order<'a>(&'a self, list: &'a [Season]) -> Vec<(&'a Season, &'a SeasonState)> {
        let mut on: Vec<_> = list
            .iter()
            .filter_map(|season| Some((season, self.0.get(season.id)?)))
            .filter(|(_, state)| state.on)
            .collect();
        on.sort_by_key(|(_, state)| state.turn);
        on
    }

    /// Notes that the player changed `setting`: the seasons that are on leave it alone from now on.
    pub(super) fn note_change(&mut self, setting: &str) {
        for state in self.0.values_mut().filter(|state| state.on) {
            state.changed.insert(setting.to_owned(), state.turn);
        }
    }

    /// Gives `setting` back to the seasons that are on.
    pub(super) fn forget_change(&mut self, setting: &str) {
        for state in self.0.values_mut().filter(|state| state.on) {
            state.changed.insert(setting.to_owned(), NO_TURN);
        }
    }

    fn turn_on(&mut self, id: &str) {
        let last = self.0.values().map(|state| state.turn).max();
        let state = self.0.entry(id.to_owned()).or_default();
        if !state.on {
            state.on = true;
            state.turn = last.unwrap_or(NO_TURN).saturating_add(1);
        }
    }

    fn turn_off(&mut self, id: &str) {
        if let Some(state) = self.0.get_mut(id) {
            state.on = false;
        }
    }
}

impl Settings {
    /// Returns a copy with `season` turned on or off, on any day of the year. Only the switch moves
    /// here: the application lays the season over the look of the player, or takes it away, when the
    /// settings are applied.
    #[must_use]
    pub fn with_season(&self, season: &Season, on: bool) -> Self {
        let mut next = self.clone();
        if on {
            next.seasons.turn_on(season.id);
        } else {
            next.seasons.turn_off(season.id);
        }
        next
    }
}
