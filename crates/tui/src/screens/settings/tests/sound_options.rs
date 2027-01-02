use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField};
use super::super::tabs::{Tab, tab_keys};
use super::dependent_rows::{focused_field_of, open_with};
use super::{bare, focus_in_tab, goto_settings, line_of, switch_to_tab};
use crate::audio::MusicGenre;
use crate::i18n::{Locale, set_locale, t};
use crate::layout::InterfaceSize;
use crate::settings::seasons::SEASONS;
use crate::settings::{CelebrationChoice, CelebrationFamilies, SeasonWin, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, music_off};

fn open_music_enabled() -> Harness {
    let mut settings = music_off();
    settings.audio.game_music.enabled = true;
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    goto_settings(&mut h);
    h
}

#[test]
fn the_last_genre_cannot_be_switched_off_and_the_reason_line_says_why() {
    let mut h = open_music_enabled();
    for genre in [MusicGenre::Jazz, MusicGenre::Pop, MusicGenre::Electro] {
        focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::Genre(genre)));
        h.press(KeyCode::Enter);
    }
    assert!(!h.app.settings().audio.genres.jazz);
    assert!(!h.app.settings().audio.genres.pop);
    assert!(!h.app.settings().audio.genres.electro);
    assert!(h.app.settings().audio.genres.calm);

    focus_in_tab(
        &mut h,
        Tab::Sound,
        Field::Sound(SoundField::Genre(MusicGenre::Calm)),
    );
    h.storage.borrow_mut().settings = None;

    for key in [KeyCode::Enter, KeyCode::Left, KeyCode::Right] {
        h.press(key);
        assert!(h.app.settings().audio.genres.calm, "{key:?}");
        assert_eq!(h.storage.borrow().settings, None, "{key:?}");
        assert!(
            h.text().contains(t("settings.value.last_genre").as_ref()),
            "{key:?}"
        );
    }

    let (_, row) = h.find(&t(MusicGenre::Calm.label_key())).expect("calm row");
    let line = line_of(&mut h, &t(MusicGenre::Calm.label_key()));
    let right_col = u16::try_from(
        line[..line.rfind('►').expect("right arrow")]
            .chars()
            .count(),
    )
    .expect("right arrow col");
    h.click(right_col, row);
    assert!(h.app.settings().audio.genres.calm);
    assert_eq!(h.storage.borrow().settings, None);
    assert!(h.text().contains(t("settings.value.last_genre").as_ref()));

    let left_col = u16::try_from(line[..line.find('◄').expect("left arrow")].chars().count())
        .expect("left arrow col");
    h.click(left_col, row);
    assert!(h.app.settings().audio.genres.calm);
    assert!(h.text().contains(t("settings.value.last_genre").as_ref()));

    h.press(KeyCode::Down);
    assert!(!h.text().contains(t("settings.value.last_genre").as_ref()));
}

fn click_arrow(h: &mut Harness, arrow: char) {
    let label = t("settings.row.win_celebration");
    let (_, row) = h.find(&label).expect("win celebration row");
    let line = line_of(h, &label);
    let col = u16::try_from(line[..line.rfind(arrow).expect("arrow")].chars().count())
        .expect("arrow col");
    h.click(col, row);
}

#[test]
fn the_win_celebration_row_cycles_by_keyboard_and_mouse() {
    let mut h = open_with(music_off());
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::Celebration));
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("General"));
    assert!(h.text().contains(&*t("settings.desc.celebration_general")));

    h.press(KeyCode::Right);
    assert_eq!(
        h.app.settings().celebrations,
        CelebrationChoice::DrumRoll.to_families()
    );
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Drum roll"));
    assert!(
        h.text()
            .contains(&*t("settings.desc.celebration_drum_roll"))
    );

    h.press(KeyCode::Enter);
    assert_eq!(
        h.app.settings().celebrations,
        CelebrationChoice::Trumpets.to_families()
    );
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Trumpets"));
    assert!(h.text().contains(&*t("settings.desc.celebration_trumpets")));

    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().celebrations, CelebrationFamilies::CLASSIC);
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("General"));

    h.press(KeyCode::Left);
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Trumpets"));

    click_arrow(&mut h, '►');
    assert_eq!(h.app.settings().celebrations, CelebrationFamilies::CLASSIC);
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("General"));

    click_arrow(&mut h, '►');
    assert_eq!(
        h.app.settings().celebrations,
        CelebrationChoice::DrumRoll.to_families()
    );
    click_arrow(&mut h, '►');
    assert_eq!(
        h.app.settings().celebrations,
        CelebrationChoice::Trumpets.to_families()
    );
    click_arrow(&mut h, '◄');
    assert_eq!(
        h.app.settings().celebrations,
        CelebrationChoice::DrumRoll.to_families()
    );
}

#[test]
fn the_win_celebration_row_in_one_and_two_seasons_keeps_the_own_choice() {
    let mut own = music_off();
    own.celebrations = CelebrationChoice::Trumpets.to_families();
    let mut h = open_with(own);
    let winter = &SEASONS[0];
    let carnival = &SEASONS[1];
    h.app.apply(crate::effect::Effect::Apply(
        h.app.settings().with_season(winter, true),
    ));
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::Celebration));
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Season"));
    assert!(h.text().contains(&*t("settings.desc.celebration_season")));
    assert!(h.text().contains(&*t(winter.name_key)));

    let cycle = [
        (SeasonWin::SeasonAndGeneral, "Season and general"),
        (SeasonWin::General, "General"),
        (SeasonWin::DrumRoll, "Drum roll"),
        (SeasonWin::Trumpets, "Trumpets"),
        (SeasonWin::Season, "Season"),
    ];
    for (expected, label) in cycle {
        h.press(KeyCode::Right);
        assert_eq!(h.app.settings().season_win, expected);
        assert_eq!(
            h.app.settings().celebrations,
            CelebrationChoice::Trumpets.to_families()
        );
        assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with(label));
        assert!(h.text().contains(&*t(expected.description_key())));
    }

    click_arrow(&mut h, '►');
    assert_eq!(h.app.settings().season_win, SeasonWin::SeasonAndGeneral);
    click_arrow(&mut h, '◄');
    assert_eq!(h.app.settings().season_win, SeasonWin::Season);

    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().season_win, SeasonWin::SeasonAndGeneral);
    h.app.apply(crate::effect::Effect::Apply(
        h.app.settings().with_season(carnival, true),
    ));
    assert_eq!(h.app.settings().season_win, SeasonWin::SeasonAndGeneral);
    assert!(
        bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Season and general")
    );
    assert!(h.text().contains(&*t(carnival.name_key)));

    h.press(KeyCode::Backspace);
    assert_eq!(h.app.settings().season_win, SeasonWin::Season);
    assert_eq!(
        h.app.settings().celebrations,
        CelebrationChoice::Trumpets.to_families()
    );

    h.app.apply(crate::effect::Effect::Apply(
        h.app.settings().with_season(winter, false),
    ));
    assert!(h.app.settings().has_win_season());
    h.app.apply(crate::effect::Effect::Apply(
        h.app.settings().with_season(carnival, false),
    ));
    assert!(!h.app.settings().has_win_season());
    assert!(bare(&line_of(&mut h, &t("settings.row.win_celebration"))).ends_with("Trumpets"));
}

#[test]
fn fades_on_win_toggles_by_keyboard_and_mouse_and_follows_music_dependency() {
    let mut h = open_with(music_off());
    switch_to_tab(&mut h, Tab::Sound);
    let blocked_line = line_of(&mut h, &t("settings.row.fades_on_win"));
    assert!(blocked_line.contains("(On)"), "{blocked_line}");

    let (col, row) = h
        .find(&t("settings.row.fades_on_win"))
        .expect("fades on win row");
    h.click(col, row);
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::GAME_MUSIC))
    );
    assert!(h.app.settings().audio.fades_on_win);

    h.press(KeyCode::Enter);
    assert!(h.app.settings().audio.game_music.enabled);
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::FadesOnWin));
    assert!(bare(&line_of(&mut h, &t("settings.row.fades_on_win"))).ends_with("On"));

    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.fades_on_win);
    assert!(bare(&line_of(&mut h, &t("settings.row.fades_on_win"))).ends_with("Off"));

    h.press(KeyCode::Left);
    assert!(h.app.settings().audio.fades_on_win);

    let line = line_of(&mut h, &t("settings.row.fades_on_win"));
    let right_col = u16::try_from(
        line[..line.rfind('►').expect("right arrow")]
            .chars()
            .count(),
    )
    .expect("right col");
    h.click(right_col, row);
    assert!(!h.app.settings().audio.fades_on_win);
}

#[test]
fn sound_tab_fits_100_by_30_without_scrolling_in_all_nine_locales_and_sizes() {
    use std::time::Instant;

    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{KeyEvent, KeyModifiers};

    use crate::action::{Nav, SettingsInput};
    use crate::audio::AudioStatus;
    use crate::glyphs::Glyphs;
    use crate::screens::settings::SettingsScreen;
    use crate::test_support::sound_styles;
    use crate::theme::Theme;
    use crate::view::ViewCtx;

    let styles = sound_styles();
    let mut terminal =
        Terminal::new(TestBackend::new(100, 30)).unwrap_or_else(|never| match never {});
    let null = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);

    let mut check =
        |locale: Locale, size: InterfaceSize, caps: crate::caps::TerminalCaps, season_on: bool| {
            set_locale(locale);
            let mut settings = Settings {
                locale,
                interface_size: size,
                ..Settings::for_caps(&caps)
            };
            if season_on {
                settings = settings.with_season(&SEASONS[0], true);
                settings.season_win = SeasonWin::SeasonAndGeneral;
            }
            settings.audio.game_music.enabled = true;
            settings.audio.menu_music.enabled = true;
            let theme = Theme::new(settings.theme, caps.color);
            let glyphs = Glyphs::new(settings.glyph_mode);
            let ctx = ViewCtx {
                theme: &theme,
                glyphs: &glyphs,
                settings: &settings,
                caps: &caps,
                audio_status: AudioStatus::Ready,
                sound_styles: &styles,
                saved: None,
                waiting_games: &[],
                pointer: None,
                now: Instant::now(),
                font: crate::app::FontFacts::default(),
                notice: None,
                latest_achievement: None,
                playing_sample: None,
                keys_covered: false,
            };
            let mut screen = SettingsScreen::new();
            for _ in tab_keys(Tab::default().index(), Tab::Sound.index()) {
                screen.handle(&null, Some(SettingsInput::Nav(Nav::FocusNext)), &ctx);
            }
            terminal
                .draw(|frame| screen.draw(frame, frame.area(), &ctx))
                .unwrap_or_else(|never| match never {});
            let lines = crate::test_support::buffer_lines(terminal.backend().buffer());
            assert!(lines.len() <= 30, "{locale:?} {size:?}");
            assert!(
                lines.iter().all(|l| crate::text::width(l) <= 100),
                "{locale:?} {size:?} overflow"
            );
            let text = lines.join("\n");
            assert!(!text.contains("(row "), "{locale:?} {size:?} scrolls");
            for field in Tab::Sound.fields() {
                assert!(
                    text.contains(&*t(field.label_key())),
                    "{locale:?} {size:?} missing {field:?}"
                );
            }
        };

    for locale in Locale::ALL {
        for caps in [TRUE_COLOR, PLAIN] {
            check(locale, InterfaceSize::M, caps, false);
        }
        check(locale, InterfaceSize::M, TRUE_COLOR, true);
    }
    for size in InterfaceSize::ALL {
        check(Locale::EnUs, size, TRUE_COLOR, false);
    }
    set_locale(Locale::EnUs);
}
