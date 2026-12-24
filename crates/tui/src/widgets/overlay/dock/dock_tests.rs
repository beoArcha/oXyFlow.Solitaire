use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;

use super::super::{HelpTab, HelpWindow, HowToPlay};
use super::dock_view;
use super::{self as dock};
use crate::Modal;
use oxysol_core::GameFamily;

#[path = "keys_tests.rs"]
mod keys_tests;
use crate::action::Screen;
use crate::input::action_for_overlay_key;
use crate::screens::Effect;
use crate::settings::DockSide;

const SCREEN_130: Rect = Rect::new(0, 0, 130, 40);
const SCREEN_200: Rect = Rect::new(0, 0, 200, 60);
const SCREEN_100: Rect = Rect::new(0, 0, 100, 30);

fn press(help: &mut HelpWindow, rect: Rect, code: KeyCode) -> Option<Effect> {
    let key = KeyEvent::new(code, KeyModifiers::NONE);
    dock::handle_key(
        help,
        rect,
        &key,
        action_for_overlay_key(&key, Screen::Board).and_then(crate::action::Action::nav),
    )
}

fn mouse(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

fn click(column: u16, row: u16) -> MouseEvent {
    mouse(MouseEventKind::Down(MouseButton::Left), column, row)
}

fn dock_at(side: DockSide, screen: Rect) -> Rect {
    dock::split(screen, side).map_or(Rect::default(), |(rect, _)| rect)
}

#[test]
fn a_docked_window_takes_the_room_beyond_the_board_minimum() {
    assert_eq!(
        dock::split(SCREEN_130, DockSide::Right),
        Some((Rect::new(100, 0, 30, 40), Rect::new(0, 0, 100, 40)))
    );
    assert_eq!(
        dock::split(SCREEN_130, DockSide::Left),
        Some((Rect::new(0, 0, 30, 40), Rect::new(30, 0, 100, 40)))
    );
    assert_eq!(
        dock::split(SCREEN_200, DockSide::Right),
        Some((Rect::new(140, 0, 60, 60), Rect::new(0, 0, 140, 60)))
    );
}

#[test]
fn docking_falls_back_to_centre_on_a_narrow_screen_and_for_the_centre_side() {
    assert_eq!(dock::split(SCREEN_100, DockSide::Right), None);
    assert_eq!(dock::split(SCREEN_100, DockSide::Left), None);
    assert_eq!(dock::split(Rect::new(0, 0, 129, 40), DockSide::Right), None);
    assert_eq!(dock::split(SCREEN_200, DockSide::Centre), None);
}

#[test]
fn only_the_help_window_is_dockable() {
    assert!(dock_view::is_dockable(&Modal::help()));
    assert!(dock_view::is_dockable(&Modal::Help(HelpWindow::for_rules(
        HowToPlay::new(GameFamily::Klondike)
    ))));
    assert!(dock_view::is_dockable(&Modal::Help(
        HelpWindow::for_command_line()
    )));
    assert!(!dock_view::is_dockable(&Modal::pause(true)));
    assert!(dock_view::centred_frame(&Modal::pause(true), SCREEN_130).is_none());
}

#[test]
fn the_placement_button_sits_on_the_top_border_and_is_clickable() {
    let frame = dock_view::centred_frame(&Modal::help(), SCREEN_130);
    let frame = frame.unwrap_or_default();
    let button = dock::button_rect(frame, DockSide::Centre);
    assert_eq!(button.y, frame.y);
    assert_eq!(button.right(), frame.right() - 2);
    assert!(dock::button_hit(
        frame,
        DockSide::Centre,
        (button.x, button.y)
    ));
    assert!(!dock::button_hit(
        frame,
        DockSide::Centre,
        (frame.x, frame.y + 5)
    ));
}

#[test]
fn every_wrapped_row_fits_the_docked_width() {
    let windows = [
        HelpWindow::new(),
        HelpWindow::for_rules(HowToPlay::new(GameFamily::Klondike)),
        HelpWindow::for_rules(HowToPlay::new(GameFamily::Pyramid)),
        HelpWindow::for_command_line(),
    ];
    for width in [28_u16, 58] {
        for window in &windows {
            for row in dock_view::body(window, width) {
                let used = row.lead.chars().count() + row.text.chars().count();
                assert!(used <= usize::from(width), "{used} > {width}: {row:?}");
            }
        }
    }
}

#[test]
fn the_docked_rules_are_wrapped_once_to_the_width_of_the_window() {
    let window = HelpWindow::for_rules(HowToPlay::new(GameFamily::Klondike));
    let rows: Vec<String> = dock_view::body(&window, 26)
        .into_iter()
        .map(|row| format!("{}{}", row.lead, row.text))
        .collect();
    for lines in [
        [
            "- Seven columns hold 1 to",
            "  7 cards. Only the top",
            "  card of each column is",
            "  face up.",
        ],
        ["h", "  Highlight a move you can", "  make.", "w"],
        [
            "  with every card known.",
            "With the mouse: click a",
            "card, then click its",
            "target; double-click sends",
        ],
    ] {
        assert!(rows.windows(4).any(|shown| shown == lines), "{rows:#?}");
    }
}

#[test]
fn the_keys_tab_is_one_column_that_needs_scrolling_at_thirty_columns() {
    let rows = dock_view::body(&HelpWindow::new(), 28);
    assert!(rows.len() > 35, "{}", rows.len());
}

#[test]
fn end_and_home_reach_the_last_and_the_first_line_and_stop_there() {
    let rect = dock_at(DockSide::Right, SCREEN_130);
    let mut help = HelpWindow::new();
    let max = dock::max_scroll(&help, rect);
    assert!(max > 0);
    press(&mut help, rect, KeyCode::End);
    assert_eq!(help.scroll(), max);
    press(&mut help, rect, KeyCode::Down);
    assert_eq!(help.scroll(), max);
    press(&mut help, rect, KeyCode::Home);
    assert_eq!(help.scroll(), 0);
    press(&mut help, rect, KeyCode::Up);
    assert_eq!(help.scroll(), 0);
}

#[test]
fn tab_walks_the_three_tabs_and_wraps() {
    let rect = dock_at(DockSide::Right, SCREEN_130);
    let mut help = HelpWindow::new();
    press(&mut help, rect, KeyCode::Tab);
    assert_eq!(help.tab, HelpTab::Rules);
    press(&mut help, rect, KeyCode::Tab);
    assert_eq!(help.tab, HelpTab::CommandLine);
    press(&mut help, rect, KeyCode::Tab);
    assert_eq!(help.tab, HelpTab::Keys);
}

#[test]
fn left_and_right_switch_games_on_the_rules_tab_and_tabs_elsewhere() {
    let rect = dock_at(DockSide::Right, SCREEN_130);
    let mut help = HelpWindow::new();
    press(&mut help, rect, KeyCode::Right);
    assert_eq!(help.tab, HelpTab::Rules);
    assert_eq!(help.rules.rules, GameFamily::Klondike);
    press(&mut help, rect, KeyCode::Right);
    assert_eq!(help.rules.rules, GameFamily::ALL[1]);
    press(&mut help, rect, KeyCode::Left);
    assert_eq!(help.rules.rules, GameFamily::Klondike);
}

#[test]
fn question_mark_and_i_jump_to_their_tabs_and_escape_or_enter_close() {
    let rect = dock_at(DockSide::Left, SCREEN_130);
    let mut help = HelpWindow::for_command_line();
    let key = KeyEvent::new(KeyCode::Char('?'), KeyModifiers::SHIFT);
    dock::handle_key(
        &mut help,
        rect,
        &key,
        action_for_overlay_key(&key, Screen::Board).and_then(crate::action::Action::nav),
    );

    assert_eq!(help.tab, HelpTab::Keys);
    assert_eq!(press(&mut help, rect, KeyCode::Esc), Some(Effect::None));
    assert_eq!(press(&mut help, rect, KeyCode::Enter), Some(Effect::None));
}

#[test]
fn the_wheel_scrolls_only_when_the_pointer_is_over_the_window() {
    let rect = dock_at(DockSide::Right, SCREEN_130);
    let mut help = HelpWindow::new();
    let wheel_down = MouseEventKind::ScrollDown;
    let over = mouse(wheel_down, rect.x + 2, rect.y + 5);
    dock::handle_mouse(&mut help, rect, &over);
    assert_eq!(help.scroll(), 3);
    let away = mouse(wheel_down, 10, 5);
    dock::handle_mouse(&mut help, rect, &away);
    assert_eq!(help.scroll(), 3);
}

#[test]
fn a_click_on_the_next_arrow_of_the_tab_row_switches_the_tab() {
    let rect = dock_at(DockSide::Right, SCREEN_130);
    let top = dock::parts(rect).top;
    let name_width = 4_u16;
    let end = top.x + (top.width - (name_width + 4)) / 2 + name_width + 4;
    let mut help = HelpWindow::new();
    let outcome = dock::handle_mouse(&mut help, rect, &click(end - 1, top.y));
    assert_eq!(outcome, None);
    assert_eq!(help.tab, HelpTab::Rules);
}

#[test]
fn a_click_on_close_closes_the_window() {
    let rect = dock_at(DockSide::Right, SCREEN_130);
    let close = dock::close_rect(rect);
    let mut help = HelpWindow::new();
    let outcome = dock::handle_mouse(&mut help, rect, &click(close.x, close.y));
    assert_eq!(outcome, Some(Effect::None));
}

#[test]
fn every_interface_size_docks_at_least_thirty_columns_wide() {
    use crate::layout::{BOARD_MIN_WIDTH, InterfaceSize};

    for size in InterfaceSize::ALL {
        let scale = size.scale();
        assert!(scale.dock.min_width >= 30, "{size:?}");
        let width = BOARD_MIN_WIDTH + scale.dock.min_width;
        let docked = dock::split_for(Rect::new(0, 0, width, 40), DockSide::Right, size)
            .map_or(0, |(rect, _)| rect.width);
        assert_eq!(docked, scale.dock.min_width, "{size:?}");
    }
}

#[test]
fn dock_split_and_button_hit_follow_non_default_interface_size() {
    use crate::layout::InterfaceSize;

    assert_eq!(
        dock::split_for(Rect::new(0, 0, 126, 40), DockSide::Right, InterfaceSize::S),
        None
    );
    assert_eq!(
        dock::split_for(Rect::new(0, 0, 130, 40), DockSide::Right, InterfaceSize::S),
        Some((Rect::new(100, 0, 30, 40), Rect::new(0, 0, 100, 40)))
    );
    assert_eq!(
        dock::split_for(SCREEN_130, DockSide::Right, InterfaceSize::XL),
        None
    );
    assert_eq!(
        dock::split_for(SCREEN_200, DockSide::Right, InterfaceSize::S).map(|(r, _)| r.width),
        Some(52)
    );
    assert_eq!(
        dock::split_for(SCREEN_200, DockSide::Right, InterfaceSize::XL).map(|(r, _)| r.width),
        Some(76)
    );

    let modal = Modal::help();
    let centred_xl = dock_view::centred_frame_for(&modal, SCREEN_130, InterfaceSize::XL)
        .expect("centred frame for help at XL");
    let button = dock::button_rect(centred_xl, DockSide::Centre);
    assert!(dock::button_hit(
        centred_xl,
        DockSide::Centre,
        (button.x, button.y)
    ));
    let docked_xl = dock::split_for(SCREEN_200, DockSide::Right, InterfaceSize::XL)
        .expect("docked at 200")
        .0;
    let docked_button = dock::button_rect(docked_xl, DockSide::Right);
    assert!(dock::button_hit(
        docked_xl,
        DockSide::Right,
        (docked_button.x, docked_button.y)
    ));
}

#[test]
fn docked_tab_switch_through_command_line_keeps_waste_key_game_and_from_help() {
    use crate::settings::WasteKey;

    let rect = dock_at(DockSide::Right, SCREEN_130);
    let mut help = HelpWindow::for_rules(HowToPlay::new(GameFamily::Klondike))
        .with_waste_key(WasteKey::SemiAutomatic);
    press(&mut help, rect, KeyCode::Right);
    assert_eq!(help.rules.rules, GameFamily::Spider);
    assert!(!help.rules.from_help);

    press(&mut help, rect, KeyCode::Tab);
    assert_eq!(help.tab, HelpTab::CommandLine);
    assert_eq!(help.waste_key, WasteKey::SemiAutomatic);

    press(&mut help, rect, KeyCode::BackTab);
    assert_eq!(help.tab, HelpTab::Rules);
    assert_eq!(help.rules.rules, GameFamily::Spider);
    assert!(!help.rules.from_help);
    assert_eq!(help.waste_key, WasteKey::SemiAutomatic);
    assert_eq!(help.rules.waste_key, WasteKey::SemiAutomatic);
}
