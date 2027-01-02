//! What is stored about the seasons, and the switch.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

use super::{SEASONS, Season, SeasonChange, SeasonStart};
use crate::celebration::CelebrationFamilies;
use crate::settings::{SeasonWin, Settings};

/// The turn before the first one. An entry with it is void, but it is there, so a merge writes it.
const NO_TURN: u32 = 0;
/// Older saves noted that a season left the win celebration alone under this key.
const LEGACY_WIN_CHANGE_KEY: &str = "celebrations";

/// The stored state of the seasons by [`Season::id`]. A season that is not here is off, and one that
/// this version does not know is kept as it is.
///
/// Windows that are open at the same time merge their settings key by key, and such a merge never
/// removes a key. Nothing is therefore said by a missing key: a season that goes off stays here
/// with `on = false`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Seasons(pub(super) BTreeMap<String, SeasonState>);

/// The stored state of one season. What the player never touched is not written, so a window that
/// changes one part of it says nothing about the others.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SeasonState {
    /// `None` until the season is turned on for the first time, which means off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) on: Option<bool>,
    /// What the player chose to happen when the season begins; `None` is the default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) start: Option<SeasonStart>,
    /// The last coming of the season whose beginning the player answered, as the year of its first
    /// day. `None` is no answer yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) answered: Option<i64>,
    /// The coming whose last day ends the season while it is on, as the year of its first day. `None`
    /// is a season turned on before this was stored: it ends with the first last day that is over.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) until: Option<i64>,
    /// Counts up each time any season is turned on, so the highest number is the season that was
    /// turned on last. It is no time, so a clock that goes back cannot change the order.
    #[serde(skip_serializing_if = "is_no_turn")]
    turn: u32,
    /// The settings the player changed while the season was on, each with the turn of that moment.
    /// The season leaves these alone until its next turn, which makes the older entries void.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "read_changed"
    )]
    changed: BTreeMap<String, u32>,
}

fn read_changed<'de, D>(deserializer: D) -> Result<BTreeMap<String, u32>, D::Error>
where
    D: Deserializer<'de>,
{
    let mut changed = BTreeMap::<String, u32>::deserialize(deserializer)?;
    changed.remove(LEGACY_WIN_CHANGE_KEY);
    Ok(changed)
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes the field by reference"
)]
const fn is_no_turn(turn: &u32) -> bool {
    *turn == NO_TURN
}

impl SeasonState {
    pub(super) fn is_on(&self) -> bool {
        self.on == Some(true)
    }

    pub(super) const fn turn(&self) -> u32 {
        self.turn
    }

    pub(super) fn leaves_alone(&self, setting: &str) -> bool {
        self.changed.get(setting) == Some(&self.turn)
    }
}

impl Seasons {
    pub fn is_on(&self, season: &Season) -> bool {
        self.0.get(season.id).is_some_and(SeasonState::is_on)
    }

    /// The ids of the seasons that are on.
    pub(crate) fn ids_on(&self) -> impl Iterator<Item = &str> {
        let on = self.0.iter().filter(|(_, state)| state.is_on());
        on.map(|(id, _)| id.as_str())
    }

    /// The same seasons, all of them off and with the default choice for their beginning.
    #[must_use]
    pub(crate) fn reset(&self) -> Self {
        let mut seasons = self.clone();
        for state in seasons.0.values_mut() {
            state.on = state.on.map(|_| false);
            state.start = state.start.map(|_| SeasonStart::default());
        }
        seasons
    }

    /// The seasons of `list` that are on, the one turned on last at the end.
    pub(super) fn in_order<'a>(&'a self, list: &'a [Season]) -> Vec<(&'a Season, &'a SeasonState)> {
        let mut on: Vec<_> = list
            .iter()
            .filter_map(|season| Some((season, self.0.get(season.id)?)))
            .filter(|(_, state)| state.is_on())
            .collect();
        on.sort_by_key(|(_, state)| state.turn);
        on
    }

    /// The season of `list` that is on and was turned on last, matching the theme and card back.
    pub(crate) fn active_last<'a>(&self, list: &'a [Season]) -> Option<&'a Season> {
        list.iter()
            .filter_map(|season| Some((season, self.0.get(season.id)?)))
            .filter(|(_, state)| state.is_on())
            .max_by_key(|(_, state)| state.turn)
            .map(|(season, _)| season)
    }

    /// All celebration families introduced by seasons in `list` that are on.
    pub(crate) fn win_families(&self, list: &[Season]) -> CelebrationFamilies {
        let mut families = CelebrationFamilies::NONE;
        for (season, _) in self.in_order(list) {
            for family in season.changes.iter().filter_map(SeasonChange::family) {
                families.set(family, true);
            }
        }
        families
    }

    /// The season in `list` that is on, changes wins, and was turned on last.
    pub(crate) fn win_holder<'a>(&self, list: &'a [Season]) -> Option<&'a Season> {
        list.iter()
            .filter_map(|season| Some((season, self.0.get(season.id)?)))
            .filter(|(season, state)| {
                state.is_on() && season.changes.iter().any(|c| c.family().is_some())
            })
            .max_by_key(|(_, state)| state.turn)
            .map(|(season, _)| season)
    }

    /// Notes that the player changed `setting`: the seasons that are on leave it alone from now on.
    pub(super) fn note_change(&mut self, setting: &str) {
        for state in self.0.values_mut().filter(|state| state.is_on()) {
            state.changed.insert(setting.to_owned(), state.turn);
        }
    }

    /// Gives `setting` back to the seasons that are on.
    pub(super) fn forget_change(&mut self, setting: &str) {
        for state in self.0.values_mut().filter(|state| state.is_on()) {
            state.changed.insert(setting.to_owned(), NO_TURN);
        }
    }

    fn turn_on(&mut self, id: &str) {
        let last = self.0.values().map(|state| state.turn).max();
        let state = self.0.entry(id.to_owned()).or_default();
        if !state.is_on() {
            state.on = Some(true);
            state.turn = last.unwrap_or(NO_TURN).saturating_add(1);
        }
    }

    fn turn_off(&mut self, id: &str) {
        if let Some(state) = self.0.get_mut(id).filter(|state| state.is_on()) {
            state.on = Some(false);
        }
    }
}

impl Settings {
    /// Returns a copy with `season` turned on or off, on any day of the year. Only the switch moves
    /// here: the application lays the season over the look of the player, or takes it away, when the
    /// settings are applied. Entering or leaving the state where a season with wins is on resets
    /// [`Settings::season_win`] so each spell starts from [`SeasonWin::Season`].
    #[must_use]
    pub fn with_season(&self, season: &Season, on: bool) -> Self {
        self.with_season_in(season, on, SEASONS)
    }

    pub(super) fn with_season_in(&self, season: &Season, on: bool, list: &[Season]) -> Self {
        let was_any = !self.seasons.win_families(list).is_empty();
        let mut next = self.clone();
        if on {
            next.seasons.turn_on(season.id);
        } else {
            next.seasons.turn_off(season.id);
        }
        let is_any = !next.seasons.win_families(list).is_empty();
        if was_any != is_any {
            next.season_win = SeasonWin::Season;
        }
        next
    }
}
