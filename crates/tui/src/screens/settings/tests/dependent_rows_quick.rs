//! Quick options Music dependency on the Sound row (O-147).

use std::time::Instant;

use oxysol_core::{DrawCount, Variant};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField};
use super::super::tabs::Tab;
use super::dependent_rows::{focused_field_of, open_with};
use super::{focus_in_tab, switch_to_tab};
use crate::Modal;
use crate::action::Screen;
use crate::app::FontFacts;
use crate::audio::{AudioStatus, MusicGenre, SoundCue};
use crate::caps::ColorDepth;
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale, t};
use crate::layout::InterfaceSize;
use crate::screens::board::BoardScreen;
use crate::screens::{Effect, ViewCtx};
use crate::settings::{Aid, Settings};
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::{Theme, ThemeId};
use crate::widgets::overlay::{self, QuickOptions};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

fn quick_focus(h: &Harness) -> Option<usize> {
    match h.app.modal() {
        Some(Modal::Quick(state)) => Some(state.focus),
        _ => None,
    }
}

#[test]
fn quick_options_music_follows_sound_switch_and_fits_all_locales() {
    let mut h = Harness::new();
    h.resize(100, 30);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(5),
        undo_allowed: true,
    });
    h.type_char('o');
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().audio.enabled);

    let music_line = h
        .lines()
        .into_iter()
        .find(|line| line.contains(&*t("settings.row.music_enabled")))
        .expect("music line");
    assert!(music_line.contains("(Off "), "{music_line}");

    h.audio.borrow_mut().cues.clear();
    h.press(KeyCode::Down);
    assert_eq!(h.audio.borrow().cues, [SoundCue::MenuMove]);
    assert_eq!(quick_focus(&h), Some(2));

    let track_x = u16::try_from(
        music_line[..music_line.find('[').expect("track")]
            .chars()
            .count(),
    )
    .expect("col")
        + 2;
    let (_, music_row) = h.find(&t("settings.row.music_enabled")).expect("music row");
    h.audio.borrow_mut().cues.clear();
    h.click(track_x, music_row);
    assert_eq!(h.audio.borrow().cues, [SoundCue::MenuMove]);
    assert_eq!(quick_focus(&h), Some(0));
    assert!(!h.app.settings().audio.music.enabled);

    h.press(KeyCode::BackTab);
    assert_eq!(quick_focus(&h), Some(Aid::ALL.len() + 2 + 4));

    let board = BoardScreen::new();
    for locale in Locale::ALL {
        set_locale(locale);
        let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
        for size in InterfaceSize::ALL {
            let mut settings = Settings {
                locale,
                interface_size: size,
                ..Settings::default()
            };
            settings.audio.enabled = false;
            let glyphs = Glyphs::new(settings.glyph_mode);
            let modal = Modal::Quick(QuickOptions::new(&settings, true));
            let ctx = ViewCtx {
                theme: &theme,
                glyphs: &glyphs,
                settings: &settings,
                caps: &TRUE_COLOR,
                audio_status: AudioStatus::Ready,
                sound_styles: &[],
                saved: None,
                pointer: None,
                now: Instant::now(),
                font: FontFacts::default(),
                notice: None,
                latest_achievement: None,
                playing_sample: None,
            };
            let mut term =
                Terminal::new(TestBackend::new(100, 30)).unwrap_or_else(|never| match never {});
            term.draw(|frame| {
                overlay::draw(frame, frame.area(), &modal, &board, &ctx);
            })
            .unwrap_or_else(|never| match never {});
            let buf = term.backend().buffer();
            let lines: Vec<String> = (0..buf.area.height)
                .map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect())
                .collect();
            let music = lines
                .iter()
                .find(|l| l.contains(&*t("settings.row.music_enabled")))
                .expect("music line");
            assert!(music.contains("100%)"), "{locale:?} {size:?}: {music}");
        }
    }
    set_locale(Locale::EnUs);
}

fn reopen_settings(h: &mut Harness) {
    let (col, row) = h.find(&t("common.menu.settings")).expect("settings item");
    h.click(col, row);
    assert_eq!(h.app.screen(), Screen::Settings);
}

#[test]
fn remembered_tab_focus_repairs_upward_when_blocked_from_quick_options() {
    let mut initial = Settings::default();
    initial.audio.music.enabled = true;
    let mut h = open_with(initial);
    focus_in_tab(
        &mut h,
        Tab::Sound,
        Field::Sound(SoundField::Genre(MusicGenre::Jazz)),
    );
    h.press(KeyCode::Esc);

    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(7),
        undo_allowed: true,
    });
    h.type_char('o');
    assert!(matches!(h.app.modal(), Some(Modal::Quick(_))));
    let (music_col, music_row) = h
        .find(&t("settings.row.music_enabled"))
        .expect("music in quick");
    h.click(music_col, music_row);
    assert!(!h.app.settings().audio.music.enabled);
    h.press(KeyCode::Esc);
    h.press(KeyCode::Esc);
    reopen_settings(&mut h);
    assert_eq!(
        focused_field_of(&mut h, Tab::Sound),
        Some(Field::Sound(SoundField::MUSIC))
    );

    switch_to_tab(&mut h, Tab::Popular);
    focus_in_tab(&mut h, Tab::Popular, Field::Sound(SoundField::MUSIC));
    h.press(KeyCode::Esc);
    h.app.apply(Effect::Resume);
    h.type_char('o');
    let (sound_col, sound_row) = h.find(&t("board.options.sound")).expect("sound in quick");
    h.click(sound_col, sound_row);
    assert!(!h.app.settings().audio.enabled);
    h.press(KeyCode::Esc);
    h.press(KeyCode::Esc);
    reopen_settings(&mut h);
    assert_eq!(
        focused_field_of(&mut h, Tab::Popular),
        Some(Field::Sound(SoundField::MASTER))
    );
}
