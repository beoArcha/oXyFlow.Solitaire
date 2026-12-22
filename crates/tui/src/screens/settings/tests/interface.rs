//! Interface look rows: preview at once, confirmation on leaving, and keeping that behaviour on
//! Popular aliases as well as on Cards and Screen.

use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField, SoundSlider, Step};
use super::super::tabs::Tab;
use super::{
    bare, changed, focus_in_tab, goto_settings, is_console_font_row, line_of, open_settings, row,
    value,
};

fn look_fields() -> Vec<Field> {
    Tab::Cards
        .fields()
        .iter()
        .chain(Tab::Screen.fields())
        .copied()
        .collect()
}
use oxysol_core::{DrawCount, PyramidRules, Variant};

use crate::action::Screen;
use crate::app::Modal;
use crate::audio::AudioChannel;
use crate::i18n::{Locale, set_locale, t};
use crate::layout::InterfaceSize;
use crate::screens::Effect;
use crate::settings::{AuraColour, AuraSize, AuraStyle, CardBack, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::ThemeId;
use crate::widgets::overlay::TextDialog;

const AURA_ROWS: [Field; 3] = [Field::AuraColour, Field::AuraStyle, Field::AuraSize];

fn focus(h: &mut Harness, field: Field) {
    focus_in_tab(h, super::canonical_tab(field), field);
}

fn saved(h: &Harness) -> Option<Settings> {
    h.storage.borrow().settings.clone()
}

fn leave_and_answer(h: &mut Harness, keep: bool) {
    h.press(KeyCode::Esc);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Confirm { .. }))
    ));
    assert_eq!(h.app.screen(), Screen::Settings);
    if keep {
        h.press(KeyCode::Tab);
    }
    h.press(KeyCode::Enter);
}

#[test]
fn the_aura_rows_cycle_their_values_in_both_directions() {
    let base = Settings::default();
    let mut colour = base.clone();
    for expected in [
        AuraColour::Text,
        AuraColour::Selection,
        AuraColour::Hint,
        AuraColour::Theme,
    ] {
        colour = changed(Field::AuraColour, &colour, Step::Next);
        assert_eq!(colour.aura_colour, expected);
    }
    assert_eq!(
        changed(Field::AuraColour, &base, Step::Previous).aura_colour,
        AuraColour::Hint
    );
    let frame = changed(Field::AuraStyle, &base, Step::Next);
    assert_eq!(frame.aura_style, AuraStyle::Frame);
    let marks = changed(Field::AuraStyle, &frame, Step::Next);
    assert_eq!(marks.aura_style, AuraStyle::MarksOnly);
    assert_eq!(
        changed(Field::AuraStyle, &marks, Step::Next).aura_style,
        AuraStyle::Halo
    );
    assert_eq!(
        changed(Field::AuraStyle, &base, Step::Previous).aura_style,
        AuraStyle::MarksOnly
    );
    let thick = changed(Field::AuraSize, &base, Step::Next);
    assert_eq!(thick.aura_size, AuraSize::Thick);
    assert_eq!(
        changed(Field::AuraSize, &thick, Step::Next).aura_size,
        AuraSize::Thin
    );
}

#[test]
fn the_aura_rows_name_their_values_in_english_and_polish() {
    let english = [
        ("Aura color", "Theme", "Halo", "Thin"),
        ("Aura style", "Text color", "Frame", "Thick"),
        ("Aura size", "Selection color", "Marks only", "Thin"),
    ];
    set_locale(Locale::EnUs);
    let base = Settings::default();
    assert!(
        row(Field::AuraColour, &base, true)
            .trim_start()
            .starts_with(english[0].0)
    );
    assert!(
        row(Field::AuraStyle, &base, true)
            .trim_start()
            .starts_with(english[1].0)
    );
    assert!(
        row(Field::AuraSize, &base, true)
            .trim_start()
            .starts_with(english[2].0)
    );
    assert_eq!(value(Field::AuraColour, &base), "Theme");
    assert_eq!(value(Field::AuraStyle, &base), "Halo");
    assert_eq!(value(Field::AuraSize, &base), "Thin");
    set_locale(Locale::PlPl);
    assert!(
        row(Field::AuraColour, &base, true)
            .trim_start()
            .starts_with("Kolor aury")
    );
    assert_eq!(value(Field::AuraStyle, &base), "Halo");
    assert_eq!(value(Field::AuraSize, &base), "Cienka");
    set_locale(Locale::EnUs);
}

#[test]
fn every_interface_row_previews_at_once_without_saving() {
    for field in look_fields() {
        if is_console_font_row(field) || field == Field::Glyphs {
            continue;
        }
        let before = Settings::default();
        if !changed(field, &before, Step::Next).is_interface_change(&before) {
            continue;
        }
        let mut h = open_settings();
        focus(&mut h, field);
        let before = h.app.settings().clone();
        h.press(KeyCode::Right);
        assert_ne!(h.app.settings(), &before, "{field:?}");
        assert_eq!(saved(&h), None, "{field:?}");
    }
}

#[test]
fn popular_interface_aliases_keep_preview_and_confirm() {
    for field in [Field::Theme, Field::CardSize, Field::FrontStyle] {
        let mut h = open_settings();
        focus_in_tab(&mut h, Tab::Popular, field);
        let before = h.app.settings().clone();
        h.press(KeyCode::Right);
        assert_ne!(h.app.settings(), &before, "{field:?}");
        assert_eq!(saved(&h), None, "{field:?} preview not saved yet");
        assert!(h.text().contains(&*t("settings.preview.note")), "{field:?}");
        leave_and_answer(&mut h, false);
        assert_eq!(h.app.settings(), &before, "{field:?} restored");
        assert!(saved(&h).is_none_or(|s| s == before), "{field:?}");
    }
}

#[test]
fn keeping_the_preview_saves_it_and_leaves_the_screen() {
    for field in AURA_ROWS {
        let mut h = open_settings();
        focus(&mut h, field);
        let before = h.app.settings().clone();
        h.press(KeyCode::Right);
        let previewed = h.app.settings().clone();
        leave_and_answer(&mut h, true);
        assert_eq!(h.app.screen(), Screen::MainMenu, "{field:?}");
        assert!(h.app.modal().is_none(), "{field:?}");
        assert_eq!(h.app.settings(), &previewed, "{field:?}");
        assert_eq!(saved(&h), Some(previewed), "{field:?}");
        assert_ne!(h.app.settings(), &before);
    }
}

#[test]
fn undoing_the_preview_restores_the_settings_and_saves_nothing_new() {
    for field in AURA_ROWS {
        let mut h = open_settings();
        focus(&mut h, field);
        let before = h.app.settings().clone();
        h.press(KeyCode::Right);
        leave_and_answer(&mut h, false);
        assert_eq!(h.app.screen(), Screen::MainMenu, "{field:?}");
        assert_eq!(h.app.settings(), &before, "{field:?}");
        assert_ne!(saved(&h).map(|s| s.aura_style), Some(AuraStyle::Frame));
        assert!(saved(&h).is_none_or(|s| s == before), "{field:?}");
    }
}

#[test]
fn escape_in_the_question_undoes_the_preview() {
    let mut h = open_settings();
    focus(&mut h, Field::Theme);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().theme, ThemeId::Light);
    h.press(KeyCode::Esc);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Confirm { .. }))
    ));
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert_eq!(h.app.settings().theme, ThemeId::Dark);
}

#[test]
fn a_preview_that_returns_to_where_it_started_asks_nothing() {
    let mut h = open_settings();
    focus(&mut h, Field::AuraSize);
    h.press(KeyCode::Right);
    h.press(KeyCode::Left);
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn a_row_outside_the_section_saves_without_the_preview() {
    let mut h = open_settings();
    focus(&mut h, Field::CardBack);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().card_back, CardBack::Monokai);
    focus(
        &mut h,
        Field::Sound(SoundField::Slider(SoundSlider::Channel(AudioChannel::Game))),
    );
    h.press(KeyCode::Enter);
    let written = saved(&h);
    assert!(written.as_ref().is_some_and(|s| !s.audio.game.enabled));
    assert!(written.is_some_and(|s| s.card_back == CardBack::Theme));
    assert_eq!(h.app.settings().card_back, CardBack::Monokai);
}

#[test]
fn the_screen_says_a_preview_is_open_and_the_note_goes_with_it() {
    let mut h = open_settings();
    assert!(!h.text().contains(&*t("settings.preview.note")));
    focus(&mut h, Field::AuraStyle);
    h.press(KeyCode::Right);
    assert!(h.text().contains(&*t("settings.preview.note")));
    leave_and_answer(&mut h, false);
}

#[test]
fn a_click_on_the_arrow_of_an_interface_row_previews_too() {
    let mut h = open_settings();
    focus(&mut h, Field::AuraSize);
    let lines = h.lines_without_pane();
    let found = lines.iter().enumerate().find_map(|(row, line)| {
        if !line.trim_start().starts_with('►') {
            return None;
        }
        let column = line.chars().position(|c| c == '►')?;
        Some((u16::try_from(column).ok()?, u16::try_from(row).ok()?))
    });
    assert!(found.is_some());
    let (column, row) = found.unwrap_or_default();
    h.click(column, row);
    assert_eq!(h.app.settings().aura_size, AuraSize::Thick);
    assert_eq!(saved(&h), None);
}

#[test]
fn interface_size_previews_at_once_and_reverts_when_declined() {
    let mut h = open_settings();
    focus(&mut h, Field::InterfaceSize);
    h.press(KeyCode::Right);
    assert_eq!(
        h.app.settings().interface_size,
        crate::layout::InterfaceSize::L
    );
    assert_eq!(saved(&h), None);
    leave_and_answer(&mut h, false);
    assert_eq!(
        h.app.settings().interface_size,
        crate::layout::InterfaceSize::M
    );
}

fn xl_game(variant: Variant, size: (u16, u16)) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            interface_size: InterfaceSize::XL,
            ..Settings::default()
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, size.0, size.1);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(7),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn interface_row(h: &mut Harness) -> String {
    goto_settings(h);
    focus_in_tab(h, Tab::Screen, Field::InterfaceSize);
    bare(&line_of(h, &t("settings.row.interface_size"))).to_owned()
}

#[test]
fn interface_size_names_the_step_the_board_uses_at_100_by_30() {
    set_locale(Locale::EnUs);
    let plain = interface_row(&mut xl_game(Variant::Klondike(DrawCount::One), (100, 30)));
    assert!(plain.ends_with("XL") && !plain.contains("using"), "{plain}");
    for variant in [Variant::Pyramid(PyramidRules::Relaxed), Variant::BelleLucie] {
        let noted = interface_row(&mut xl_game(variant, (100, 30)));
        assert!(noted.ends_with("XL (using L)"), "{variant:?}: {noted}");
    }
    let mut no_game = Harness::with(
        MemoryStorage {
            settings: Some(Settings {
                interface_size: InterfaceSize::XL,
                ..Settings::default()
            }),
            ..MemoryStorage::default()
        },
        TRUE_COLOR,
        100,
        30,
    );
    let plain = interface_row(&mut no_game);
    assert!(plain.ends_with("XL") && !plain.contains("using"), "{plain}");
}

#[test]
fn interface_size_is_plain_xl_where_it_fits() {
    set_locale(Locale::EnUs);
    let mut h = xl_game(Variant::Pyramid(PyramidRules::Relaxed), (200, 60));
    let plain = interface_row(&mut h);
    assert!(plain.ends_with("XL") && !plain.contains("using"), "{plain}");
}

#[test]
fn the_interface_size_note_and_its_description_fit_at_100_by_30_in_every_offered_locale() {
    for locale in Locale::offered() {
        set_locale(locale);
        let storage = MemoryStorage {
            settings: Some(Settings {
                locale,
                interface_size: InterfaceSize::XL,
                ..Settings::default()
            }),
            ..MemoryStorage::default()
        };
        let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
        h.app.apply(Effect::Start {
            variant: Variant::Pyramid(PyramidRules::Relaxed),
            seed: Some(7),
            undo_allowed: true,
        });
        h.lines();
        let row = interface_row(&mut h);
        let expected = crate::i18n::tf(
            "settings.value.using_step",
            &[
                ("value", &t(InterfaceSize::XL.label_key())),
                ("used", &t(InterfaceSize::L.label_key())),
            ],
        );
        assert!(row.ends_with(&expected), "{}: {row}", locale.id());
        let text = h.text();
        let flat: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let description: String = t("settings.desc.interface_size")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(flat.contains(&description), "{}: {text}", locale.id());
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_interface_size_note_follows_a_change_and_a_resize_with_settings_open() {
    set_locale(Locale::EnUs);
    let mut h = xl_game(Variant::Pyramid(PyramidRules::Relaxed), (100, 30));
    goto_settings(&mut h);
    focus_in_tab(&mut h, Tab::Screen, Field::InterfaceSize);
    let label = t("settings.row.interface_size").into_owned();
    let row_now = |h: &mut Harness| bare(&line_of(h, &label)).to_owned();
    assert!(row_now(&mut h).ends_with("XL (using L)"));
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().interface_size, InterfaceSize::L);
    let plain_l = row_now(&mut h);
    assert!(
        plain_l.ends_with("L") && !plain_l.contains("using"),
        "{plain_l}"
    );
    h.press(KeyCode::Right);
    assert!(row_now(&mut h).ends_with("XL (using L)"));
    h.resize(200, 60);
    let wide = row_now(&mut h);
    assert!(wide.ends_with("XL") && !wide.contains("using"), "{wide}");
    h.resize(100, 30);
    assert!(row_now(&mut h).ends_with("XL (using L)"));
}

#[test]
fn the_interface_size_note_counts_the_room_a_docked_help_window_leaves() {
    set_locale(Locale::EnUs);
    let mut h = xl_game(Variant::BelleLucie, (160, 50));
    let alone = interface_row(&mut h);
    assert!(alone.ends_with("XL"), "{alone}");
    h.press(KeyCode::F(1));
    h.type_char('d');
    let row = line_of(&mut h, &t("settings.row.interface_size"));
    assert!(row.contains("XL (using "), "{row}");
}
