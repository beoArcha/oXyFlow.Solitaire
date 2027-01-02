//! Tests for per-row reset (`Backspace` / mark click / footer button), changed-row marks in
//! Unicode and ASCII modes, and the last-genre-on refusal.

use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField, Step};
use super::super::reset::{is_changed, reset_field};
use super::super::tabs::Tab;
use super::super::values::changed_for_facts;
use super::{canonical_fields, focus_in_tab, line_of, open_settings};
use crate::app::{CardFontState, FontFacts};
use crate::audio::{MusicGenre, MusicGenres, SoundCue};
use crate::effect::Effect;
use crate::i18n::{Locale, set_locale, t};
use crate::settings::seasons::{SEASONS, SeasonStart};
use crate::settings::{Settings, TerminalKind};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, sound_styles};
use crate::theme::ThemeId;

fn editable_facts() -> FontFacts {
    FontFacts {
        terminal: TerminalKind::ClassicConsole,
        owns_window: true,
        card_font: CardFontState::Off,
        ..FontFacts::default()
    }
}

#[test]
fn every_canonical_field_shows_mark_and_resets_only_itself() {
    let base = Settings::for_caps(&TRUE_COLOR)
        .with_season_start(SEASONS, SeasonStart::Off)
        .with_season_start(SEASONS, SeasonStart::Ask);
    let styles = sound_styles();
    let facts = editable_facts();
    let mut checked = 0usize;

    for field in canonical_fields() {
        if field.is_action() {
            assert!(!is_changed(field, &base, &TRUE_COLOR), "{field:?}");
            continue;
        }
        assert!(!is_changed(field, &base, &TRUE_COLOR), "{field:?} default");
        let stepped = {
            let next = changed_for_facts(field, &base, Step::Next, &styles, facts, true);
            if next != base {
                next
            } else {
                changed_for_facts(field, &base, Step::Previous, &styles, facts, true)
            }
        };
        assert_ne!(stepped, base, "{field:?} should step");
        assert!(is_changed(field, &stepped, &TRUE_COLOR), "{field:?} mark");
        let restored = reset_field(field, &stepped, &TRUE_COLOR);
        assert_eq!(restored, base, "{field:?} reset restores only itself");
        assert!(
            !is_changed(field, &restored, &TRUE_COLOR),
            "{field:?} clean"
        );
        checked += 1;
    }
    assert!(checked > 50, "expected all canonical fields, got {checked}");
}

#[test]
fn changed_mark_is_asterisk_in_ascii_mode_and_help_uses_asterisk() {
    set_locale(Locale::EnUs);
    let mut h = Harness::with(MemoryStorage::new(), PLAIN, 120, 40);
    h.app.apply(Effect::Goto(crate::action::Screen::Settings));
    focus_in_tab(&mut h, Tab::Popular, Field::Theme);
    h.press(KeyCode::Right);
    let theme_line = line_of(&mut h, &t(Field::Theme.label_key()));
    assert!(theme_line.trim_start().starts_with("* "), "{theme_line}");
    assert!(!theme_line.contains('•'), "{theme_line}");
    assert!(h.text().is_ascii(), "{}", h.text());

    h.type_char('?');
    let help = h.text();
    assert!(help.contains("Default value (rows marked *)"), "{help}");
    assert!(!help.contains('•'), "{help}");
    assert!(help.is_ascii(), "{help}");
}

#[test]
fn last_genre_differs_from_default_shows_mark_and_refuses_backspace() {
    set_locale(Locale::EnUs);
    let mut only_holiday = Settings::for_caps(&TRUE_COLOR);
    only_holiday.audio.enabled = true;
    only_holiday.audio.game_music.enabled = true;
    only_holiday.audio.genres = MusicGenres {
        jazz: false,
        pop: false,
        electro: false,
        calm: false,
        holiday: true,
        carnival: false,
        valentine: false,
    };
    let holiday = Field::Sound(SoundField::Genre(MusicGenre::Holiday));
    assert!(is_changed(holiday, &only_holiday, &TRUE_COLOR));

    let mut h = open_settings();
    h.app.apply(Effect::Apply(only_holiday));
    focus_in_tab(&mut h, Tab::Sound, holiday);
    let line = line_of(&mut h, &t(holiday.label_key()));
    assert!(line.trim_start().starts_with("• "), "{line}");

    h.audio.borrow_mut().cues.clear();
    h.press(KeyCode::Backspace);
    assert!(h.app.settings().audio.genres.holiday);
    assert!(h.text().contains(&*t("settings.value.last_genre")));
    assert_eq!(h.audio.borrow().cues, [SoundCue::MenuUnavailable]);
}

#[test]
fn footer_reset_button_is_clickable_and_resets_the_focused_row() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Popular, Field::Theme);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().theme, ThemeId::Light);
    let label = format!("Backspace: {}", t("settings.footer.reset_row"));
    let (col, row) = h.find(&label).expect("footer reset button");
    h.click(col, row);
    assert_eq!(h.app.settings().theme, ThemeId::Dark);
    assert!(h.find(&label).is_none());
}
