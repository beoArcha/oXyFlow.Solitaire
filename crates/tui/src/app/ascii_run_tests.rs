//! `--ascii`: the run draws ASCII, and the stored symbols stay unless the player chooses others.

use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::action::Screen;
use crate::i18n::t;
use crate::settings::GlyphMode;
use crate::storage::memory::MemoryStorage;
use crate::test_support::Harness;

const STORED: [GlyphMode; 3] = [GlyphMode::Unicode, GlyphMode::Font, GlyphMode::Ascii];

fn run_over(stored: GlyphMode) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            glyph_mode: stored,
            font_confirmed: true,
            low_vision_offered: true,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    };
    Harness::starting_in_ascii(storage, None)
}

fn stored_glyphs(h: &Harness) -> Option<GlyphMode> {
    h.storage.borrow().settings.as_ref().map(|s| s.glyph_mode)
}

fn choose(h: &mut Harness, glyph_mode: GlyphMode) {
    let settings = Settings {
        glyph_mode,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(settings));
}

/// Opens the settings and moves the focus to the Symbols row.
fn focus_symbols(h: &mut Harness) {
    h.app.apply(Effect::Goto(Screen::Settings));
    let label = t("settings.row.glyphs").into_owned();
    let focused = format!("> {label}");
    for _ in 0..7 {
        for _ in 0..30 {
            if h.lines_without_pane()
                .iter()
                .any(|line| line.contains(&focused))
            {
                return;
            }
            h.press(KeyCode::Down);
        }
        h.press(KeyCode::Tab);
    }
    panic!("the row {label} was not focused: {}", h.text());
}

#[test]
fn the_run_draws_ascii_whatever_is_stored() {
    for stored in STORED {
        let mut h = run_over(stored);
        assert!(h.text().is_ascii(), "{stored:?}: {}", h.text());
        assert_eq!(stored_glyphs(&h), Some(stored));
    }
}

#[test]
fn another_setting_and_a_reset_of_all_keep_the_stored_symbols() {
    for stored in STORED {
        let mut h = run_over(stored);
        let settings = Settings {
            auto_finish: false,
            ..h.app.settings().clone()
        };
        h.app.apply(Effect::Apply(settings));
        assert_eq!(stored_glyphs(&h), Some(stored));
        h.app.apply(Effect::ResetSettings);
        assert!(h.app.settings().auto_finish);
        assert_eq!(stored_glyphs(&h), Some(stored));
        assert!(h.text().is_ascii(), "{stored:?}: {}", h.text());
    }
}

#[test]
fn the_symbols_row_is_not_marked_and_backspace_leaves_it() {
    for stored in STORED {
        let mut h = run_over(stored);
        focus_symbols(&mut h);
        let reset = t("settings.footer.reset_row").into_owned();
        assert!(h.find(&reset).is_none(), "{stored:?}: {}", h.text());
        h.press(KeyCode::Backspace);
        assert_eq!(stored_glyphs(&h), Some(stored));
        assert_eq!(h.app.settings().glyph_mode, GlyphMode::Ascii);
    }
}

#[test]
fn symbols_chosen_in_the_run_are_stored_and_judged_by_the_real_terminal() {
    let mut h = run_over(GlyphMode::Font);
    focus_symbols(&mut h);
    choose(&mut h, GlyphMode::Unicode);
    assert_eq!(stored_glyphs(&h), Some(GlyphMode::Unicode));
    let reset = t("settings.footer.reset_row").into_owned();
    assert!(h.find(&reset).is_none(), "{}", h.text());
    choose(&mut h, GlyphMode::Ascii);
    assert_eq!(stored_glyphs(&h), Some(GlyphMode::Ascii));
    assert!(h.find(&reset).is_some(), "{}", h.text());
    h.app.apply(Effect::ResetSettings);
    assert_eq!(stored_glyphs(&h), Some(GlyphMode::Unicode));
}

#[test]
fn a_first_start_in_ascii_stores_the_symbols_of_the_terminal() {
    let h = Harness::starting_in_ascii(MemoryStorage::new(), None);
    assert_eq!(h.app.settings().glyph_mode, GlyphMode::Ascii);
    assert_eq!(stored_glyphs(&h), Some(GlyphMode::Unicode));
}
