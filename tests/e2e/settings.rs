//! The Settings screen: its tabs, the rows of Popular, Cards and Screen with their preview, and the
//! question about changes of the look, by keys and by mouse.

use oxysol_core::{DrawCount, PyramidRules, Variant};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::settings::InterfaceSize;
use oxysol_tui::settings::{AuraSize, CardSizeSetting};
use oxysol_tui::theme::{TableColour, ThemeId};
use oxysol_tui::{Modal, Screen, Settings};
use tempfile::TempDir;

use crate::support::board::{assert_hidden, assert_shown, folder, returning};
use crate::support::harness::{Harness, MINIMUM_SIZE, Setup, WIDE_SIZE};
use crate::support::play::Hand;
use crate::support::settings::{
    active_tab, bar_colors, click_row, focus_row, focused_row, ink, labels, muted, open_settings,
    preview, rows, show_tab, value,
};

const TABS: [&str; 8] = [
    "Display", "Cards", "Sound", "Popular", "Gameplay", "Rules", "Seasons", "System",
];

const PREVIEW_TABS: [&str; 3] = ["Display", "Cards", "Popular"];

const POPULAR_ROWS: [&str; 8] = [
    "Theme",
    "Low vision",
    "Card size",
    "Maximum volume",
    "Game music",
    "Auto-finish",
    "Winnable deals only",
    "Language",
];

const CARDS_ROWS: [&str; 13] = [
    "Face style",
    "Face color",
    "Four-color deck",
    "Card size",
    "Back style",
    "Back color",
    "Table color",
    "Table texture",
    "Glow style",
    "Glow color",
    "Glow width",
    "Glow around",
    "Target marks",
];

/// The rows of Cards that a glow style without a glow blocks.
const AURA_ROWS: [&str; 3] = ["Glow color", "Glow width", "Glow around"];

fn settings_screen(folder: &TempDir, tab: &str, change: impl FnOnce(&mut Settings)) -> Harness {
    let mut h = returning(change).open(folder.path());
    open_settings(&mut h, tab);
    h
}

/// Clicks the arrow `sign` at an end of the tab bar.
fn click_bar_end(h: &mut Harness, sign: char) {
    let (_, row) = h.find(" │ ").expect("the screen has a tab bar");
    let line = &h.lines()[usize::from(row)];
    let column = line.chars().position(|drawn| drawn == sign);
    let column = column.expect("the bar has its arrows");
    h.click(u16::try_from(column).expect("the bar is short"), row);
}

#[test]
fn j_set_01_the_tabs_form_a_ring() {
    let folder = folder();
    let mut h = settings_screen(&folder, "Popular", |_| {});
    assert_eq!(active_tab(&mut h), "Popular");
    show_tab(&mut h, TABS[0]);
    let forward: [fn(&mut Harness); 3] = [
        |h| h.press(KeyCode::Tab),
        |h| h.type_char(']'),
        |h| click_bar_end(h, '►'),
    ];
    for next in forward {
        for tab in TABS {
            assert_eq!(active_tab(&mut h), tab);
            let previews = h.find("Preview").is_some();
            assert_eq!(previews, PREVIEW_TABS.contains(&tab), "{tab}");
            next(&mut h);
        }
    }
    let back: [fn(&mut Harness); 3] = [
        |h| h.press(KeyCode::BackTab),
        |h| h.type_char('['),
        |h| click_bar_end(h, '◄'),
    ];
    for previous in back {
        for tab in TABS.iter().rev() {
            previous(&mut h);
            assert_eq!(active_tab(&mut h), *tab);
        }
    }
    for tab in [
        "Gameplay", "Rules", "System", "Cards", "Sound", "Display", "Popular",
    ] {
        h.click_on(&format!(" {tab} "));
        assert_eq!(active_tab(&mut h), tab);
    }
}

#[test]
fn j_set_01_every_tab_shares_one_left_edge() {
    let folder = folder();
    let mut h = settings_screen(&folder, "Display", |_| {});
    let mut edges = Vec::new();
    for tab in TABS {
        show_tab(&mut h, tab);
        let lines = h.lines();
        let left = lines
            .iter()
            .filter(|line| line.contains(" .."))
            .map(|line| {
                let trimmed = line.trim_start();
                let before = line.chars().count() - trimmed.chars().count();
                if trimmed.starts_with(['►', '>']) {
                    before + 2
                } else {
                    before
                }
            })
            .min()
            .expect("the tab has rows");
        edges.push((tab, left));
    }
    let first = edges[0].1;
    assert!(
        edges.iter().all(|(_, left)| *left == first),
        "left edges differ: {edges:?}"
    );
}

#[test]
fn j_set_02_a_popular_row_and_its_own_tab_change_together() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = settings_screen(&folder, "Popular", |_| {});
        assert_eq!(labels(&mut h), POPULAR_ROWS);
        for label in POPULAR_ROWS {
            assert_eq!(focused_row(&mut h).as_deref(), Some(label));
            h.press(KeyCode::Down);
        }
        assert_eq!(focused_row(&mut h).as_deref(), Some("Theme"));

        hand.step(&mut h, "Theme", true);
        assert_eq!(value(&mut h, "Theme"), "Light");
        hand.step(&mut h, "Auto-finish", true);
        assert_eq!(value(&mut h, "Auto-finish"), "Off");
        assert!(!h.saved_settings().auto_finish);

        show_tab(&mut h, "Display");
        assert_eq!(value(&mut h, "Theme"), "Light");
        hand.step(&mut h, "Theme", true);
        show_tab(&mut h, "Gameplay");
        assert_eq!(value(&mut h, "Auto-finish"), "Off");
        hand.step(&mut h, "Auto-finish", false);
        assert!(h.saved_settings().auto_finish);

        show_tab(&mut h, "Popular");
        assert_eq!(value(&mut h, "Theme"), "High contrast");
        assert_eq!(value(&mut h, "Auto-finish"), "On");
    }
}

#[test]
fn j_set_03_every_row_of_cards_shows_in_the_preview_at_once() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = settings_screen(&folder, "Cards", |settings| {
            settings.table_colour = TableColour::Blue;
        });
        assert_eq!(labels(&mut h), CARDS_ROWS);
        for label in CARDS_ROWS {
            let (start, drawn) = (value(&mut h, label), preview(&mut h));
            hand.step(&mut h, label, true);
            assert_ne!(value(&mut h, label), start, "{label}");
            assert!(preview(&mut h) != drawn, "{label} leaves the preview");
            if hand == Hand::Keys {
                hand.step(&mut h, label, false);
                assert_eq!(value(&mut h, label), start, "{label}");
                assert!(preview(&mut h) == drawn, "{label} brings it back");
            }
        }
    }
}

#[test]
fn j_set_03_an_aura_of_marks_only_blocks_the_rows_of_the_glow() {
    let folder = folder();
    let mut h = settings_screen(&folder, "Cards", |_| {});
    h.press_until(KeyCode::Down, |h| {
        focused_row(h).as_deref() == Some("Glow style")
    });
    h.press_until(KeyCode::Right, |h| value(h, "Glow style") == "Marks only");
    for row in rows(&mut h) {
        let blocked = row.value.starts_with('(') && row.value.ends_with(')');
        assert_eq!(blocked, AURA_ROWS.contains(&row.label.as_str()), "{row:?}");
        let is_muted = ink(&mut h, &row.label) == muted();
        assert_eq!(is_muted, blocked, "{row:?}");
    }
    h.press(KeyCode::Down);
    assert_eq!(focused_row(&mut h).as_deref(), Some("Target marks"));
    h.press(KeyCode::Up);
    assert_eq!(focused_row(&mut h).as_deref(), Some("Glow style"));
    let before = rows(&mut h);
    for label in AURA_ROWS {
        focus_row(&mut h, "Target marks");
        click_row(&mut h, label);
        assert_eq!(rows(&mut h), before, "{label}");
    }
}

#[test]
fn j_set_04_a_new_look_is_saved_at_once_without_asking() {
    for (size, hand) in [(MINIMUM_SIZE, Hand::Keys), (WIDE_SIZE, Hand::Mouse)] {
        let folder = folder();
        let mut h = Setup {
            size,
            ..returning(|_| {})
        }
        .open(folder.path());
        open_settings(&mut h, "Display");
        let dark = bar_colors(&mut h);
        hand.step(&mut h, "Theme", true);
        let light = bar_colors(&mut h);
        assert!(light != dark, "the new theme shows on the screen");
        assert_eq!(h.app.settings().theme, ThemeId::Light);
        assert_eq!(h.saved_settings().theme, ThemeId::Light);
        assert_shown(&mut h, "Backspace: Default");
        h.press(KeyCode::Esc);
        assert!(h.modal().is_none());
        assert_eq!(h.screen(), Screen::MainMenu);
        assert_eq!(h.app.settings().theme, ThemeId::Light);
        assert_eq!(h.saved_settings().theme, ThemeId::Light);
        open_settings(&mut h, "Display");
        assert!(bar_colors(&mut h) == light);
    }
}

#[test]
fn j_set_04_click_name_only_focuses_and_mark_or_backspace_resets_row() {
    let folder = folder();
    let mut h = settings_screen(&folder, "Display", |_| {});
    assert_hidden(&mut h, "Backspace: Default");
    click_row(&mut h, "Theme");
    assert_eq!(focused_row(&mut h).as_deref(), Some("Theme"));
    assert_eq!(value(&mut h, "Theme"), "Dark");
    assert_eq!(h.saved_settings().theme, ThemeId::Dark);
    assert_hidden(&mut h, "Backspace: Default");

    Hand::Keys.step(&mut h, "Theme", true);
    assert_eq!(value(&mut h, "Theme"), "Light");
    assert_shown(&mut h, "Backspace: Default");
    let (mark_col, mark_row) = h.find("• ► Theme").expect("changed mark shows");
    h.press(KeyCode::Backspace);
    assert_eq!(value(&mut h, "Theme"), "Dark");
    assert_eq!(h.saved_settings().theme, ThemeId::Dark);
    assert_hidden(&mut h, "Backspace: Default");

    Hand::Mouse.step(&mut h, "Theme", true);
    assert_eq!(value(&mut h, "Theme"), "Light");
    h.click(mark_col, mark_row);
    assert_eq!(value(&mut h, "Theme"), "Dark");
    assert_eq!(h.saved_settings().theme, ThemeId::Dark);
    assert_hidden(&mut h, "Backspace: Default");
}

#[test]
fn j_set_06_the_look_before_low_vision_outlives_a_restart() {
    let folder = folder();
    let mut h = settings_screen(&folder, "Display", |settings| {
        settings.theme = ThemeId::Nord;
        settings.card_size = CardSizeSetting::Small;
        settings.aura_size = AuraSize::Thin;
    });
    Hand::Keys.step(&mut h, "Low vision", true);
    h.press(KeyCode::Esc);
    assert!(h.modal().is_none());
    drop(h);

    let mut h = Setup::at_minimum_size().open(folder.path());
    open_settings(&mut h, "Display");
    assert_eq!(value(&mut h, "Low vision"), "On");
    assert_eq!(value(&mut h, "Theme"), "High contrast");
    Hand::Keys.step(&mut h, "Low vision", false);
    h.press(KeyCode::Esc);
    assert!(h.modal().is_none());
    let saved = h.saved_settings();
    assert_eq!(saved.theme, ThemeId::Nord);
    assert_eq!(saved.card_size, CardSizeSetting::Small);
    assert_eq!(saved.aura_size, AuraSize::Thin);
}

#[test]
fn j_set_06_low_vision_off_keeps_values_changed_meanwhile() {
    let folder = folder();
    let mut h = settings_screen(&folder, "Display", |settings| {
        settings.theme = ThemeId::Nord;
        settings.card_size = CardSizeSetting::Small;
        settings.aura_size = AuraSize::Thin;
    });
    Hand::Keys.step(&mut h, "Low vision", true);
    assert_eq!(value(&mut h, "Theme"), "High contrast");
    Hand::Keys.step(&mut h, "Theme", true);
    let chosen_theme = h.app.settings().theme;
    assert_ne!(chosen_theme, ThemeId::HighContrast);
    Hand::Keys.step(&mut h, "Low vision", false);
    let saved = h.saved_settings();
    assert_eq!(saved.theme, chosen_theme);
    assert_eq!(saved.card_size, CardSizeSetting::Small);
    assert_eq!(saved.aura_size, AuraSize::Thin);
}

/// A new game of `variant` at the interface size `size`, and its board as text.
fn board_at(folder: &TempDir, variant: Variant, size: InterfaceSize) -> (Harness, String) {
    let mut h = Setup {
        start_game: Some(variant),
        ..returning(|settings| settings.interface_size = size)
    }
    .open(folder.path());
    assert_eq!(h.screen(), Screen::Board);
    let board = h.text();
    (h, board)
}

#[test]
fn j_set_05_the_interface_size_names_the_step_the_board_really_uses() {
    for (variant, shown, falls_back) in [
        (
            Variant::Pyramid(PyramidRules::Relaxed),
            "XL (using L)",
            true,
        ),
        (Variant::Klondike(DrawCount::One), "XL", false),
    ] {
        let folders = [folder(), folder()];
        let (_, large) = board_at(&folders[0], variant, InterfaceSize::L);
        let (mut h, extra_large) = board_at(&folders[1], variant, InterfaceSize::XL);
        assert_eq!(large == extra_large, falls_back, "{variant:?}");
        h.press(KeyCode::Esc);
        open_settings(&mut h, "Display");
        assert_eq!(value(&mut h, "Interface size"), shown);
        click_row(&mut h, "Interface size");
        assert_eq!(focused_row(&mut h).as_deref(), Some("Interface size"));
        assert_eq!(value(&mut h, "Interface size"), shown);
        Hand::Mouse.step(&mut h, "Interface size", true);
        assert_eq!(value(&mut h, "Interface size"), "S");
    }
}

#[test]
fn j_set_06_every_row_of_the_look_goes_through_its_values() {
    let rows: [(&str, &[&str]); 4] = [
        (
            "Color vision",
            &[
                "Normal",
                "Protanopia (red)",
                "Deuteranopia (green)",
                "Tritanopia (blue)",
                "Monochrome",
            ],
        ),
        (
            "Color depth",
            &["Auto", "16 colors", "256 colors", "True color"],
        ),
        ("Reduced motion", &["Off", "On"]),
        ("Symbols", &["Unicode", "ASCII"]),
    ];
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = settings_screen(&folder, "Display", |_| {});
        for (label, values) in rows {
            let last = values.len() - 1;
            for (index, shown) in values.iter().enumerate() {
                assert_eq!(value(&mut h, label), *shown);
                if index < last {
                    hand.step(&mut h, label, true);
                }
            }
            focus_row(&mut h, label);
            h.press_until(KeyCode::Left, |h| value(h, label) == values[0]);
        }
        hand.step(&mut h, "Symbols", false);
        assert_shown(&mut h, "Graphics check");
        h.press(KeyCode::Esc);
    }
}

#[test]
fn j_set_06_ascii_symbols_leave_no_other_sign_on_the_screen() {
    let folder = folder();
    let mut h = settings_screen(&folder, "Display", |_| {});
    Hand::Mouse.step(&mut h, "Symbols", true);
    let text = h.text();
    assert!(text.is_ascii(), "{text}");
}

#[test]
fn j_set_06_low_vision_changes_the_look_and_gives_it_back() {
    let look = |settings: &Settings| (settings.theme, settings.card_size, settings.aura_size);
    let before = (ThemeId::Nord, CardSizeSetting::Small, AuraSize::Thin);
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = settings_screen(&folder, "Display", |settings| {
            (settings.theme, settings.card_size, settings.aura_size) = before;
        });
        hand.step(&mut h, "Low vision", true);
        assert_eq!(value(&mut h, "Low vision"), "On");
        assert_eq!(value(&mut h, "Theme"), "High contrast");
        assert_eq!(
            look(h.app.settings()),
            (
                ThemeId::HighContrast,
                CardSizeSetting::Auto,
                AuraSize::Thick
            )
        );
        hand.step(&mut h, "Low vision", false);
        assert_eq!(value(&mut h, "Theme"), "Nord");
        assert_eq!(look(h.app.settings()), before);
        h.press(KeyCode::Esc);
        assert!(!matches!(h.modal(), Some(Modal::Text(_))));
    }
}
