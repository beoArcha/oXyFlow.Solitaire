//! The whole path menu -> game -> settings -> quit, for every game, by keyboard and by mouse (P3-09).

use super::*;
use crate::game_ui::variant_label_key;
use crate::i18n::t;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR, wheel};
use oxysol_core::Variant;
use ratatui::crossterm::event::{KeyCode, MouseEventKind};

fn click_text(h: &mut Harness, needle: &str) {
    let found = h.find(needle);
    assert!(found.is_some(), "{needle} is not drawn:\n{}", h.text());
    let (column, row) = found.unwrap_or_default();
    h.click(column, row);
}

/// Clicks the name of a variant in the game list. The name is found after the marks of its row
/// (the favourite mark, then the star or a blank), because a family heading can contain the same
/// word.
fn click_variant(h: &mut Harness, variant: Variant) {
    let key = variant_label_key(variant);
    let label = t(&key);
    let needles = [format!("* {label}"), format!("  {label}")];
    let mut found = needles.iter().find_map(|needle| h.find(needle));
    for _ in 0..10 {
        if found.is_some() {
            break;
        }
        wheel(h, MouseEventKind::ScrollDown, 80, 15);
        found = needles.iter().find_map(|needle| h.find(needle));
    }
    assert!(found.is_some(), "{label} is not drawn: {}", h.text());
    let (column, row) = found.unwrap_or_default();
    h.click(column + 2, row);
}

fn board_variant(h: &Harness) -> Option<Variant> {
    h.app.board().session().map(|session| session.variant())
}

#[test]
fn every_game_goes_from_the_menu_through_the_settings_to_quit_by_keyboard() {
    for variant in Variant::ALL {
        let mut h = Harness::new();
        assert_eq!(h.app.screen(), Screen::MainMenu);

        h.press(KeyCode::Enter);
        assert_eq!(h.app.screen(), Screen::GameSelect, "{variant:?}");
        h.focus_game_variant(variant);
        h.press(KeyCode::Enter);
        assert_eq!(h.app.screen(), Screen::Board, "{variant:?}");
        assert_eq!(board_variant(&h), Some(variant));
        assert!(h.app.modal().is_none(), "{variant:?}");

        h.press(KeyCode::Esc);
        assert_eq!(h.app.screen(), Screen::MainMenu, "{variant:?}");
        assert!(h.text().contains(t("menu.resume").as_ref()), "{variant:?}");

        h.open_menu_entry("settings");
        assert_eq!(h.app.screen(), Screen::Settings, "{variant:?}");
        let before = h.app.settings().aids();
        h.press(KeyCode::Tab);
        h.press(KeyCode::Right);
        assert_ne!(h.app.settings().aids(), before, "{variant:?}");
        assert!(h.storage.borrow().settings.is_some(), "{variant:?}");
        h.press(KeyCode::Esc);
        assert_eq!(h.app.screen(), Screen::MainMenu, "{variant:?}");

        h.open_menu_entry("quit");
        assert!(
            h.app.modal().is_some(),
            "{variant:?}: quit asks confirmation"
        );
        h.press(KeyCode::Right);
        h.press(KeyCode::Enter);
        assert!(h.app.should_quit(), "{variant:?}");
        assert!(
            h.storage
                .borrow()
                .saved
                .get(variant)
                .is_some_and(|saved| saved.record.variant == variant),
            "{variant:?}: quitting keeps the game"
        );
    }
}

#[test]
fn every_game_goes_from_the_menu_through_the_settings_to_quit_by_mouse() {
    for variant in Variant::ALL {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 160, 40);

        click_text(&mut h, &t("common.menu.new_game"));
        assert_eq!(h.app.screen(), Screen::GameSelect, "{variant:?}");
        click_variant(&mut h, variant);
        assert_eq!(h.app.screen(), Screen::Board, "{variant:?}");
        assert_eq!(board_variant(&h), Some(variant));

        click_text(&mut h, &format!("{}: ", t("help.key.esc")));
        assert_eq!(h.app.screen(), Screen::MainMenu, "{variant:?}");

        click_text(&mut h, &t("common.menu.settings"));
        assert_eq!(h.app.screen(), Screen::Settings, "{variant:?}");
        let before = h.app.settings().color_mode;
        click_text(&mut h, &t("settings.tab.display"));
        let color_label = t("settings.row.colors").into_owned();
        let auto_value = t("settings.color.auto").into_owned();
        let (column, row) = h
            .lines_without_pane()
            .iter()
            .enumerate()
            .find_map(|(row, line)| {
                if !line.contains(&color_label) {
                    return None;
                }
                let byte = line.rfind(&auto_value)?;
                let col = line[..byte].chars().count();
                Some((u16::try_from(col).ok()?, u16::try_from(row).ok()?))
            })
            .expect("color depth Auto value");
        h.click(column, row);
        assert_ne!(h.app.settings().color_mode, before, "{variant:?}");
        h.press(KeyCode::Esc);
        assert_eq!(h.app.screen(), Screen::MainMenu, "{variant:?}");

        click_text(&mut h, &t("common.menu.quit"));
        assert!(
            h.app.modal().is_some(),
            "{variant:?}: quit asks confirmation"
        );
        click_text(&mut h, &t("common.dialog.yes"));
        assert!(h.app.should_quit(), "{variant:?}");
    }
}
