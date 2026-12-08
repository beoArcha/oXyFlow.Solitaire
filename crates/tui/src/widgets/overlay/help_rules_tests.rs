//! Integration tests for the help window tabs (Keys and Rules), switching,
//! scrolling, opening from board and menu, and clean rendering.

use oxysol_core::{DrawCount, PyramidRules, SuitCount, Variant};
use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;

use super::{HelpTab, HelpWindow, HowToPlay, Rules};
use crate::app::Modal;
use crate::caps::TerminalCaps;
use crate::i18n;
use crate::screens::Effect;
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

fn shown(h: &Harness) -> Option<Rules> {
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
    h.app.apply(Effect::Open(Modal::Help(HelpWindow::for_rules(
        HowToPlay::new(Rules::Klondike),
    ))));
    let title = i18n::t("help.rules.title").into_owned();
    assert!(titled(&mut h, &title), "{title}");
}

#[test]
fn the_rules_reached_from_help_are_titled_help_rules() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('?');
    h.press(KeyCode::Tab);
    assert_eq!(shown(&h), Some(Rules::Klondike));
    let title = i18n::t("help.rules.title_from_help").into_owned();
    assert!(titled(&mut h, &title), "{title}");
}

#[test]
fn the_title_from_help_stays_when_the_game_changes() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('?');
    h.press(KeyCode::Tab);
    h.press(KeyCode::Right);
    assert_eq!(shown(&h), Some(Rules::Spider));
    let title = i18n::t("help.rules.title_from_help").into_owned();
    assert!(titled(&mut h, &title), "{title}");
}

#[test]
fn switching_between_keys_and_rules_by_key_and_mouse() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('?');
    assert_eq!(h.app.modal(), Some(&Modal::help()));

    h.press(KeyCode::Tab);
    assert_eq!(shown(&h), Some(Rules::Klondike));
    assert!(h.text().contains("Keys"));
    assert!(h.text().contains("[Rules]"));
    assert!(h.text().contains("[Klondike]"));

    h.press(KeyCode::Tab);
    assert_eq!(current_tab(&h), Some(HelpTab::CommandLine));
    h.press(KeyCode::Tab);
    assert_eq!(current_tab(&h), Some(HelpTab::Keys));
    assert!(h.text().contains("[Keys]"));

    click_text(&mut h, "Rules");
    assert_eq!(shown(&h), Some(Rules::Klondike));
    assert!(h.text().contains("[Rules]"));

    click_text(&mut h, "Keys");
    assert_eq!(current_tab(&h), Some(HelpTab::Keys));
    assert!(h.text().contains("[Keys]"));

    h.press(KeyCode::Right);
    assert_eq!(shown(&h), Some(Rules::Klondike));
    assert!(h.text().contains("[Rules]"));
}

#[test]
fn rules_opens_on_current_game_from_board() {
    let cases = [
        (Variant::Klondike(DrawCount::Three), Rules::Klondike),
        (Variant::Spider(SuitCount::Two), Rules::Spider),
        (
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            Rules::FreeCell,
        ),
        (Variant::Pyramid(PyramidRules::Classic), Rules::Pyramid),
    ];
    for (variant, rules) in cases {
        let mut h = playing(variant);
        h.type_char('?');
        assert_eq!(current_tab(&h), Some(HelpTab::Keys), "{variant:?}");
        h.press(KeyCode::Tab);
        assert_eq!(shown(&h), Some(rules), "{variant:?}");
        let name = i18n::t(rules.name_key());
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
fn i_and_menu_item_show_rules_and_can_switch_to_keys() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('i');
    assert_eq!(shown_rules(&h), Some(HowToPlay::new(Rules::Klondike)));
    assert!(h.text().contains("[Rules]"));
    h.press(KeyCode::BackTab);
    assert_eq!(current_tab(&h), Some(HelpTab::Keys));
    assert!(h.text().contains("[Keys]"));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());

    click_text(&mut h, "How to play");
    assert_eq!(shown(&h), Some(Rules::Klondike));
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
fn rules_to_command_line_and_back_keeps_chosen_game_scroll_and_how_to_play_title() {
    let mut h = harness(TRUE_COLOR);
    h.type_char('i');
    h.press(KeyCode::Right);
    h.press(KeyCode::Down);
    assert_eq!(shown(&h), Some(Rules::Spider));
    assert_eq!(shown_rules(&h).map(|s| s.scroll), Some(1));
    let rules_title = i18n::t("help.rules.title").into_owned();
    assert!(titled(&mut h, &rules_title));

    h.press(KeyCode::Tab);
    assert_eq!(current_tab(&h), Some(HelpTab::CommandLine));
    let help_title = i18n::t("common.dialog.help_title").into_owned();
    assert!(titled(&mut h, &help_title));

    h.press(KeyCode::BackTab);
    assert_eq!(shown(&h), Some(Rules::Spider));
    assert_eq!(shown_rules(&h).map(|s| s.from_help), Some(false));
    assert_eq!(shown_rules(&h).map(|s| s.scroll), Some(1));
    assert!(titled(&mut h, &rules_title));

    click_text(&mut h, "Keys");
    assert_eq!(current_tab(&h), Some(HelpTab::Keys));
    click_text(&mut h, "Rules");
    assert_eq!(shown(&h), Some(Rules::Spider));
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
