use std::time::Instant;

use super::help::Row;
use super::*;
use crate::action::{BoardCommand, BoardInput, HelpGroup, Nav, Screen};
use crate::app::SearchProgress;
use crate::dialog::DialogRequest;
use crate::i18n::t;
use crate::input::{KEY_TABLE, KeySpec};
use crate::layout::InterfaceSize;
use crate::settings::{Settings, WasteKey};
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEventKind};

fn key() -> KeyEvent {
    KeyEvent::new(KeyCode::Null, KeyModifiers::NONE)
}

fn screen() -> Rect {
    Rect::new(0, 0, 100, 30)
}

fn click(column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

fn click_button(modal: &mut Modal, index: usize) -> Option<Effect> {
    let board = BoardScreen::new();
    let now = Instant::now();
    let rect = geometry(screen(), modal, &board, now).buttons[index];
    handle_mouse(modal, screen(), &board, now, &click(rect.x, rect.y))
}

#[test]
fn simple_modals_close_on_select_and_back() {
    for action in [Action::Nav(Nav::Select), Action::Nav(Nav::Back)] {
        let mut modal = Modal::help();
        assert_eq!(handle(&mut modal, &key(), Some(action)), Some(Effect::None));
    }
    let mut modal = Modal::help();
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Board(BoardCommand::Hint))),
        None
    );
    assert_eq!(handle(&mut modal, &key(), None), None);
}

#[test]
fn pause_closes_on_its_own_key_only() {
    let mut modal = Modal::pause(true);
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Board(BoardCommand::Hint))),
        None
    );
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Board(BoardCommand::Pause))),
        Some(Effect::None)
    );
}

#[test]
fn confirm_defaults_to_no_and_runs_the_effect_only_on_yes() {
    let mut modal = Modal::confirm("common.dialog.win_body", Effect::Quit);
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Nav(Nav::Select))),
        Some(Effect::None)
    );

    let mut modal = Modal::confirm("common.dialog.win_body", Effect::Quit);
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Nav(Nav::Left))),
        None
    );
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Nav(Nav::Select))),
        Some(Effect::Quit)
    );
}

#[test]
fn confirm_back_cancels() {
    let mut modal = Modal::confirm("common.dialog.win_body", Effect::Quit);
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Nav(Nav::Back))),
        Some(Effect::None)
    );
}

#[test]
fn win_buttons_move_focus_and_lead_to_their_screens() {
    let mut modal = Modal::win();
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Nav(Nav::Right))),
        None
    );
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Nav(Nav::Select))),
        Some(Effect::SameSeed)
    );

    let mut modal = Modal::win();
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Nav(Nav::Left))),
        None
    );
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Nav(Nav::Select))),
        Some(Effect::Goto(Screen::MainMenu))
    );

    let mut modal = Modal::win();
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Nav(Nav::Select))),
        Some(Effect::Goto(Screen::GameSelect))
    );
    let mut modal = Modal::win();
    assert_eq!(
        handle(&mut modal, &key(), Some(Action::Nav(Nav::Back))),
        Some(Effect::None)
    );
}

#[test]
fn clicks_press_the_button_under_them() {
    let mut confirm = Modal::confirm("common.dialog.win_body", Effect::Quit);
    assert_eq!(click_button(&mut confirm, 0), Some(Effect::Quit));
    let mut confirm = Modal::confirm("common.dialog.win_body", Effect::Quit);
    assert_eq!(click_button(&mut confirm, 1), Some(Effect::None));

    let mut win = Modal::win();
    assert_eq!(
        click_button(&mut win, 0),
        Some(Effect::Goto(Screen::GameSelect))
    );
    let mut win = Modal::win();
    assert_eq!(click_button(&mut win, 1), Some(Effect::SameSeed));
    let mut win = Modal::win();
    assert_eq!(
        click_button(&mut win, 2),
        Some(Effect::Goto(Screen::MainMenu))
    );

    let mut pause = Modal::pause(true);
    assert_eq!(click_button(&mut pause, 0), Some(Effect::None));
    assert_eq!(
        click_button(&mut pause, 1),
        Some(Effect::Open(DialogRequest::confirm(
            "board.confirm.restart",
            Effect::Restart
        )))
    );
    let mut pause_no_undo = Modal::pause(false);
    assert_eq!(
        click_button(&mut pause_no_undo, 1),
        Some(Effect::Open(DialogRequest::confirm(
            "board.confirm.restart_no_undo",
            Effect::Restart
        )))
    );
    let mut help = Modal::help();
    assert_eq!(click_button(&mut help, 0), Some(Effect::None));
}

#[test]
fn clicks_outside_the_buttons_keep_the_modal_open() {
    let board = BoardScreen::new();
    let mut modal = Modal::confirm("common.dialog.win_body", Effect::Quit);
    let now = Instant::now();
    assert_eq!(
        handle_mouse(&mut modal, screen(), &board, now, &click(0, 0)),
        None
    );
    let moved = MouseEvent {
        kind: MouseEventKind::Moved,
        column: 50,
        row: 15,
        modifiers: KeyModifiers::NONE,
    };
    assert_eq!(
        handle_mouse(&mut modal, screen(), &board, now, &moved),
        None
    );
}

#[test]
fn help_sections_list_every_binding_of_the_key_table_once() {
    let screens = [
        Screen::MainMenu,
        Screen::GameSelect,
        Screen::Board,
        Screen::Settings,
        Screen::Stats,
        Screen::Achievements,
    ];
    for screen in screens {
        let rows: Vec<(String, Row)> = help::sections_for(screen, WasteKey::Automatic)
            .into_iter()
            .flat_map(|section| {
                let title = section.title;
                section
                    .rows
                    .into_iter()
                    .map(move |row| (title.clone(), row))
            })
            .collect();
        for binding in KEY_TABLE.iter() {
            let group_title = t(binding.group.title_key()).into_owned();
            let keys = binding
                .keys
                .iter()
                .map(KeySpec::display)
                .collect::<Vec<_>>()
                .join(" / ");
            let label = t(binding.action.label_key()).into_owned();
            let matching = rows
                .iter()
                .filter(|(title, row)| {
                    *title == group_title && row.keys == keys && row.text == label
                })
                .count();
            let expected = usize::from(binding.scope.matches(screen));
            assert_eq!(matching, expected, "{screen:?}: {keys} {label}");
        }
    }
}

#[test]
fn help_topics_follow_the_help_groups_then_the_game_menu_and_the_mouse() {
    let titles: Vec<String> = help::sections()
        .into_iter()
        .map(|section| section.title)
        .collect();
    let mut expected: Vec<String> = HelpGroup::ALL
        .iter()
        .filter(|group| {
            KEY_TABLE
                .iter()
                .any(|b| b.group == **group && b.scope.matches(Screen::Board))
        })
        .map(|group| t(group.title_key()).into_owned())
        .collect();
    expected.push(t("help.group.mouse").into_owned());
    expected.push(t("help.group.win").into_owned());
    assert_eq!(titles, expected);

    let select_titles: Vec<String> = help::sections_for(Screen::GameSelect, WasteKey::Automatic)
        .into_iter()
        .map(|section| section.title)
        .collect();
    assert!(select_titles.contains(&t("help.group.game_menu").into_owned()));
}

#[test]
fn clicking_close_at_non_default_scale_hits_scaled_button_across_every_overlay() {
    use crate::layout::InterfaceSize;
    use crate::settings::Settings;
    use crate::widgets::moves::MoveEntry;

    let area = Rect::new(0, 0, 130, 40);
    let board = BoardScreen::new();
    let now = Instant::now();
    let entry = MoveEntry {
        action: BoardInput::Command(BoardCommand::Undo),
        label: "Undo".to_owned(),
        key: "u".to_owned(),
        active: true,
        reason: None,
    };
    let settings = Settings {
        aura: crate::settings::AuraMode::Full,
        target_marks: true,
        guide_panel: true,
        moves_panel: true,
        auto_finish: true,
        quick_move: true,
        ..Settings::default()
    };

    for step in [InterfaceSize::S, InterfaceSize::XL] {
        let mut modals = vec![
            Modal::confirm("common.dialog.win_body", Effect::Quit),
            Modal::help(),
            Modal::Help(HelpWindow::for_rules(HowToPlay::new(GameFamily::Klondike))),
            Modal::Help(HelpWindow::for_command_line()),
            Modal::Guide(GuideWindow::new(40)),
            Modal::Moves(MovesWindow::new(vec![entry.clone()])),
            Modal::Quick(QuickOptions::new(&settings, true)),
        ];
        for modal in &mut modals {
            let geom = geometry_for(area, modal, &board, now, step);
            let close = geom.buttons.last().copied().unwrap_or_default();
            assert_ne!(close.width, 0, "missing button for {step:?}");
            let outcome =
                handle_mouse_for(modal, area, &board, now, &click(close.x, close.y), step);
            assert_eq!(outcome, Some(Effect::None), "close failed for {step:?}");
        }
    }

    let help_narrow = Rect::new(0, 0, 84, 30);
    let xl_geo = geometry_for(help_narrow, &Modal::help(), &board, now, InterfaceSize::XL);
    assert!(xl_geo.frame.width <= help_narrow.width);
}

#[test]
fn mouse_tab_switch_through_command_line_keeps_waste_key() {
    use crate::settings::WasteKey;

    let area = screen();
    let board = BoardScreen::new();
    let now = Instant::now();
    for mode in [WasteKey::Off, WasteKey::SemiAutomatic] {
        let mut modal = Modal::Help(HelpWindow::new().with_waste_key(mode));
        let body = geometry(area, &modal, &board, now).body;
        let placed = tabs::top_tabs(tabs::top_row(body));
        let cli = placed.rect(HelpTab::CommandLine);
        let keys = placed.rect(HelpTab::Keys);
        let rules = placed.rect(HelpTab::Rules);

        assert_eq!(
            handle_mouse(&mut modal, area, &board, now, &click(cli.x, cli.y)),
            None
        );
        assert_eq!(
            handle_mouse(&mut modal, area, &board, now, &click(keys.x, keys.y)),
            None
        );
        let Modal::Help(ref state) = modal else {
            panic!("expected help modal");
        };
        assert_eq!(state.waste_key, mode);
        assert_eq!(state.keys.waste_key, mode);
        assert_eq!(state.rules.waste_key, mode);

        assert_eq!(
            handle_mouse(&mut modal, area, &board, now, &click(cli.x, cli.y)),
            None
        );
        assert_eq!(
            handle_mouse(&mut modal, area, &board, now, &click(rules.x, rules.y)),
            None
        );
        let Modal::Help(ref state) = modal else {
            panic!("expected help modal");
        };
        assert_eq!(state.waste_key, mode);
        assert_eq!(state.rules.waste_key, mode);
    }
}

#[test]
fn every_help_tab_and_rules_row_kind_is_handled_exhaustively() {
    use super::dock::dock_view;
    use super::how_to_play::content::Kind;
    use std::collections::HashSet;

    let mut seen = HashSet::new();
    let mut cursor = HelpTab::Keys;
    for tab in HelpTab::ALL {
        match tab {
            HelpTab::Keys => assert!(!tab.has_sub_tabs()),
            HelpTab::Rules => assert!(tab.has_sub_tabs()),
            HelpTab::CommandLine => assert!(!tab.has_sub_tabs()),
        }
        assert_ne!(t(tab.label_key()), tab.label_key());
        let placed = tabs::top_tabs(tabs::top_row(Rect::new(0, 0, 80, 24)));
        assert_ne!(placed.rect(tab).width, 0);
        let window = HelpWindow {
            tab,
            ..HelpWindow::new()
        };
        assert_ne!(t(window.title_key()), window.title_key());
        assert_eq!(window.sub_tab_label_key().is_some(), tab.has_sub_tabs());
        assert!(!dock_view::body(&window, 40).is_empty());
        assert_eq!(cursor.next().previous(), cursor);
        assert!(seen.insert(cursor.label_key()));
        cursor = cursor.next();
    }
    assert_eq!(cursor, HelpTab::Keys);
    assert_eq!(seen.len(), HelpTab::ALL.len());
    assert_eq!(HelpTab::from_nav(Nav::Help), Some(HelpTab::Keys));
    assert_eq!(HelpTab::from_nav(Nav::Rules), Some(HelpTab::Rules));

    let rules_rows = dock_view::body(
        &HelpWindow::for_rules(HowToPlay::new(GameFamily::Klondike)),
        30,
    );
    let mut kinds = [false; 3];
    for row in rules_rows {
        match row.kind {
            Kind::Heading => kinds[0] = true,
            Kind::Body => kinds[1] = true,
            Kind::Key => kinds[2] = true,
        }
    }
    assert_eq!(kinds, [true, true, true]);
}

fn text_dialogs() -> Vec<TextDialog> {
    let settings = Settings::default();
    vec![
        TextDialog::pause(true),
        TextDialog::pause(false),
        TextDialog::confirm("board.confirm.quit", Effect::Quit),
        TextDialog::confirm_or("board.confirm.restart", Effect::Restart, Effect::None),
        TextDialog::GraphicsCheck(GraphicsCheck::new(&settings, false, Effect::None)),
        TextDialog::alert("common.error.storage"),
        TextDialog::Search(SearchProgress {
            variant: oxysol_core::Variant::Klondike(oxysol_core::DrawCount::One),
            tried: 1,
            cap: 40,
            capped: true,
            can_play_unproven: false,
            focus: 1,
            frame: 0,
            seconds: None,
        }),
        TextDialog::no_moves(true),
        TextDialog::no_moves(false),
        TextDialog::no_win(true),
        TextDialog::no_win(false),
    ]
}

const TEXT_DIALOG_KINDS: usize = 7;

/// The name of a text dialog, one arm per variant: a new kind fails to compile here and in the
/// product code that sizes, draws, focuses and presses every kind.
fn kind_of(dialog: &TextDialog) -> &'static str {
    match dialog {
        TextDialog::Pause { .. } => "pause",
        TextDialog::Confirm { .. } => "confirm",
        TextDialog::GraphicsCheck(_) => "graphics_check",
        TextDialog::Alert { .. } => "alert",
        TextDialog::Search(_) => "search",
        TextDialog::NoMoves { .. } => "no_moves",
        TextDialog::NoWin { .. } => "no_win",
    }
}

#[test]
fn every_text_dialog_kind_is_walked() {
    let kinds: std::collections::HashSet<&str> = text_dialogs().iter().map(kind_of).collect();
    assert_eq!(kinds.len(), TEXT_DIALOG_KINDS);
}

#[test]
fn the_focus_of_a_text_dialog_is_the_button_it_marks() {
    for dialog in text_dialogs() {
        let buttons = dialog.text().buttons;
        let marked = buttons
            .iter()
            .position(|button| button.focused)
            .expect("a text dialog marks one button");
        assert_eq!(dialog.focus_index(), marked, "{dialog:?}");
    }
}

#[test]
fn every_text_dialog_is_sized_from_its_own_text_and_answers_enter_and_esc() {
    let area = screen();
    for mut dialog in text_dialogs() {
        let geometry = dialog.geometry_for(area, InterfaceSize::default());
        assert_eq!(
            geometry,
            dialog.text().geometry_for(area, InterfaceSize::default()),
            "{dialog:?}"
        );
        assert!(
            geometry.frame.width > 0 && geometry.frame.height > 0,
            "{dialog:?}"
        );
        assert!(
            geometry.frame.right() <= area.right() && geometry.frame.bottom() <= area.bottom(),
            "{dialog:?} does not fit the screen"
        );
        assert_eq!(
            geometry.buttons.len(),
            dialog.text().buttons.len(),
            "{dialog:?}"
        );
        assert!(
            dialog.handle(Some(Nav::Select)).is_some(),
            "{dialog:?} does not answer Enter"
        );
        assert!(
            dialog.handle(Some(Nav::Back)).is_some(),
            "{dialog:?} does not close on Esc"
        );
    }
}
