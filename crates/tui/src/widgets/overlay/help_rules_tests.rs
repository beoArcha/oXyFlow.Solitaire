//! Integration tests for the help window tabs (Keys and Rules), switching,
//! scrolling, opening from board and menu, and clean rendering.

use oxysol_core::{DrawCount, GameFamily, PyramidRules, SuitCount, Variant};
use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;

use super::{HelpTab, HowToPlay};
use crate::Modal;
use crate::action::Screen;
use crate::caps::TerminalCaps;
use crate::game_ui::rules_name_key;
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale};
use crate::screens::Effect;
use crate::settings::GlyphMode;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};

const WIDTH: u16 = 100;
const HEIGHT: u16 = 30;

fn harness(caps: TerminalCaps) -> Harness {
    Harness::with(MemoryStorage::new(), caps, WIDTH, HEIGHT)
}

fn playing(variant: Variant) -> Harness {
    let mut h = harness(TRUE_COLOR);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(42),
        undo_allowed: true,
    });
    h
}

fn shown(h: &Harness) -> Option<GameFamily> {
    match h.app.modal() {
        Some(Modal::Help(state)) if state.tab == HelpTab::Rules => Some(state.rules.rules),
        _ => None,
    }
}

fn shown_rules(h: &Harness) -> Option<HowToPlay> {
    match h.app.modal() {
        Some(Modal::Help(state)) if state.tab == HelpTab::Rules => Some(state.rules),
        _ => None,
    }
}

fn current_tab(h: &Harness) -> Option<HelpTab> {
    match h.app.modal() {
        Some(Modal::Help(state)) => Some(state.tab),
        _ => None,
    }
}

fn click_text(h: &mut Harness, needle: &str) {
    let (col, row) = h
        .find(needle)
        .unwrap_or_else(|| panic!("{needle} not found"));
    h.click(col, row);
}

fn titled(h: &mut Harness, title: &str) -> bool {
    h.text().contains(&format!(" {title} "))
}

#[test]
fn the_rules_opened_as_how_to_play_are_titled_how_to_play() {
    let mut h = harness(TRUE_COLOR);
    h.app.apply(Effect::HowToPlay);
    let title = i18n::t("help.rules.title").into_owned();
    assert!(titled(&mut h, &title), "{title}");
}

#[test]
fn the_rules_reached_from_help_are_titled_help_rules() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('?');
    h.press(KeyCode::Tab);
    assert_eq!(shown(&h), Some(GameFamily::Klondike));
    let title = i18n::tf(
        "help.rules.title_from_help",
        &[("sep", Glyphs::new(GlyphMode::Unicode).title_separator)],
    );
    assert!(titled(&mut h, &title), "{title}");
}

#[test]
fn the_title_from_help_stays_when_the_game_changes() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('?');
    h.press(KeyCode::Tab);
    h.press(KeyCode::Right);
    assert_eq!(shown(&h), Some(GameFamily::Spider));
    let title = i18n::tf(
        "help.rules.title_from_help",
        &[("sep", Glyphs::new(GlyphMode::Unicode).title_separator)],
    );
    assert!(titled(&mut h, &title), "{title}");
}

#[test]
fn the_help_rules_title_separator_follows_the_glyph_set() {
    let rules = HowToPlay::new(GameFamily::Klondike).reached_from_help();
    assert_eq!(
        rules.title(&Glyphs::new(GlyphMode::Unicode)),
        format!(
            "Help {} Rules",
            Glyphs::new(GlyphMode::Unicode).title_separator
        )
    );
    assert_eq!(
        rules.title(&Glyphs::new(GlyphMode::Ascii)),
        format!(
            "Help {} Rules",
            Glyphs::new(GlyphMode::Ascii).title_separator
        )
    );
}

#[test]
fn switching_between_keys_and_rules_by_key_and_mouse() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('?');
    assert_eq!(current_tab(&h), Some(HelpTab::Keys));

    h.press(KeyCode::Tab);
    assert_eq!(shown(&h), Some(GameFamily::Klondike));
    assert!(h.text().contains("Keys"));
    assert!(h.text().contains("[Rules]"));
    assert!(h.text().contains("[Klondike]"));

    h.press(KeyCode::Tab);
    assert_eq!(current_tab(&h), Some(HelpTab::CommandLine));
    h.press(KeyCode::Tab);
    assert_eq!(current_tab(&h), Some(HelpTab::Keys));
    assert!(h.text().contains("[Keys]"));

    click_text(&mut h, "Rules");
    assert_eq!(shown(&h), Some(GameFamily::Klondike));
    assert!(h.text().contains("[Rules]"));

    click_text(&mut h, "Keys");
    assert_eq!(current_tab(&h), Some(HelpTab::Keys));
    assert!(h.text().contains("[Keys]"));

    h.press(KeyCode::Right);
    assert_eq!(shown(&h), Some(GameFamily::Klondike));
    assert!(h.text().contains("[Rules]"));
}

#[test]
fn rules_opens_on_current_game_from_board() {
    let cases = [
        (Variant::Klondike(DrawCount::Three), GameFamily::Klondike),
        (Variant::Spider(SuitCount::Two), GameFamily::Spider),
        (
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            GameFamily::FreeCell,
        ),
        (Variant::Pyramid(PyramidRules::Classic), GameFamily::Pyramid),
    ];
    for (variant, rules) in cases {
        let mut h = playing(variant);
        h.type_char('?');
        assert_eq!(current_tab(&h), Some(HelpTab::Keys), "{variant:?}");
        h.press(KeyCode::Tab);
        assert_eq!(shown(&h), Some(rules), "{variant:?}");
        let key = rules_name_key(rules);
        let name = i18n::t(&key);
        assert!(h.text().contains(&format!("[{name}]")));

        h.press(KeyCode::Esc);
        assert!(h.app.modal().is_none());

        h.type_char('i');
        assert_eq!(
            shown_rules(&h),
            Some(HowToPlay::new(rules)),
            "via i {variant:?}"
        );
    }
}

#[test]
fn the_rules_follow_the_focused_row_of_the_game_list_and_of_its_headings() {
    let mut h = harness(TRUE_COLOR);
    h.open_menu_entry("new_game");
    let rows = GameFamily::ALL.into_iter().flat_map(|family| {
        let games = Variant::ALL
            .iter()
            .filter(move |game| game.family() == family);
        std::iter::repeat_n(family, 1 + games.count())
    });
    h.press(KeyCode::Home);
    h.press(KeyCode::Up);
    for family in rows {
        h.type_char('i');
        assert_eq!(shown(&h), Some(family));
        h.press(KeyCode::Esc);
        h.type_char('?');
        h.type_char('i');
        assert_eq!(shown(&h), Some(family), "through the Keys tab");
        h.press(KeyCode::Esc);
        h.press(KeyCode::Down);
    }
}

#[test]
fn the_rules_on_the_seed_screen_open_for_the_chosen_game() {
    let mut h = harness(TRUE_COLOR);
    h.open_menu_entry("new_game_from_seed");
    for _ in 0..20 {
        if h.lines()
            .iter()
            .any(|l| l.contains('►') && l.contains("Spider, 1 suit"))
        {
            break;
        }
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Enter);
    h.type_char('i');
    assert_eq!(shown(&h), Some(GameFamily::Spider));
    h.press(KeyCode::Esc);
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    h.type_char('i');
    assert_eq!(shown(&h), Some(GameFamily::Spider));
}

#[test]
fn i_and_menu_item_show_rules_and_can_switch_to_keys() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('i');
    assert_eq!(shown_rules(&h), Some(HowToPlay::new(GameFamily::Klondike)));
    assert!(h.text().contains("[Rules]"));
    h.press(KeyCode::BackTab);
    assert_eq!(current_tab(&h), Some(HelpTab::Keys));
    assert!(h.text().contains("[Keys]"));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());

    click_text(&mut h, "How to play");
    assert_eq!(shown(&h), Some(GameFamily::Klondike));
    assert!(h.text().contains("[Rules]"));
    h.press(KeyCode::BackTab);
    assert_eq!(current_tab(&h), Some(HelpTab::Keys));
    assert!(h.text().contains("[Keys]"));
}

#[test]
fn rules_active_tab_keeps_accent_color_and_underline_like_keys_and_command_line() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('?');
    let (keys_col, keys_row) = h.find("[Keys]").expect("[Keys] tab");
    let keys_style = h.terminal.backend().buffer()[(keys_col, keys_row)].style();

    h.press(KeyCode::Tab);
    let (rules_col, rules_row) = h.find("[Rules]").expect("[Rules] tab");
    let rules_style = h.terminal.backend().buffer()[(rules_col, rules_row)].style();
    assert_eq!(rules_style, keys_style);
    assert!(rules_style.add_modifier.contains(Modifier::UNDERLINED));
    assert!(rules_style.add_modifier.contains(Modifier::BOLD));

    h.press(KeyCode::Tab);
    let (cli_col, cli_row) = h.find("[Command line]").expect("[Command line] tab");
    let cli_style = h.terminal.backend().buffer()[(cli_col, cli_row)].style();
    assert_eq!(rules_style, cli_style);
}

#[test]
fn help_shows_only_the_bindings_of_the_current_screen() {
    let mut menu = harness(TRUE_COLOR);
    menu.type_char('?');
    let menu_text = menu.text();
    assert!(menu_text.contains("Navigation"), "{menu_text}");
    assert!(!menu_text.contains("Finish game"), "{menu_text}");
    assert!(!menu_text.contains("Game menu"), "{menu_text}");
    assert!(!menu_text.contains("Listen"), "{menu_text}");
    assert!(!menu_text.contains("Copy seed"), "{menu_text}");

    let mut select = harness(TRUE_COLOR);
    select.app.apply(Effect::Goto(Screen::GameSelect));
    select.type_char('?');
    let select_text = select.text();
    assert!(select_text.contains("Game menu"), "{select_text}");
    assert!(select_text.contains("Favorite"), "{select_text}");
    assert!(select_text.contains("Undo on or off"), "{select_text}");
    assert!(!select_text.contains("Finish game"), "{select_text}");
    assert!(!select_text.contains("Turn stock"), "{select_text}");

    let mut settings = harness(TRUE_COLOR);
    settings.app.apply(Effect::Goto(Screen::Settings));
    settings.type_char('?');
    let settings_text = settings.text();
    assert!(settings_text.contains("Previous tab"), "{settings_text}");
    assert!(settings_text.contains("Listen"), "{settings_text}");
    assert!(!settings_text.contains("Finish game"), "{settings_text}");
    assert!(!settings_text.contains("Game menu"), "{settings_text}");

    let mut stats = harness(TRUE_COLOR);
    stats.app.apply(Effect::Goto(Screen::Stats));
    stats.type_char('?');
    let stats_text = stats.text();
    assert!(stats_text.contains("Copy seed"), "{stats_text}");
    assert!(stats_text.contains("Check all unchecked"), "{stats_text}");
    assert!(!stats_text.contains("Finish game"), "{stats_text}");
    assert!(!stats_text.contains("Game menu"), "{stats_text}");

    let mut board = playing(Variant::Klondike(DrawCount::One));
    board.type_char('?');
    assert!(board.text().contains("Turn stock"));
    board.press(KeyCode::PageDown);
    let board_text = board.text();
    assert!(board_text.contains("Finish game"), "{board_text}");
    assert!(!board_text.contains("Game menu"), "{board_text}");
    assert!(!board_text.contains("Previous tab"), "{board_text}");
    assert!(!board_text.contains("Page up"), "{board_text}");
}

#[test]
fn the_stop_work_key_shows_in_the_help_of_board_and_stats_in_every_locale() {
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        let label = i18n::t("help.action.stop_solver").into_owned();
        for screen in [Screen::Board, Screen::Stats] {
            let mut h = harness(TRUE_COLOR);
            if screen == Screen::Board {
                h.app.apply(Effect::Start {
                    variant: Variant::Klondike(DrawCount::One),
                    seed: Some(42),
                    undo_allowed: true,
                });
            } else {
                h.app.apply(Effect::Goto(Screen::Stats));
            }
            i18n::set_locale(locale);
            h.type_char('?');
            for _ in 0..8 {
                if h.text().contains(&label) {
                    break;
                }
                h.press(KeyCode::PageDown);
            }
            let text = h.text();
            assert!(text.contains(&label), "{locale:?} {screen:?}: {text}");
            assert!(
                text.lines()
                    .all(|line| line.chars().count() <= usize::from(WIDTH)),
                "{locale:?} {screen:?}"
            );
            i18n::set_locale(Locale::EnUs);
            h.press(KeyCode::Esc);
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn the_stop_work_key_is_not_in_the_help_of_other_screens() {
    for screen in [Screen::MainMenu, Screen::GameSelect, Screen::Settings] {
        let mut h = harness(TRUE_COLOR);
        if screen != Screen::MainMenu {
            h.app.apply(Effect::Goto(screen));
        }
        h.type_char('?');
        for _ in 0..8 {
            assert!(
                !h.text().contains("Stop the solver work"),
                "{screen:?}: {}",
                h.text()
            );
            h.press(KeyCode::PageDown);
        }
    }
}

#[test]
fn every_locale_names_the_stock_action_turn_stock_in_the_help_and_the_moves() {
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        assert_eq!(
            i18n::t("help.action.stock"),
            i18n::t("board.moves.label.turn_stock"),
            "{locale:?}"
        );
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn settings_help_lists_page_and_edge_keys_and_they_move_focus() {
    let mut settings = harness(TRUE_COLOR);
    settings.app.apply(Effect::Goto(Screen::Settings));
    settings.type_char('?');
    let help_text = settings.text();
    assert!(help_text.contains("Next tab"), "{help_text}");
    assert!(help_text.contains("Previous tab"), "{help_text}");
    assert!(help_text.contains("Listen"), "{help_text}");
    for present in ["Page up", "Page down", "First item", "Last item"] {
        assert!(
            help_text.contains(present),
            "missing {present:?} in:\n{help_text}"
        );
    }
    settings.press(KeyCode::Esc);

    let start = settings.text();
    settings.press(KeyCode::End);
    let at_end = settings.text();
    assert_ne!(at_end, start, "End moves focus to last row");
    settings.press(KeyCode::Home);
    assert_eq!(settings.text(), start, "Home moves focus back to first row");
    settings.press(KeyCode::PageDown);
    assert_ne!(settings.text(), start, "PageDown moves to the next section");
    settings.press(KeyCode::PageUp);
    assert_eq!(
        settings.text(),
        start,
        "PageUp moves back to the first section"
    );
}

#[test]
fn rules_to_command_line_and_back_keeps_chosen_game_scroll_and_how_to_play_title() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('i');
    h.press(KeyCode::Right);
    h.press(KeyCode::Down);
    assert_eq!(shown(&h), Some(GameFamily::Spider));
    assert_eq!(shown_rules(&h).map(|s| s.scroll), Some(1));
    let rules_title = i18n::t("help.rules.title").into_owned();
    assert!(titled(&mut h, &rules_title));

    h.press(KeyCode::Tab);
    assert_eq!(current_tab(&h), Some(HelpTab::CommandLine));
    let help_title = i18n::t("common.dialog.help_title").into_owned();
    assert!(titled(&mut h, &help_title));

    h.press(KeyCode::BackTab);
    assert_eq!(shown(&h), Some(GameFamily::Spider));
    assert_eq!(shown_rules(&h).map(|s| s.from_help), Some(false));
    assert_eq!(shown_rules(&h).map(|s| s.scroll), Some(1));
    assert!(titled(&mut h, &rules_title));

    click_text(&mut h, "Keys");
    assert_eq!(current_tab(&h), Some(HelpTab::Keys));
    click_text(&mut h, "Rules");
    assert_eq!(shown(&h), Some(GameFamily::Spider));
    assert_eq!(shown_rules(&h).map(|s| s.from_help), Some(false));
    assert_eq!(shown_rules(&h).map(|s| s.scroll), Some(1));
    assert!(titled(&mut h, &rules_title));
}

#[test]
fn switching_tabs_keeps_scroll_of_every_tab() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('?');
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    h.press(KeyCode::Tab);
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    h.press(KeyCode::Tab);
    h.press(KeyCode::Down);

    h.press(KeyCode::Tab);
    let Modal::Help(state) = h.app.modal().expect("help open") else {
        panic!("expected help modal");
    };
    assert_eq!(state.tab, HelpTab::Keys);
    assert_eq!(state.keys.scroll, 2);
    assert_eq!(state.rules.scroll, 3);
    assert_eq!(state.command_line.scroll, 1);

    h.press(KeyCode::Tab);
    let Modal::Help(state) = h.app.modal().expect("help open") else {
        panic!("expected help modal");
    };
    assert_eq!(state.tab, HelpTab::Rules);
    assert_eq!(state.rules.scroll, 3);

    h.press(KeyCode::Tab);
    let Modal::Help(state) = h.app.modal().expect("help open") else {
        panic!("expected help modal");
    };
    assert_eq!(state.tab, HelpTab::CommandLine);
    assert_eq!(state.command_line.scroll, 1);
}
