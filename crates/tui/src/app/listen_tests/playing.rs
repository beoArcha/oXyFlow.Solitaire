use std::time::Duration;

use super::*;
use crate::app::listen::PieceGroup;
use crate::celebration::CelebrationFamily;
use crate::i18n::tf;

fn line(title: &str, group: &str, index: usize, count: usize) -> String {
    let index = index.to_string();
    let count = count.to_string();
    tf(
        "settings.audio.playing",
        &[
            ("title", title),
            ("genre", group),
            ("index", &index),
            ("count", &count),
        ],
    )
}

#[test]
fn the_line_under_the_list_names_the_piece_of_the_playing_sample() {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    let cases: [(Field, &str, &str, usize, usize); 4] = [
        (
            Field::Sound(SoundField::Genre(MusicGenre::Jazz)),
            "Blue Tableau",
            "audio.genre.jazz",
            1,
            2,
        ),
        (
            Field::Sound(SoundField::GAME_MUSIC),
            "Quiet Foundation",
            "audio.genre.calm",
            1,
            3,
        ),
        (
            Field::Sound(SoundField::FadesOnWin),
            "Quiet Foundation",
            "audio.genre.calm",
            1,
            3,
        ),
        (
            Field::Sound(SoundField::Celebration),
            "Full Table",
            "settings.celebration.drum_roll",
            1,
            2,
        ),
    ];
    for (field, title, group, index, count) in cases {
        focus(&mut h, field);
        press_listen(&mut h);
        assert!(spy.borrow().playing.is_some(), "{field:?}");
        let expected = line(title, &t(group), index, count);
        assert!(
            h.text().contains(&expected),
            "{field:?}: expected {expected:?} in\n{}",
            h.text()
        );
        press_listen(&mut h);
        assert_eq!(spy.borrow().playing, None, "{field:?}");
    }

    focus(&mut h, Field::Sound(SoundField::Style));
    press_listen(&mut h);
    assert_eq!(spy.borrow().playing, Some(SoundSample::Overall));
    assert!(!h.text().contains("Playing:"), "Overall names no piece");
}

#[test]
fn the_line_disappears_when_the_sample_ends_and_when_it_stops() {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    focus(&mut h, Field::Sound(SoundField::GAME_MUSIC));
    press_listen(&mut h);
    let expected = line("Quiet Foundation", &t("audio.genre.calm"), 1, 3);
    assert!(h.text().contains(&expected));

    spy.borrow_mut().playing = None;
    h.send(Input::Tick);
    assert_eq!(h.app.view.sample, None);
    assert!(!h.text().contains(&expected));

    press_listen(&mut h);
    assert!(h.text().contains(&expected));
    press_listen(&mut h);
    assert_eq!(spy.borrow().playing, None);
    assert_eq!(h.app.view.sample, None);
    assert!(!h.text().contains(&expected));
}

#[test]
fn the_playing_line_fits_at_100_by_30_in_every_locale_and_moves_no_row() {
    set_locale(Locale::EnUs);
    for locale in Locale::ALL {
        let mut settings = music_on();
        settings.locale = locale;
        let (mut h, _) = open_sound_tab(settings, AudioStatus::Ready);
        let field = Field::Sound(SoundField::Genre(MusicGenre::Calm));
        let label = format!("{} .", t(field.label_key()));
        focus(&mut h, field);
        let before = h.find(&label);
        press_listen(&mut h);
        let expected = line("Quiet Foundation", &t(MusicGenre::Calm.label_key()), 1, 3);
        assert!(
            expected.chars().count() <= 100,
            "{locale:?}: {expected} is {} columns",
            expected.chars().count()
        );
        let lines = h.lines();
        assert!(
            lines.iter().any(|drawn| drawn.contains(&expected)),
            "{locale:?}: {expected:?} not in {lines:?}"
        );
        for (row, drawn) in lines.iter().enumerate() {
            assert!(
                drawn.chars().count() <= 100,
                "{locale:?} row {row} overflows: {drawn}"
            );
        }
        assert_eq!(before, h.find(&label), "{locale:?}: a row moved");
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_winter_win_piece_counts_only_among_those_of_the_winter_holidays() {
    let carol = PieceInfo {
        id: "holiday_001".to_owned(),
        title: "Stille Nacht".to_owned(),
        tags: ["music", "in-game", "holiday"].map(str::to_owned).to_vec(),
        length: Duration::from_secs(60),
    };
    let winter = winter_win_pieces();
    let winter_count = winter.len();
    let pieces = [vec![carol], winter, sound_pieces()].concat();
    let holidays = "audio.genre.holiday";
    let drum_roll = "settings.celebration.drum_roll";
    let trumpets = "settings.celebration.trumpets";
    for (season_on, choice, turn, title, group, total) in [
        (
            true,
            crate::settings::SeasonWin::Season,
            0,
            "The Old Year Goes",
            holidays,
            winter_count,
        ),
        (
            true,
            crate::settings::SeasonWin::Season,
            1,
            "Stockings by the Fire",
            holidays,
            winter_count,
        ),
        (
            true,
            crate::settings::SeasonWin::Season,
            2,
            "March of the Snowmen",
            holidays,
            winter_count,
        ),
        (
            true,
            crate::settings::SeasonWin::Season,
            3,
            "Skaters on the Ice",
            holidays,
            winter_count,
        ),
        (
            false,
            crate::settings::SeasonWin::DrumRoll,
            0,
            "Full Table",
            drum_roll,
            2,
        ),
        (
            false,
            crate::settings::SeasonWin::Trumpets,
            0,
            "Kings in Order",
            trumpets,
            2,
        ),
    ] {
        let mut settings = music_on();
        if season_on {
            settings = settings.with_season(&crate::settings::seasons::SEASONS[0], true);
            settings.season_win = choice;
        } else {
            settings.celebrations = match choice {
                crate::settings::SeasonWin::DrumRoll => {
                    crate::settings::CelebrationChoice::DrumRoll.to_families()
                }
                crate::settings::SeasonWin::Trumpets => {
                    crate::settings::CelebrationChoice::Trumpets.to_families()
                }
                _ => crate::settings::CelebrationChoice::General.to_families(),
            };
        }
        let (mut h, spy) = open_sound_tab_with(settings, AudioStatus::Ready, pieces.clone());
        spy.borrow_mut().win_turn = turn;
        focus(&mut h, Field::Sound(SoundField::Celebration));
        press_listen(&mut h);
        let expected = line(title, &t(group), turn + 1, total);
        assert!(h.text().contains(&expected), "{expected}");
    }
}

#[test]
fn a_win_piece_of_valentines_day_has_the_name_of_its_genre() {
    let win = PieceInfo {
        id: "street_light".to_owned(),
        title: "A Light Across the Street".to_owned(),
        tags: ["win", "drums", "sweetheart"].map(str::to_owned).to_vec(),
        length: Duration::from_secs(15),
    };
    let group = PieceGroup::of(&win);
    assert_eq!(
        group,
        Some(PieceGroup::Win(CelebrationFamily::ValentinesDay))
    );
    assert_eq!(
        group.map(PieceGroup::label_key),
        Some("audio.genre.valentine")
    );
}
