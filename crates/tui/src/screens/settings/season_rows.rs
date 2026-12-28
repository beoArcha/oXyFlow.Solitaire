//! The rows of the Seasons tab. Each season is one row with its days and two controls: a button that
//! turns the season on or off now, and the choice for its beginning, which the arrows step.

use super::change::cycle;
use super::options::{Field, Step};
use super::season_text::changes_text;
use super::sound_rows::switch_text;
use super::tab_fields::Section;
use super::tab_lines::Heading;
use crate::card_style::{PICTURE_WIDTH, SeasonPictures};
use crate::glyphs::GlyphMode;
use crate::i18n::{Locale, t};
use crate::settings::Settings;
use crate::settings::seasons::{SEASONS, Season, SeasonScope, SeasonStart, SeasonsAsked};

/// Width of the lead picture and the space between it and the season name.
const PICTURE_PREFIX_WIDTH: usize = PICTURE_WIDTH + 1;

/// Width added before `field`'s label when it carries a season's lead picture.
pub(super) fn lead_picture_width(field: Field) -> usize {
    if let Field::Season(SeasonField::One(season)) = field
        && season
            .lead_picture()
            .and_then(|key| SeasonPictures::embedded().get(key, GlyphMode::Unicode))
            .is_some()
    {
        PICTURE_PREFIX_WIDTH
    } else {
        0
    }
}

/// The label of `field`, prefixed with the season's two-cell lead picture when it has one.
pub(super) fn row_label(field: Field, mode: GlyphMode) -> String {
    let name = t(field.label_key());
    if let Field::Season(SeasonField::One(season)) = field
        && let Some(picture) = season
            .lead_picture()
            .and_then(|key| SeasonPictures::embedded().get(key, mode))
    {
        return format!("{picture} {name}");
    }
    name.into_owned()
}

/// A row of the Seasons tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SeasonField {
    /// Which seasons the game asks about.
    Asked,
    /// The choice for the beginning of every season at once.
    AllStarts,
    /// One season with its switch and its choice.
    One(&'static Season),
}

impl SeasonField {
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Asked => "settings.seasons.asked_about",
            Self::AllStarts => "settings.seasons.all_seasons",
            Self::One(season) => season.name_key,
        }
    }

    /// Localization key of the sentence about the row. A season has none: [`Self::describe`] lists
    /// what it changes.
    pub const fn description_key(self) -> &'static str {
        match self {
            Self::Asked => "settings.seasons.desc_asked",
            Self::AllStarts => "settings.seasons.desc_all",
            Self::One(season) => season.name_key,
        }
    }

    pub(super) fn describe(self) -> String {
        if let Self::One(season) = self {
            changes_text(season)
        } else {
            t(self.description_key()).into_owned()
        }
    }

    /// Whether Enter works a switch while the arrows step another value.
    pub const fn has_switch(self) -> bool {
        match self {
            Self::One(_) => true,
            Self::Asked | Self::AllStarts => false,
        }
    }

    pub(super) fn value_text(self, settings: &Settings) -> String {
        match self {
            Self::Asked => t(settings.seasons_asked.label_key()).into_owned(),
            Self::AllStarts => {
                let shared = settings.seasons.common_start(listed());
                t(shared.map_or("settings.seasons.mixed", SeasonStart::label_key)).into_owned()
            }
            Self::One(season) => format!(
                "{} {}",
                button_text(settings.seasons.is_on(season)),
                t(settings.seasons.start(season).label_key())
            ),
        }
    }

    /// The settings after one step of the arrows. Choices that differ become the default first, so
    /// the first step from there is the mildest one.
    pub(super) fn changed(self, settings: &Settings, step: Step) -> Settings {
        match self {
            Self::Asked => Settings {
                seasons_asked: cycle(&SeasonsAsked::ALL, settings.seasons_asked, step),
                ..settings.clone()
            },
            Self::AllStarts => {
                let shared = settings.seasons.common_start(listed());
                let next = shared.map_or_else(SeasonStart::default, |start| {
                    cycle(&SeasonStart::ALL, start, step)
                });
                settings.with_season_start(listed(), next)
            }
            Self::One(season) => {
                let next = cycle(&SeasonStart::ALL, settings.seasons.start(season), step);
                settings.with_season_start(std::slice::from_ref(season), next)
            }
        }
    }

    /// The settings with this row as at a first start.
    pub(super) fn reset(self, settings: &Settings, defaults: &Settings) -> Settings {
        match self {
            Self::Asked => Settings {
                seasons_asked: defaults.seasons_asked,
                ..settings.clone()
            },
            Self::AllStarts => settings.with_season_start(listed(), SeasonStart::default()),
            Self::One(season) => settings
                .with_season(season, defaults.seasons.is_on(season))
                .with_season_start(std::slice::from_ref(season), SeasonStart::default()),
        }
    }
}

/// The settings after the button of `season` is pressed.
pub(super) fn switched(season: &Season, settings: &Settings) -> Settings {
    settings.with_season(season, !settings.seasons.is_on(season))
}

pub(super) fn button_text(on: bool) -> String {
    format!("[{}]", switch_text(on))
}

/// The seasons the tab lists.
fn listed() -> &'static [Season] {
    #[cfg(test)]
    if let Some((list, _)) = made_up::get() {
        return list;
    }
    SEASONS
}

/// The sections of the tab for the seasons of `list`: the rows for all of them, the international
/// ones, then those of each language under its own name.
pub(super) fn sections(list: &'static [Season]) -> Vec<Section> {
    let common = Section {
        heading: None,
        fields: vec![
            Field::Season(SeasonField::Asked),
            Field::Season(SeasonField::AllStarts),
        ],
    };
    let scopes = std::iter::once(SeasonScope::International)
        .chain(Locale::ALL.into_iter().map(SeasonScope::Language));
    let seasons = scopes.map(|scope| Section {
        heading: Some(Heading::Seasons(scope)),
        fields: list
            .iter()
            .filter(|season| season.scope == scope)
            .map(|season| Field::Season(SeasonField::One(season)))
            .collect(),
    });
    std::iter::once(common)
        .chain(seasons.filter(|section| !section.fields.is_empty()))
        .collect()
}

pub(super) fn heading_text(scope: SeasonScope) -> String {
    match scope {
        SeasonScope::International => t("settings.seasons.international").into_owned(),
        SeasonScope::Language(locale) => locale.own_name().to_uppercase(),
    }
}

/// A list of seasons that a test shows in place of the real one.
#[cfg(test)]
pub(super) mod made_up {
    use std::cell::Cell;

    use super::super::tab_lines::TabLines;
    use super::{Season, sections};

    type Shown = (&'static [Season], &'static TabLines);

    thread_local! {
        static SHOWN: Cell<Option<Shown>> = const { Cell::new(None) };
    }

    /// Shows `list` in this thread.
    pub(in crate::screens::settings) fn show(list: Vec<Season>) -> &'static [Season] {
        let list: &'static [Season] = list.leak();
        let lines = Box::leak(Box::new(TabLines::new(sections(list))));
        SHOWN.set(Some((list, lines)));
        list
    }

    pub(in crate::screens::settings) fn get() -> Option<Shown> {
        SHOWN.get()
    }
}
