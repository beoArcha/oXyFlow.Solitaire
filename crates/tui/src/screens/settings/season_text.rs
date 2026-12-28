//! What a season says about itself in words: its days, what it changes, and the note on a setting
//! that it holds.

use super::options::{Field, SoundField};
use super::values::{back_style_name, theme_key};
use crate::celebration::CelebrationFamilies;
use crate::i18n::{t, tf};
use crate::settings::seasons::{Day, Part, SEASONS, Season, SeasonChange, holder};
use crate::settings::{CelebrationChoice, Settings};

/// Localization keys of the months, as they stand in a date, from January on.
const MONTH_KEYS: [&str; 12] = [
    "settings.month.january",
    "settings.month.february",
    "settings.month.march",
    "settings.month.april",
    "settings.month.may",
    "settings.month.june",
    "settings.month.july",
    "settings.month.august",
    "settings.month.september",
    "settings.month.october",
    "settings.month.november",
    "settings.month.december",
];

/// The day as the language of the game writes it. Some languages write the first of a month in
/// another way than the other days.
fn day_text(day: Day) -> String {
    let month = usize::try_from(day.month - 1)
        .ok()
        .and_then(|index| MONTH_KEYS.get(index))
        .map(|key| t(key))
        .unwrap_or_default();
    let pattern = if day.day == 1 {
        "settings.month.first_day"
    } else {
        "settings.month.day"
    };
    tf(pattern, &[("day", &day.day.to_string()), ("month", &month)])
}

/// The first and the last day of `season`, or its only day.
pub(super) fn days_text(season: &Season) -> String {
    let first = day_text(season.first);
    if season.first == season.last {
        return first;
    }
    let last = last_day_text(season);
    tf(
        "settings.month.range",
        &[("first", &first), ("last", &last)],
    )
}

/// The last day of `season`.
pub(crate) fn last_day_text(season: &Season) -> String {
    day_text(season.last)
}

/// The label of a setting and the value a season gives it.
fn change_text(change: &SeasonChange) -> String {
    let (label, value) = match change {
        SeasonChange::Theme { light, dark } => {
            let (light, dark) = (t(theme_key(*light)), t(theme_key(*dark)));
            let value = if light == dark {
                light.into_owned()
            } else {
                tf(
                    "settings.seasons.theme_pair",
                    &[("light", &light), ("dark", &dark)],
                )
            };
            (Field::Theme, value)
        }
        SeasonChange::CardBack(style) => (Field::BackStyle, back_style_name(style)),
        SeasonChange::Music(genre) => {
            let label = t(MUSIC_KEY);
            return format!("{label}: {}", t(genre.label_key()));
        }
        SeasonChange::Win(family) => (Field::Sound(SoundField::Celebration), {
            let choice = CelebrationChoice::from_families(CelebrationFamilies::only(*family));
            t(choice.label_key()).into_owned()
        }),
    };
    format!("{}: {value}", t(label.label_key()))
}

const MUSIC_KEY: &str = "settings.seasons.music";

/// Everything that `season` changes: the names of the settings and the values they get.
pub(crate) fn changes_text(season: &Season) -> String {
    let changes: Vec<String> = season.changes.iter().map(change_text).collect();
    changes.join("; ")
}

/// The part of the look that the row of `field` sets, when a season can hold it.
fn part_of(field: Field) -> Option<Part> {
    if let Field::Sound(SoundField::Genre(genre)) = field {
        return Some(Part::Genre(genre));
    }
    [
        (Field::Theme, Part::Theme),
        (Field::BackStyle, Part::BackStyle),
        (Field::CardBack, Part::BackColour),
        (Field::Sound(SoundField::Celebration), Part::Win),
    ]
    .into_iter()
    .find_map(|(row, part)| (row == field).then_some(part))
}

/// Why the row of `field` shows another value than the player chose: the season that holds it now.
pub(super) fn held_note(field: Option<Field>, settings: &Settings) -> Option<String> {
    let season = holder(settings, part_of(field?)?, SEASONS)?;
    Some(tf(
        "settings.seasons.held",
        &[("season", &t(season.name_key))],
    ))
}
