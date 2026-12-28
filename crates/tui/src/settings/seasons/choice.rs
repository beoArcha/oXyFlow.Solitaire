//! What the player chooses about the seasons besides the switch: what happens when one begins, and
//! which seasons the game asks about.

use serde::{Deserialize, Serialize};

use super::{Season, Seasons};
use crate::settings::{Settings, defaults};

/// What happens on the first day of a season.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeasonStart {
    /// The game asks whether to turn the season on.
    Ask,
    /// The season goes on by itself, and off after its last day.
    Automatic,
    /// Nothing happens.
    Off,
}

impl SeasonStart {
    /// Every choice, in the order of the settings screen.
    pub const ALL: [Self; 3] = [Self::Ask, Self::Automatic, Self::Off];

    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Ask => "settings.seasons.ask",
            Self::Automatic => "settings.seasons.automatic",
            Self::Off => "settings.seasons.stay_off",
        }
    }
}

impl Default for SeasonStart {
    fn default() -> Self {
        defaults::seasons::START
    }
}

/// Which seasons the game asks about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeasonsAsked {
    /// The international seasons and those of the language of the game.
    Local,
    /// The seasons of every language.
    All,
}

impl SeasonsAsked {
    /// Every choice, in the order of the settings screen.
    pub const ALL: [Self; 2] = [Self::Local, Self::All];

    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Local => "settings.seasons.local",
            Self::All => "settings.seasons.every_language",
        }
    }
}

impl Seasons {
    /// What the player chose for the beginning of `season`.
    pub fn start(&self, season: &Season) -> SeasonStart {
        self.0
            .get(season.id)
            .and_then(|state| state.start)
            .unwrap_or_default()
    }

    /// The choice that all seasons of `list` share, or `None` when they differ.
    pub(crate) fn common_start(&self, list: &[Season]) -> Option<SeasonStart> {
        let mut starts = list.iter().map(|season| self.start(season));
        let first = starts.next()?;
        starts.all(|start| start == first).then_some(first)
    }

    /// The switch stays as it is. A choice that does not change adds no entry.
    fn set_start(&mut self, season: &Season, start: SeasonStart) {
        if self.start(season) != start {
            self.0.entry(season.id.to_owned()).or_default().start = Some(start);
        }
    }
}

impl Settings {
    /// Returns a copy where every season of `list` has `start` as the choice for its beginning. No
    /// season goes on or off by it.
    #[must_use]
    pub fn with_season_start(&self, list: &[Season], start: SeasonStart) -> Self {
        let mut next = self.clone();
        for season in list {
            next.seasons.set_start(season, start);
        }
        next
    }
}
