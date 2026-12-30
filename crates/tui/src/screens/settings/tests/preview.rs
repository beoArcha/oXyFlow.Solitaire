//! The preview pane of the settings screen (O-102): it follows every look setting and fits the
//! window beside the list, under it or not at all.

use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField};
use super::super::tabs::{Tab, tab_keys};
use super::{canonical_tab, focus_in_tab, is_focused_row, open_settings, switch_to_tab};
use crate::effect::Effect;
use crate::i18n::{Locale, set_locale, t};
use crate::settings::{Aid, Settings};
use crate::test_support::Harness;

const LABELS: [&str; 4] = [
    "settings.pane.back",
    "settings.pane.focus",
    "settings.pane.carried",
    "settings.pane.target",
];

/// The card that a pane too narrow for four leaves out.
const OPTIONAL_LABEL: &str = "settings.pane.carried";

const PREVIEWED: [Field; 14] = [
    Field::Theme,
    Field::CardBack,
    Field::CardFace,
    Field::FrontStyle,
    Field::BackStyle,
    Field::Glyphs,
    Field::CardSize,
    Field::TableColour,
    Field::TableFeel,
    Field::AuraColour,
    Field::AuraStyle,
    Field::AuraSize,
    Field::Aid(Aid::Aura),
    Field::Aid(Aid::TargetMarks),
];

fn side_by_side() -> Harness {
    let mut h = open_settings();
    h.resize(130, 40);
    h
}

fn focus(h: &mut Harness, field: Field) {
    focus_in_tab(h, canonical_tab(field), field);
}

#[test]
fn every_look_setting_changes_the_preview() {
    for field in PREVIEWED {
        let mut h = side_by_side();
        focus(&mut h, field);
        let before = h.pane_cells();
        assert!(!before.is_empty(), "{field:?}: no preview pane");
        h.press(KeyCode::Right);
        if h.pane_cells() == before {
            h.press(KeyCode::Right);
        }
        assert_ne!(h.pane_cells(), before, "{field:?}");
    }
}

#[test]
fn the_table_colour_changes_the_preview() {
    let mut h = side_by_side();
    focus(&mut h, Field::TableColour);
    let before = h.pane_cells();
    h.press(KeyCode::Right);
    h.press(KeyCode::Right);
    assert_ne!(h.pane_cells(), before, "TableColour");
}

#[test]
fn the_table_feel_changes_the_preview() {
    let mut h = side_by_side();
    focus(&mut h, Field::TableFeel);
    let plain = h.pane_cells();
    h.press(KeyCode::Right);
    let felt = h.pane_cells();
    assert_ne!(felt, plain, "TableFeel felt");
    h.press(KeyCode::Right);
    assert_ne!(h.pane_cells(), felt, "TableFeel lined");
}

#[test]
fn the_card_size_steps_each_change_the_preview() {
    let mut h = side_by_side();
    focus(&mut h, Field::CardSize);
    let mut seen = vec![h.pane_cells()];
    for _ in 0..3 {
        h.press(KeyCode::Right);
        seen.push(h.pane_cells());
    }
    for (index, cells) in seen.iter().enumerate() {
        assert!(
            !seen[..index].contains(cells),
            "card size step {index} looks like an earlier one"
        );
    }
}

#[test]
fn a_setting_outside_the_look_leaves_the_preview_alone() {
    let mut h = side_by_side();
    focus(&mut h, Field::Sound(SoundField::MASTER));
    let before = h.pane_cells();
    h.press(KeyCode::Left);
    assert_eq!(h.pane_cells(), before);
}

#[test]
fn the_card_back_row_no_longer_carries_a_swatch() {
    let mut h = side_by_side();
    switch_to_tab(&mut h, Tab::Cards);
    let line = super::line_of(&mut h, &t(Field::CardBack.label_key()));
    let value = line.trim_end().trim_end_matches(['►', '◄']).trim_end();
    assert!(value.ends_with(&*t("settings.card_back.theme")), "{value}");
}

#[test]
fn the_preview_shows_the_cards_in_the_chosen_glyphs() {
    let mut h = side_by_side();
    let text = h.text();
    for card in ["Q♥", "J♠", "K♦"] {
        assert!(text.contains(card), "{card}");
    }
    focus(&mut h, Field::Glyphs);
    h.press(KeyCode::Right);
    let text = h.text();
    assert!(!text.contains('♥') && !text.contains('♠'), "{text}");
}

#[test]
fn the_preview_stands_beside_the_list_in_a_wide_window_in_every_language() {
    let mut h = side_by_side();
    for locale in Locale::offered() {
        set_locale(locale);
        let mut settings = Settings {
            locale,
            ..Settings::default()
        };
        settings.audio.game_music.enabled = true;
        h.app.apply(Effect::Apply(settings));
        for tab in Tab::ALL {
            switch_to_tab(&mut h, tab);
            for (index, field) in tab.fields().iter().enumerate() {
                let list = h.lines_without_pane();
                assert!(
                    list.iter().any(|line| is_focused_row(line, *field)),
                    "{locale:?} {tab:?} row {index}"
                );
                h.press(KeyCode::Down);
            }
            let text = h.text();
            if tab.has_preview() {
                assert!(
                    text.contains(&*t("settings.pane.title")),
                    "{locale:?} {tab:?}"
                );
                for key in LABELS {
                    assert!(text.contains(&*t(key)), "{locale:?} {tab:?} {key}");
                }
            } else {
                assert!(
                    !text.contains(&*t("settings.pane.title")),
                    "{locale:?} {tab:?}"
                );
            }
            assert!(
                !text.contains(&*t("settings.pane.hidden")),
                "{locale:?} {tab:?}"
            );
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn tabs_without_a_look_show_no_pane_and_no_hidden_note_at_every_size() {
    for (width, height) in [(100, 30), (130, 40), (200, 60)] {
        for tab in [Tab::Sound, Tab::Gameplay, Tab::Rules, Tab::System] {
            let mut h = open_settings();
            h.resize(width, height);
            switch_to_tab(&mut h, tab);
            assert!(
                h.pane_cells().is_empty(),
                "{tab:?} {width}x{height} drew a pane"
            );
            assert!(
                !h.text().contains(&*t("settings.pane.hidden")),
                "{tab:?} {width}x{height} drew a hidden note"
            );
            let last = tab.fields().last().expect("non-empty tab");
            if tab != Tab::Rules || height > 30 {
                assert!(
                    h.text().contains(&*t(last.label_key())),
                    "{tab:?} {width}x{height} last row hidden"
                );
            }
            let lines = h.lines();
            let focused = lines
                .iter()
                .find(|line| line.trim_start().starts_with("► "))
                .expect("focused row");
            let margin = focused.chars().take_while(|ch| *ch == ' ').count();
            assert!(margin > 0, "{tab:?} {width}x{height} list is not centered");
        }
    }
}

#[test]
fn a_narrow_low_window_keeps_the_long_list_and_says_the_preview_is_hidden() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use std::time::Instant;

    use crate::action::{Nav, SettingsInput};
    use crate::audio::AudioStatus;
    use crate::caps::ColorDepth;
    use crate::glyphs::Glyphs;
    use crate::screens::settings::SettingsScreen;
    use crate::settings::Settings;
    use crate::test_support::{TRUE_COLOR, sound_styles};
    use crate::theme::Theme;
    use crate::view::ViewCtx;

    for locale in Locale::offered() {
        set_locale(locale);
        let settings = Settings {
            locale,
            ..Settings::default()
        };
        let theme = Theme::new(settings.theme, ColorDepth::TrueColor);
        let glyphs = Glyphs::new(settings.glyph_mode);
        let sounds = sound_styles();
        let ctx = ViewCtx {
            theme: &theme,
            glyphs: &glyphs,
            settings: &settings,
            caps: &TRUE_COLOR,
            audio_status: AudioStatus::Ready,
            sound_styles: &sounds,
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
        for code in tab_keys(Tab::default().index(), Tab::Cards.index()) {
            screen.handle(
                &ratatui::crossterm::event::KeyEvent::new(
                    code,
                    ratatui::crossterm::event::KeyModifiers::NONE,
                ),
                Some(SettingsInput::Nav(Nav::FocusNext)),
                &ctx,
            );
        }
        let mut terminal =
            Terminal::new(TestBackend::new(60, 30)).unwrap_or_else(|never| match never {});
        terminal
            .draw(|frame| screen.draw(frame, frame.area(), &ctx))
            .unwrap_or_else(|never| match never {});
        let text = crate::test_support::buffer_lines(terminal.backend().buffer()).join("\n");
        assert!(text.contains(&*t("settings.pane.hidden")), "{locale:?}");
        let title = t("settings.pane.title");
        assert!(text.lines().all(|line| line.trim() != title), "{locale:?}");
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_narrow_high_window_from_100_by_52_shows_the_preview_on_the_look_tabs_only() {
    let mut h = open_settings();
    h.resize(100, 52);
    for locale in Locale::offered() {
        set_locale(locale);
        h.app.apply(Effect::Apply(Settings {
            locale,
            ..Settings::default()
        }));
        for tab in Tab::ALL {
            switch_to_tab(&mut h, tab);
            let last_field = *tab.fields().last().expect("non-empty tab");
            focus_in_tab(&mut h, tab, last_field);
            let lines = h.lines();
            let title = lines
                .iter()
                .position(|line| line.contains(&*t("settings.pane.title")));
            let last_row = lines
                .iter()
                .rposition(|line| line.contains(&*t(last_field.label_key())));
            assert!(last_row.is_some(), "{locale:?} {tab:?}");
            let text = lines.join("\n");
            if tab.has_preview() {
                assert!(title.is_some(), "{locale:?} {tab:?}");
                assert!(
                    !text.contains(&*t("settings.pane.hidden")),
                    "{locale:?} {tab:?}"
                );
                for key in LABELS.iter().filter(|key| **key != OPTIONAL_LABEL) {
                    assert!(text.contains(&*t(key)), "{locale:?} {tab:?} {key}");
                }
            } else {
                assert!(title.is_none(), "{locale:?} {tab:?}");
                assert!(
                    !text.contains(&*t("settings.pane.hidden")),
                    "{locale:?} {tab:?}"
                );
            }
        }
    }
    set_locale(Locale::EnUs);
}
