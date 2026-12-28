//! What the calendar does with the seasons: which one begins or is over, whether it goes on or off
//! by itself, and what the player is asked. The caller gives the day; nothing here reads a clock.
//!
//! A season comes every year, so each coming has a number: the year of its first day. The answers of
//! the player are stored as such numbers and compared by order, never by equality, so a clock that
//! goes back finds the answer already given instead of asking again.

use super::{Season, SeasonScope, SeasonStart, Seasons, SeasonsAsked};
use crate::clock::Date;
use crate::settings::Settings;

/// The two moments at which a season asks for something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SeasonMoment {
    /// The season runs, and it is off.
    Begins,
    /// The season is over, and it is still on.
    Ends,
}

/// A season at one of its moments, and which coming of it that is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SeasonDue {
    pub season: &'static Season,
    pub moment: SeasonMoment,
    /// The year of the first day of this coming.
    pub(super) year: i64,
}

impl Season {
    /// The year of the last first day up to `date`: the coming that runs then, or the one that is over.
    fn coming(&self, date: Date) -> i64 {
        if (date.month, date.day) >= (self.first.month, self.first.day) {
            date.year
        } else {
            date.year - 1
        }
    }

    /// The first coming whose last day is not over at `date`.
    fn next_end(&self, date: Date) -> i64 {
        self.coming(date) + i64::from(!self.contains(date))
    }
}

impl Seasons {
    /// What `season` asks for at `date` by itself, whoever may be asked about it.
    fn due(&self, season: &'static Season, date: Date) -> Option<SeasonDue> {
        let year = season.coming(date);
        let state = self.0.get(season.id);
        let moment = if season.contains(date) {
            let answered = state.and_then(|state| state.answered);
            let open = !self.is_on(season) && answered.is_none_or(|answered| answered < year);
            open.then_some(SeasonMoment::Begins)
        } else {
            let until = state.and_then(|state| state.until);
            let over = self.is_on(season) && until.is_none_or(|until| until <= year);
            over.then_some(SeasonMoment::Ends)
        };
        moment.map(|moment| SeasonDue {
            season,
            moment,
            year,
        })
    }

    /// The answers of the player about the beginnings and the ends, for a comparison.
    pub(crate) fn answers(&self) -> impl Iterator<Item = (Option<i64>, Option<i64>)> {
        let answers = self.0.values().map(|state| (state.answered, state.until));
        answers.filter(|answer| *answer != (None, None))
    }
}

impl Settings {
    fn covers(&self, season: &Season) -> bool {
        match (self.seasons_asked, season.scope) {
            (SeasonsAsked::All, _) | (SeasonsAsked::Local, SeasonScope::International) => true,
            (SeasonsAsked::Local, SeasonScope::Language(locale)) => locale == self.locale,
        }
    }

    /// The seasons of `list` that ask for something at `date`. Those that are over come first, so the
    /// look of the player is back before another season begins; then the order of the list counts.
    fn seasons_due(&self, list: &'static [Season], date: Date) -> Vec<SeasonDue> {
        let mut due: Vec<SeasonDue> = list
            .iter()
            .filter_map(|season| self.seasons.due(season, date))
            .filter(|due| match due.moment {
                SeasonMoment::Begins => {
                    self.covers(due.season) && self.seasons.start(due.season) != SeasonStart::Off
                }
                SeasonMoment::Ends => true,
            })
            .collect();
        due.sort_by_key(|due| due.moment == SeasonMoment::Begins);
        due
    }

    /// The seasons that go on or off by themselves at `date`, in the order they do.
    pub(crate) fn automatic_seasons(&self, list: &'static [Season], date: Date) -> Vec<SeasonDue> {
        let mut due = self.seasons_due(list, date);
        due.retain(|due| self.seasons.start(due.season) == SeasonStart::Automatic);
        due
    }

    /// The one question to ask the player at `date`; the next one follows its answer.
    pub(crate) fn season_question(&self, list: &'static [Season], date: Date) -> Option<SeasonDue> {
        let mut due = self.seasons_due(list, date).into_iter();
        due.find(|due| self.seasons.start(due.season) != SeasonStart::Automatic)
    }

    /// Returns a copy with the season turned on at its beginning or off at its end (`agreed`), or left
    /// as it is: then a beginning is not asked about again before the next one, and a season that is
    /// kept stays on until the end of its next coming.
    #[must_use]
    pub(crate) fn with_season_answer(&self, due: SeasonDue, agreed: bool) -> Self {
        let mut next = self.clone();
        if agreed {
            next = next.with_season(due.season, due.moment == SeasonMoment::Begins);
        }
        let state = next.seasons.0.entry(due.season.id.to_owned()).or_default();
        match (due.moment, agreed) {
            (SeasonMoment::Begins, true) => {
                state.answered = Some(due.year);
                state.until = Some(due.year);
            }
            (SeasonMoment::Begins, false) => state.answered = Some(due.year),
            (SeasonMoment::Ends, true) => {}
            (SeasonMoment::Ends, false) => state.until = Some(due.year + 1),
        }
        next
    }

    /// Notes at `date` what the player switched since `before`. A season turned on by hand stays on
    /// until its next last day, and one that was switched during its days is not offered or turned on
    /// again before the next ones.
    pub(crate) fn note_season_switches(
        &mut self,
        before: &Seasons,
        list: &'static [Season],
        date: Date,
    ) {
        for season in list {
            let on = self.seasons.is_on(season);
            if on == before.is_on(season) {
                continue;
            }
            let state = self.seasons.0.entry(season.id.to_owned()).or_default();
            if on {
                state.until = Some(season.next_end(date));
            }
            if season.contains(date) {
                state.answered = state.answered.max(Some(season.coming(date)));
            }
        }
    }
}
