//! The layer of the seasons over the settings of the player. The application shows the settings
//! with the layer and stores them without it, so the values of the player are never overwritten.

use super::look::{Look, Part};
use super::{Season, SeasonChange, SeasonState};
use crate::audio::{MusicGenre, MusicGenres};
use crate::celebration::CelebrationFamilies;
use crate::settings::Settings;
use crate::theme::CardBack;

/// The seasons that are on, the one turned on last at the end.
type SeasonsOn<'a> = [(&'a Season, &'a SeasonState)];

/// What the seasons say about `part`, without those that leave it alone.
fn values<T>(on: &SeasonsOn<'_>, part: Part, value: impl Fn(&SeasonChange) -> Option<T>) -> Vec<T> {
    on.iter()
        .filter(|(_, state)| !state.leaves_alone(part.id()))
        .flat_map(|(season, _)| season.changes.iter().filter_map(&value))
        .collect()
}

impl Look {
    /// This look of the player with the seasons over it. The theme and the card back come from the
    /// season turned on last; the music and the wins of all seasons join in the draw. Low vision
    /// keeps its theme, because the player needs it to read the screen.
    fn under(&self, on: &SeasonsOn<'_>, low_vision: bool) -> Self {
        let mut look = self.clone();
        if let Some((light, dark)) = values(on, Part::Theme, SeasonChange::theme_pair).pop()
            && !low_vision
        {
            look.theme = if self.theme.is_light() { light } else { dark };
        }
        if let Some(style) = values(on, Part::BackStyle, SeasonChange::back).pop() {
            style.clone_into(&mut look.back_style);
        }
        if values(on, Part::BackColour, SeasonChange::back)
            .pop()
            .is_some()
        {
            look.card_back = CardBack::Theme;
        }
        look.genres = self.genres_under(on);
        look.celebrations = self.wins_under(on);
        look
    }

    /// A look without any genre would silence the music, so it falls back to the genres of the
    /// player.
    fn genres_under(&self, on: &SeasonsOn<'_>) -> MusicGenres {
        let mut genres = self.genres;
        for part in MusicGenre::ALL {
            let played = values(on, Part::Genre(part), SeasonChange::genre);
            if !played.is_empty() {
                genres.set(part, played.contains(&part));
            }
        }
        if genres.is_empty() {
            self.genres
        } else {
            genres
        }
    }

    fn wins_under(&self, on: &SeasonsOn<'_>) -> CelebrationFamilies {
        let families = values(on, Part::Win, SeasonChange::family);
        if families.is_empty() {
            return self.celebrations;
        }
        let mut wins = CelebrationFamilies::NONE;
        for family in families {
            wins.set(family, true);
        }
        wins
    }
}

/// Lays the seasons of `list` that are on over the `own` settings of the player. Returns the
/// settings to show and, while a season is on, the look of the player below it.
pub(crate) fn lay_over(own: Settings, list: &[Season]) -> (Settings, Option<Look>) {
    let on = own.seasons.in_order(list);
    if on.is_empty() {
        return (own, None);
    }
    let look = Look::of(&own);
    let covered = look.under(&on, own.low_vision);
    let mut shown = own;
    covered.put_into(&mut shown);
    (shown, Some(look))
}

/// The season of `list` that gives `part` its value in the `shown` settings; the one turned on last
/// when several do.
pub(crate) fn holder<'a>(shown: &Settings, part: Part, list: &'a [Season]) -> Option<&'a Season> {
    if part == Part::Theme && shown.low_vision {
        return None;
    }
    list.iter()
        .filter_map(|season| Some((season, shown.seasons.0.get(season.id)?)))
        .filter(|(season, state)| {
            state.is_on()
                && !state.leaves_alone(part.id())
                && season.changes.iter().any(|change| change.sets(part))
        })
        .max_by_key(|(_, state)| state.turn())
        .map(|(season, _)| season)
}

/// The own settings of the player after a change of the `shown` ones to `next`, where `own` is the
/// look below the seasons. A setting that differs is the choice of the player: it becomes their own
/// and the seasons leave it alone. The theme that low vision brings and takes away is no such choice.
///
/// The player keeps at least one genre of their own: the last one that is turned off while a season
/// is on goes back under the season, which silences it, and returns with the others.
pub(crate) fn follow(shown: &Settings, own: &Look, mut next: Settings) -> Settings {
    let before = Look::of(shown);
    let wanted = Look::of(&next);
    let low_vision_moved = shown.low_vision != next.low_vision;
    let mut look = own.clone();
    for part in Part::all().filter(|part| wanted.differs(&before, *part)) {
        look.take(&wanted, part);
        if let Part::Genre(genre) = part
            && look.genres.is_empty()
        {
            look.genres.set(genre, true);
            next.seasons.forget_change(part.id());
        } else if !(low_vision_moved && part == Part::Theme) {
            next.seasons.note_change(part.id());
        }
    }
    if low_vision_moved && let Some(saved) = &mut next.low_vision_saved {
        saved.theme = own.theme;
    }
    look.put_into(&mut next);
    next
}
