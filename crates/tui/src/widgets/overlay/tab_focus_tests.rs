//! Tests that the active tab and the focused button differ without color across every overlay
//! window with tabs or buttons, in every theme, color-vision mode, color depth, and glyph mode,
//! and that keyboard and mouse focus both update the rendered state.

use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;

use crate::Modal;
use crate::action::Nav;
use crate::action::Screen;
use crate::caps::{ColorDepth, TerminalCaps};
use crate::dialog::DialogRequest;
use crate::glyphs::is_wgl4;
use crate::i18n::{self, Locale, t, tf};
use crate::screens::Effect;
use crate::settings::{ColorVision, DockSide, GlyphMode, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::Harness;
use crate::theme::ThemeId;
use crate::widgets::controls::keys::keyed;
use crate::widgets::overlay::TextDialog;

fn harness(theme: ThemeId, vision: ColorVision, depth: ColorDepth, unicode: bool) -> Harness {
    let caps = TerminalCaps {
        color: depth,
        unicode,
        remote: false,
    };
    let settings = Settings {
        theme,
        color_vision: vision,
        glyph_mode: if unicode {
            GlyphMode::Unicode
        } else {
            GlyphMode::Ascii
        },
        ..Settings::for_caps(&caps)
    };
    let mut storage = MemoryStorage::new();
    storage.settings = Some(settings);
    Harness::with(storage, caps, 100, 30)
}

fn position_in(lines: &[String], needle: &str) -> (u16, u16) {
    lines
        .iter()
        .enumerate()
        .find_map(|(row, line)| {
            let byte = line.find(needle)?;
            let column = line[..byte].chars().count();
            Some((u16::try_from(column).ok()?, u16::try_from(row).ok()?))
        })
        .unwrap_or_else(|| panic!("missing {needle:?} in:\n{}", lines.join("\n")))
}

fn strip_color_signature(h: &Harness, lines: &[String], needle: &str) -> Vec<(String, Modifier)> {
    let (col, row) = position_in(lines, needle);
    let buf = h.terminal.backend().buffer();
    let len = u16::try_from(needle.chars().count()).unwrap_or(0);
    (col..col + len)
        .map(|x| {
            let cell = &buf[(x, row)];
            (cell.symbol().to_owned(), cell.modifier)
        })
        .collect()
}

fn button_markers(unicode: bool, label: &str) -> String {
    if unicode {
        format!("► {label} ◄")
    } else {
        format!("> {label} <")
    }
}

fn assert_focused_button(h: &Harness, lines: &[String], unicode: bool, label: &str, context: &str) {
    let sig = strip_color_signature(h, lines, &button_markers(unicode, label));
    assert!(
        sig.iter().all(|(_, m)| {
            m.contains(Modifier::BOLD | Modifier::REVERSED) && !m.contains(Modifier::UNDERLINED)
        }),
        "{context}: focused button modifiers: {sig:?}"
    );
}

fn assert_wgl4_and_ascii_controls(
    lines: &[String],
    unicode: bool,
    tab_needle: &str,
    btn_needle: &str,
    context: &str,
) {
    for line in lines {
        for ch in line.chars() {
            assert!(ch.is_ascii() || is_wgl4(ch), "{context}: non-WGL4 {ch:?}");
        }
    }
    if !unicode {
        for needle in [tab_needle, btn_needle] {
            for ch in needle.chars() {
                assert!(ch.is_ascii(), "{context}: non-ASCII {ch:?} in {needle:?}");
            }
        }
    }
}

fn assert_tab_and_button_differ_without_color(
    h: &Harness,
    lines: &[String],
    tab_needle: &str,
    button_needle: &str,
    context: &str,
) {
    let tab = strip_color_signature(h, lines, tab_needle);
    let button = strip_color_signature(h, lines, button_needle);
    assert_ne!(tab, button, "{context}");
    assert!(
        tab.iter().all(|(_, m)| {
            m.contains(Modifier::BOLD | Modifier::UNDERLINED) && !m.contains(Modifier::REVERSED)
        }),
        "{context}: active tab modifiers: {tab:?}"
    );
    assert!(
        button.iter().all(|(_, m)| {
            m.contains(Modifier::BOLD | Modifier::REVERSED) && !m.contains(Modifier::UNDERLINED)
        }),
        "{context}: focused button modifiers: {button:?}"
    );
}

#[test]
fn active_tab_and_focused_button_differ_without_color_in_every_theme_vision_and_glyph_mode() {
    i18n::set_locale(Locale::EnUs);
    let close = tf("help.rules.close", &[("key", "Esc")]);
    for theme in ThemeId::ALL {
        for vision in ColorVision::ALL {
            for depth in [ColorDepth::Ansi16, ColorDepth::TrueColor] {
                for unicode in [true, false] {
                    let ctx = format!("{theme:?} {vision:?} {depth:?} unicode={unicode}");
                    let btn = button_markers(unicode, &close);
                    let mut h = harness(theme, vision, depth, unicode);
                    h.type_char('?');
                    let lines = h.lines();
                    assert_tab_and_button_differ_without_color(&h, &lines, "[Keys]", &btn, &ctx);
                    assert_wgl4_and_ascii_controls(&lines, unicode, "[Keys]", &btn, &ctx);

                    h.press(KeyCode::Tab);
                    let lines = h.lines();
                    assert_tab_and_button_differ_without_color(
                        &h,
                        &lines,
                        "[Klondike]",
                        &btn,
                        &ctx,
                    );
                    assert_tab_and_button_differ_without_color(&h, &lines, "[Rules]", &btn, &ctx);
                    assert_wgl4_and_ascii_controls(&lines, unicode, "[Klondike]", &btn, &ctx);

                    h.press(KeyCode::Tab);
                    let lines = h.lines();
                    assert_tab_and_button_differ_without_color(
                        &h,
                        &lines,
                        "[Command line]",
                        &btn,
                        &ctx,
                    );
                    assert_wgl4_and_ascii_controls(&lines, unicode, "[Command line]", &btn, &ctx);
                }
            }
        }
    }
}

#[test]
fn keyboard_and_mouse_update_active_tab_while_focused_button_stays_distinct() {
    i18n::set_locale(Locale::EnUs);
    let btn = button_markers(true, "Close [Esc]");
    let mut h = harness(
        ThemeId::HighContrast,
        ColorVision::Normal,
        ColorDepth::TrueColor,
        true,
    );
    h.type_char('?');
    let lines = h.lines();
    assert_tab_and_button_differ_without_color(&h, &lines, "[Keys]", &btn, "open keys");

    h.press(KeyCode::Tab);
    let lines = h.lines();
    assert_tab_and_button_differ_without_color(&h, &lines, "[Klondike]", &btn, "tab to rules");

    h.press(KeyCode::Right);
    let lines = h.lines();
    assert_tab_and_button_differ_without_color(&h, &lines, "[Spider]", &btn, "right to spider");
    assert!(!lines.join("\n").contains("[Klondike]"));

    let (col, row) = position_in(&lines, "FreeCell");
    h.click(col, row);
    let lines = h.lines();
    assert_tab_and_button_differ_without_color(&h, &lines, "[FreeCell]", &btn, "click freecell");

    let (col, row) = position_in(&lines, "Command line");
    h.click(col, row);
    let lines = h.lines();
    assert_tab_and_button_differ_without_color(&h, &lines, "[Command line]", &btn, "click cmd");
}

#[test]
fn docked_help_active_tab_and_close_button_differ_without_color() {
    i18n::set_locale(Locale::EnUs);
    let caps = TerminalCaps {
        color: ColorDepth::TrueColor,
        unicode: true,
        remote: false,
    };
    let mut storage = MemoryStorage::new();
    storage.settings = Some(Settings {
        help_dock: DockSide::Right,
        ..Settings::for_caps(&caps)
    });
    let mut h = Harness::with(storage, caps, 130, 40);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h.type_char('?');
    let lines = h.lines();
    let close_sig = strip_color_signature(&h, &lines, "Close [Esc]");
    assert!(
        close_sig
            .iter()
            .all(|(_, m)| !m.contains(Modifier::BOLD) && !m.contains(Modifier::REVERSED)),
        "docked keys unfocused Close modifiers: {close_sig:?}"
    );
    h.press(KeyCode::F(6));
    let lines = h.lines();
    assert_tab_and_button_differ_without_color(
        &h,
        &lines,
        "◄ Keys ►",
        "Close [Esc]",
        "docked focus",
    );
}

#[test]
fn quick_options_keyboard_and_mouse_focus_update_buttons_distinctly() {
    i18n::set_locale(Locale::EnUs);
    let close = keyed(Nav::Back, &t("menu.footer.close"));
    for unicode in [true, false] {
        let mut h = harness(
            ThemeId::Dark,
            ColorVision::Normal,
            ColorDepth::TrueColor,
            unicode,
        );
        h.press(KeyCode::Enter);
        h.press(KeyCode::Enter);
        h.type_char('o');
        assert!(matches!(h.app.modal(), Some(Modal::Quick(_))));
        assert!(h.text().contains(&format!("[ {close} ]")));

        h.press(KeyCode::Up);
        let lines = h.lines();
        assert_focused_button(&h, &lines, unicode, &close, "quick close");

        let (col, row) = position_in(&lines, &close);
        h.click(col, row);
        assert!(h.app.modal().is_none());
    }
}

#[test]
fn settings_dialogs_and_confirmations_update_button_focus_by_keyboard_and_mouse() {
    i18n::set_locale(Locale::EnUs);
    let yes = t("common.dialog.yes").into_owned();
    let no = t("common.dialog.no").into_owned();

    let mut h = harness(
        ThemeId::Dark,
        ColorVision::Normal,
        ColorDepth::TrueColor,
        true,
    );
    h.app.apply(Effect::Open(DialogRequest::confirm(
        "board.confirm.quit",
        Effect::Quit,
    )));
    let lines = h.lines();
    assert_focused_button(&h, &lines, true, &no, "confirm initial no");
    assert!(lines.join("\n").contains(&format!("  {yes}  ")));

    h.press(KeyCode::Tab);
    let lines = h.lines();
    assert_focused_button(&h, &lines, true, &yes, "confirm tab yes");
    assert!(lines.join("\n").contains(&format!("  {no}  ")));

    let (col, row) = position_in(&lines, &yes);
    h.click(col, row);
    assert!(h.app.should_quit());

    let mut settings_h = harness(
        ThemeId::HighContrast,
        ColorVision::Monochrome,
        ColorDepth::Ansi16,
        false,
    );
    settings_h.open_menu_entry("settings");
    assert_eq!(settings_h.app.screen(), Screen::Settings);
    settings_h
        .app
        .apply(Effect::Open(crate::dialog::DialogRequest::confirm(
            "settings.confirm.reset_all",
            Effect::ResetSettings,
        )));
    let lines = settings_h.lines();
    assert_focused_button(
        &settings_h,
        &lines,
        false,
        &no,
        "settings confirm initial no",
    );
    settings_h.press(KeyCode::Left);
    let lines = settings_h.lines();
    assert_focused_button(
        &settings_h,
        &lines,
        false,
        &yes,
        "settings confirm left yes",
    );
    let (col, row) = position_in(&lines, &no);
    settings_h.click(col, row);
    assert_eq!(settings_h.app.screen(), Screen::Settings);
    assert!(settings_h.app.modal().is_none());

    let mut gfx_h = harness(
        ThemeId::Light,
        ColorVision::Tritanopia,
        ColorDepth::TrueColor,
        true,
    );
    gfx_h.app.apply(Effect::Apply(Settings {
        glyph_mode: GlyphMode::Font,
        ..gfx_h.app.settings().clone()
    }));
    let lines = gfx_h.lines();
    assert_focused_button(&gfx_h, &lines, true, &no, "gfx initial no");
    gfx_h.press(KeyCode::Tab);
    let lines = gfx_h.lines();
    assert_focused_button(&gfx_h, &lines, true, &yes, "gfx tab yes");
    let (col, row) = position_in(&lines, &no);
    gfx_h.click(col, row);
    assert!(matches!(
        gfx_h.app.modal(),
        Some(Modal::Text(TextDialog::Alert { .. }))
    ));
    let ok = t("common.dialog.ok").into_owned();
    let lines = gfx_h.lines();
    assert_focused_button(&gfx_h, &lines, true, &ok, "gfx declined ok");
}
