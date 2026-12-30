//! Tests for the grouped Rules tab: family headings, current-family ordering and mark,
//! dynamic game lists in descriptions, changed-row signs, mouse/keyboard focus skipping headings,
//! orphaned-heading suppression when scrolling, 100 x 30 fit, and old settings compatibility.

use std::time::{Duration, Instant};

use oxysol_core::{FreeCellRules, GameFamily, GameOptions, OptionId, PyramidRules, Variant};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::super::options::Field;
use super::super::rules_rows;
use super::super::tab_lines::{Heading, TabLine};
use super::super::tabs::{Tab, tab_keys};
use super::{focus_in_tab, is_focused_row, line_of, open_settings, switch_to_tab};
use crate::action::{Nav, SettingsInput};
use crate::app::FontFacts;
use crate::audio::AudioStatus;
use crate::caps::TerminalCaps;
use crate::effect::Effect;
use crate::game_ui::{rules_name_key, variant_label_key};
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::screens::settings::SettingsScreen;
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, sound_styles};
use crate::theme::Theme;
use crate::view::SavedSummary;
use crate::view::ViewCtx;

fn make_screen_on_rules(
    settings: &Settings,
    caps: &TerminalCaps,
    saved: Option<SavedSummary>,
) -> SettingsScreen {
    let theme = Theme::new(settings.theme, caps.color);
    let glyphs = Glyphs::new(settings.glyph_mode);
    let styles = sound_styles();
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings,
        caps,
        audio_status: AudioStatus::Ready,
        sound_styles: &styles,
        saved,
        waiting_games: &[],
        pointer: None,
        now: Instant::now(),
        font: FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let mut screen = SettingsScreen::new();
    let null = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
    for _ in tab_keys(Tab::default().index(), Tab::Rules.index()) {
        screen.handle(&null, Some(SettingsInput::Nav(Nav::FocusNext)), &ctx);
    }
    screen
}

fn draw_rules(
    screen: &mut SettingsScreen,
    settings: &Settings,
    caps: &TerminalCaps,
    saved: Option<SavedSummary>,
    (width, height): (u16, u16),
) -> Vec<String> {
    let theme = Theme::new(settings.theme, caps.color);
    let glyphs = Glyphs::new(settings.glyph_mode);
    let styles = sound_styles();
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings,
        caps,
        audio_status: AudioStatus::Ready,
        sound_styles: &styles,
        saved,
        waiting_games: &[],
        pointer: None,
        now: Instant::now(),
        font: FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let mut terminal =
        Terminal::new(TestBackend::new(width, height)).unwrap_or_else(|never| match never {});
    terminal
        .draw(|frame| screen.draw(frame, frame.area(), &ctx))
        .unwrap_or_else(|never| match never {});
    crate::test_support::buffer_lines(terminal.backend().buffer())
}

fn saved_of(variant: Variant) -> SavedSummary {
    SavedSummary {
        variant,
        elapsed: Duration::from_secs(10),
        moves: 3,
    }
}

fn headings_of(lines: &[TabLine]) -> Vec<Heading> {
    lines
        .iter()
        .filter_map(|line| match line {
            TabLine::Heading(heading) => Some(*heading),
            TabLine::Gap | TabLine::Row(..) => None,
        })
        .collect()
}

#[test]
fn headings_cover_all_games_and_only_families_with_options() {
    set_locale(Locale::EnUs);
    let tab = rules_rows::lines(None);
    let headings = headings_of(tab.lines());
    assert_eq!(headings[0], Heading::Text("settings.heading.all_games"));
    let expected_families: Vec<GameFamily> = [
        GameFamily::Klondike,
        GameFamily::Spider,
        GameFamily::FreeCell,
        GameFamily::Golf,
        GameFamily::TriPeaks,
        GameFamily::Canfield,
        GameFamily::BelleLucie,
        GameFamily::MonteCarlo,
    ]
    .to_vec();
    let got_families: Vec<GameFamily> = headings[1..]
        .iter()
        .filter_map(|heading| match heading {
            Heading::Family { family, current } => {
                assert!(!current, "no family marked without a saved game");
                Some(*family)
            }
            Heading::Text(_) | Heading::Seasons(_) => None,
        })
        .collect();
    assert_eq!(got_families, expected_families);
    for family in GameFamily::ALL {
        let has_options = Variant::ALL
            .into_iter()
            .filter(|v| v.rules().family() == family)
            .any(|v| !v.rules().options().is_empty());
        assert_eq!(got_families.contains(&family), has_options, "{family:?}");
    }
    assert_eq!(tab.lines().len(), 23, "13 rows, 9 headings and 1 gap");
}

#[test]
fn current_family_stands_first_with_mark_and_does_not_jump_inside_the_tab() {
    set_locale(Locale::EnUs);
    let settings = Settings::default();
    let golf = Some(saved_of(Variant::Golf));
    let mut screen = make_screen_on_rules(&settings, &TRUE_COLOR, golf);
    let lines = draw_rules(&mut screen, &settings, &TRUE_COLOR, golf, (100, 30));
    let golf_heading = tf(
        "settings.heading.current_family",
        &[("family", &t(&rules_name_key(GameFamily::Golf)))],
    );
    let klondike_heading = t(&rules_name_key(GameFamily::Klondike)).into_owned();
    let golf_pos = lines
        .iter()
        .position(|line| line.trim_matches([' ', '█', '░']) == golf_heading)
        .expect("Golf marked heading");
    let klondike_pos = lines
        .iter()
        .position(|line| line.trim_matches([' ', '█', '░']) == klondike_heading)
        .expect("Klondike heading");
    assert!(golf_pos < klondike_pos, "Golf stands before Klondike");

    let changed_saved = Some(saved_of(Variant::Canfield));
    let lines_after = draw_rules(
        &mut screen,
        &settings,
        &TRUE_COLOR,
        changed_saved,
        (100, 30),
    );
    let golf_pos_after = lines_after
        .iter()
        .position(|line| line.trim_matches([' ', '█', '░']) == golf_heading)
        .expect("Golf stays marked while in the tab");
    assert_eq!(golf_pos_after, golf_pos, "order does not jump in the tab");

    let ascii_settings = Settings::for_caps(&PLAIN);
    let mut plain_screen = make_screen_on_rules(&ascii_settings, &PLAIN, golf);
    let ascii_lines = draw_rules(&mut plain_screen, &ascii_settings, &PLAIN, golf, (100, 30));
    assert!(
        ascii_lines.iter().any(|line| line.contains("(current)")),
        "mark is not color alone"
    );
    assert!(
        ascii_lines.iter().all(|line| line.is_ascii()),
        "{}",
        ascii_lines.join("\n")
    );

    let pyramid = Some(saved_of(Variant::Pyramid(PyramidRules::Classic)));
    let mut no_opt_screen = make_screen_on_rules(&settings, &TRUE_COLOR, pyramid);
    let no_opt_lines = draw_rules(
        &mut no_opt_screen,
        &settings,
        &TRUE_COLOR,
        pyramid,
        (100, 30),
    );
    assert!(
        !no_opt_lines.iter().any(|line| line.contains("(current)")),
        "family without options gets no heading or mark"
    );
    assert!(
        !no_opt_lines
            .iter()
            .any(|line| line.trim() == t(&rules_name_key(GameFamily::Pyramid)).as_ref())
    );
}

#[test]
fn changed_rule_value_shows_non_color_sign_in_unicode_and_ascii() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Rules, Field::GameOption(OptionId::GolfWrap));
    h.press(KeyCode::Right);
    let line = h
        .lines_without_pane()
        .into_iter()
        .find(|line| is_focused_row(line, Field::GameOption(OptionId::GolfWrap)))
        .expect("GolfWrap row");
    assert!(line.trim_start().starts_with("• "), "{line}");

    let mut ascii = Harness::with(MemoryStorage::new(), PLAIN, 100, 30);
    ascii
        .app
        .apply(Effect::Goto(crate::action::Screen::Settings));
    focus_in_tab(
        &mut ascii,
        Tab::Rules,
        Field::GameOption(OptionId::FreeCellCells),
    );
    ascii.press(KeyCode::Right);
    let ascii_line = ascii
        .lines_without_pane()
        .into_iter()
        .find(|line| is_focused_row(line, Field::GameOption(OptionId::FreeCellCells)))
        .expect("FreeCellCells row");
    assert!(ascii_line.trim_start().starts_with("* "), "{ascii_line}");
    assert!(ascii.text().is_ascii());
}

#[test]
fn descriptions_list_matching_variants_only_when_needed() {
    set_locale(Locale::EnUs);
    let freecell_desc = Field::GameOption(OptionId::FreeCellCells).describe(FontFacts::default());
    assert!(freecell_desc.contains("Applies to:"), "{freecell_desc}");
    assert!(
        freecell_desc.contains(&*t(&variant_label_key(Variant::FreeCell(
            FreeCellRules::Classic
        ))))
    );
    assert!(
        freecell_desc.contains(&*t(&variant_label_key(Variant::FreeCell(
            FreeCellRules::BakersGame
        ))))
    );
    assert!(
        !freecell_desc.contains(&*t(&variant_label_key(Variant::FreeCell(
            FreeCellRules::EightOff
        ))))
    );
    assert!(
        !freecell_desc.contains(&*t(&variant_label_key(Variant::FreeCell(
            FreeCellRules::SeahavenTowers
        ))))
    );

    assert!(rules_rows::needs_variant_list(&[
        Variant::Golf,
        Variant::TriPeaks
    ]));
    assert!(!rules_rows::needs_variant_list(&[Variant::Golf]));

    for (family, options) in rules_rows::family_options() {
        for option in options {
            let variants = rules_rows::variants_with_option(option);
            let needs_list = rules_rows::needs_variant_list(&variants);
            let desc = Field::GameOption(option).describe(FontFacts::default());
            if needs_list {
                assert!(
                    desc.contains("Applies to:"),
                    "{family:?} {option:?} missing list in {desc:?}"
                );
                for variant in variants {
                    let key = variant_label_key(variant);
                    let name = t(&key);
                    assert!(
                        desc.contains(name.as_ref()),
                        "{family:?} {option:?} missing {name:?} in {desc:?}"
                    );
                }
            } else {
                assert!(
                    !desc.contains("Applies to:"),
                    "{family:?} {option:?} repeats full family in {desc:?}"
                );
            }
        }
    }

    let golf_wrap_desc = Field::GameOption(OptionId::GolfWrap).describe(FontFacts::default());
    assert!(
        crate::text::width(&golf_wrap_desc) <= 100,
        "GolfWrap desc should fit one line: {golf_wrap_desc:?} ({} cells)",
        crate::text::width(&golf_wrap_desc)
    );

    let winnable_desc = Field::WinnableOnly.describe(FontFacts::default());
    for variant in Variant::ALL {
        let key = variant_label_key(variant);
        let name = t(&key);
        if variant.rules().solver().is_none() {
            assert!(
                winnable_desc.contains(name.as_ref()),
                "winnable missing {name:?} in {winnable_desc:?}"
            );
        } else {
            assert!(
                !winnable_desc.contains(name.as_ref()),
                "winnable unexpectedly lists {name:?} in {winnable_desc:?}"
            );
        }
    }
}

#[test]
fn rules_tab_reaches_every_row_within_100_columns_at_100_by_30_in_all_sixteen_locales() {
    assert_eq!(Locale::ALL.len(), 16);
    for locale in Locale::ALL {
        set_locale(locale);
        let settings = Settings {
            locale,
            ..Settings::default()
        };
        let golf = Some(saved_of(Variant::Golf));
        let mut screen = make_screen_on_rules(&settings, &TRUE_COLOR, golf);
        let lines = draw_rules(&mut screen, &settings, &TRUE_COLOR, golf, (100, 30));
        let text = lines.join("\n");
        assert!(
            lines.iter().all(|line| crate::text::width(line) <= 100),
            "{locale:?} Rules tab overflows 100 columns:\n{text}"
        );
        let mut full_text = text.clone();
        let null = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
        for _ in 0..Tab::Rules.fields().len() {
            screen.handle(
                &null,
                Some(SettingsInput::Nav(Nav::Down)),
                &ViewCtx {
                    theme: &Theme::new(settings.theme, TRUE_COLOR.color),
                    glyphs: &Glyphs::new(settings.glyph_mode),
                    settings: &settings,
                    caps: &TRUE_COLOR,
                    audio_status: AudioStatus::Ready,
                    sound_styles: &sound_styles(),
                    saved: golf,
                    waiting_games: &[],
                    pointer: None,
                    now: Instant::now(),
                    font: FontFacts::default(),
                    notice: None,
                    latest_achievement: None,
                    playing_sample: None,
                    keys_covered: false,
                },
            );
            full_text.push('\n');
            full_text.push_str(
                &draw_rules(&mut screen, &settings, &TRUE_COLOR, golf, (100, 30)).join("\n"),
            );
        }
        assert!(
            text.contains(&*t("settings.heading.all_games")),
            "{locale:?} missing all_games heading"
        );
        for (family, options) in rules_rows::family_options() {
            let key = rules_name_key(family);
            assert!(full_text.contains(&*t(&key)), "{locale:?} {family:?}");
            for option in options {
                let label = t(Field::GameOption(option).label_key());
                assert!(full_text.contains(label.as_ref()), "{locale:?} {option:?}");
            }
        }
        for option in [OptionId::MonteCarloAutoClose, OptionId::NestorReserveRow] {
            let desc = Field::GameOption(option).describe(FontFacts::default());
            assert!(
                crate::text::width(&desc) <= 200,
                "{locale:?} {option:?} desc too long: {desc:?}"
            );
        }
        let desc = Field::GameOption(OptionId::FreeCellCells).describe(FontFacts::default());
        assert!(
            crate::text::width(&desc) <= 200,
            "{locale:?} FreeCellCells desc too long: {desc:?}"
        );
        let winnable_desc = Field::WinnableOnly.describe(FontFacts::default());
        assert!(
            crate::text::width(&winnable_desc) <= 200,
            "{locale:?} WinnableOnly desc too long: {winnable_desc:?}"
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn polish_rules_tab_uses_owner_agreed_texts() {
    set_locale(Locale::PlPl);
    assert_eq!(t("settings.heading.all_games"), "WSZYSTKIE GRY");
    assert_eq!(t("settings.heading.current_family"), "{family} (bieżąca)");
    assert_eq!(t("settings.row.klondike_empty_column"), "Na pustą kolumnę");
    assert_eq!(t("settings.game_option.king_only"), "Tylko Król");
    assert_eq!(t("settings.game_option.not_adjacent"), "Nie łączą się");
    assert_eq!(t("settings.game_option.adjacent"), "Łączą się");
    assert_eq!(t("settings.game_option.queen_follows"), "Gra się dalej");
    assert_eq!(
        t("settings.game_option.nothing_follows"),
        "Koniec zagrań (trudniej)"
    );
    set_locale(Locale::EnUs);
}

#[test]
fn keyboard_and_mouse_skip_headings_and_reach_every_row() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    h.resize(100, 30);
    switch_to_tab(&mut h, Tab::Rules);

    let golf_heading = t(&rules_name_key(GameFamily::Golf)).into_owned();
    let (hx, hy) = h.find(&golf_heading).expect("Golf heading drawn");
    let before = h.app.settings_focus();
    h.click(hx, hy);
    assert_eq!(
        h.app.settings_focus(),
        before,
        "clicking a heading is inert"
    );

    for (index, field) in Tab::Rules.fields().iter().copied().enumerate() {
        assert_eq!(h.app.settings_focus(), (Tab::Rules.index(), index));
        assert!(
            h.lines_without_pane()
                .iter()
                .any(|line| is_focused_row(line, field)),
            "{field:?} not focused"
        );
        h.press(KeyCode::Down);
    }

    h.press(KeyCode::Up);
    let (gx, gy) = h
        .find(&t(Field::GameOption(OptionId::GolfWrap).label_key()))
        .expect("GolfWrap row drawn");
    h.click(gx, gy);
    assert_ne!(
        h.app.settings_focus(),
        (Tab::Rules.index(), Tab::Rules.fields().len() - 1)
    );
    let reserve = line_of(
        &mut h,
        &t(Field::GameOption(OptionId::NestorReserveRow).label_key()),
    );
    assert!(!reserve.is_empty());
    let (rx, ry) = h
        .find(&t(Field::GameOption(OptionId::NestorReserveRow).label_key()))
        .expect("reserve row drawn");
    h.click(rx, ry);
    assert_eq!(
        h.app.settings_focus(),
        (Tab::Rules.index(), Tab::Rules.fields().len() - 1)
    );
}

#[test]
fn short_window_does_not_draw_an_orphaned_heading_at_the_bottom() {
    set_locale(Locale::EnUs);
    let settings = Settings::default();
    let mut screen = make_screen_on_rules(&settings, &TRUE_COLOR, None);
    let lines = draw_rules(&mut screen, &settings, &TRUE_COLOR, None, (100, 17));
    let klondike = t(&rules_name_key(GameFamily::Klondike)).into_owned();
    let spider = t(&rules_name_key(GameFamily::Spider)).into_owned();
    let freecell = t(&rules_name_key(GameFamily::FreeCell)).into_owned();
    let stripped: Vec<String> = lines
        .iter()
        .map(|line| line.trim_matches([' ', '█', '░']).to_owned())
        .collect();
    assert!(
        stripped.iter().any(|line| line == &klondike),
        "expected {klondike:?} in:\n{}",
        lines.join("\n")
    );
    assert!(
        !stripped.iter().any(|line| line == &spider),
        "Spider heading must not sit alone at the bottom:\n{}",
        lines.join("\n")
    );
    assert!(!stripped.iter().any(|line| line == &freecell));
}

#[test]
fn old_settings_file_still_loads_with_default_game_options() {
    let old = "locale = \"en-US\"\ntheme = \"dark\"\n";
    let parsed: Settings = toml::from_str(old).expect("old settings load");
    assert_eq!(parsed.game_options, GameOptions::DEFAULT);
    assert!(!parsed.winnable_only);
}

#[test]
fn rules_tab_reaches_every_row_at_100_by_30_in_english() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    h.resize(100, 30);
    switch_to_tab(&mut h, Tab::Rules);
    let mut text = h.text();
    assert!(text.contains(&*t("settings.heading.all_games")));
    for _ in 0..Tab::Rules.fields().len() {
        h.press(KeyCode::Down);
        text.push('\n');
        text.push_str(&h.text());
    }
    for (family, options) in rules_rows::family_options() {
        assert!(text.contains(&*t(&rules_name_key(family))), "{family:?}");
        for option in options {
            let label = t(Field::GameOption(option).label_key());
            assert!(text.contains(label.as_ref()), "{option:?}");
        }
    }
}

#[test]
fn mouse_click_on_rules_value_steps_it_and_saves() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    h.resize(100, 30);
    focus_in_tab(&mut h, Tab::Rules, Field::GameOption(OptionId::GolfWrap));
    let val = t("settings.game_option.not_adjacent").into_owned();
    let (col, row) = h.find(&val).expect("GolfWrap value");
    h.click(col, row);
    assert!(h.app.settings().game_options.golf_wrap);
    let line = h
        .lines_without_pane()
        .into_iter()
        .find(|line| is_focused_row(line, Field::GameOption(OptionId::GolfWrap)))
        .expect("focused GolfWrap");
    assert!(line.contains(&*t("settings.game_option.adjacent")));
    assert_eq!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .map(|s| s.game_options.golf_wrap),
        Some(true)
    );
}
