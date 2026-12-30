use super::*;
use crate::settings::DockSide;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR, both_panels};
use crate::widgets::overlay::TextDialog;
use ratatui::crossterm::event::{KeyCode, MouseEvent, MouseEventKind};

fn harness(width: u16, height: u16) -> Harness {
    Harness::with(
        MemoryStorage {
            settings: Some(both_panels()),
            ..MemoryStorage::default()
        },
        TRUE_COLOR,
        width,
        height,
    )
}

fn pick_up_a_card(h: &mut Harness) -> bool {
    for _ in 0..4 {
        for key in [
            KeyCode::Down,
            KeyCode::Right,
            KeyCode::Right,
            KeyCode::Down,
            KeyCode::Right,
        ] {
            h.press(key);
            h.press(KeyCode::Enter);
            if h.app.board().carrying() {
                return true;
            }
        }
    }
    false
}

fn column_of(h: &mut Harness, needle: &str) -> Option<u16> {
    h.find(needle).map(|(column, _)| column)
}

#[test]
fn the_help_window_docks_at_the_right_at_130_by_40() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    let column = column_of(&mut h, "Dock: right");
    assert!(column.is_some_and(|column| column >= 100), "{column:?}");
    assert!(h.app.board().clock_running());
}

#[test]
fn the_help_window_docks_at_the_left_at_200_by_60() {
    let mut h = harness(200, 60);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    h.type_char('d');
    let column = column_of(&mut h, "Dock: left");
    assert!(column.is_some_and(|column| column < 60), "{column:?}");
    assert_eq!(h.app.settings().help_dock, DockSide::Left);
}

#[test]
fn a_narrow_screen_keeps_the_window_centred_with_a_note() {
    let mut h = harness(100, 30);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    let text = h.text();
    assert!(text.contains("Docking needs 130 columns"), "{text}");
    assert!(column_of(&mut h, "Dock: center").is_some());
    assert!(!text.contains("Dock: right"), "{text}");
}

#[test]
fn pressing_d_below_the_width_names_the_remembered_side_each_time_in_every_locale() {
    for locale in crate::i18n::Locale::offered() {
        let mut storage = MemoryStorage::new();
        storage.settings = Some(Settings {
            locale,
            help_dock: DockSide::Centre,
            ..Settings::default()
        });
        let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
        h.start_first_game();
        h.type_char('?');
        let note = |side: DockSide| {
            crate::i18n::tf(
                "help.dock.too_narrow",
                &[
                    ("side", &crate::i18n::t(side.label_key())),
                    ("width", "130"),
                ],
            )
        };
        h.type_char('d');
        assert_eq!(h.app.settings().help_dock, DockSide::Right);
        assert!(
            h.text().contains(&note(DockSide::Right)),
            "{} after the first d",
            locale.id()
        );
        h.type_char('d');
        assert_eq!(h.app.settings().help_dock, DockSide::Left);
        let text = h.text();
        assert!(
            text.contains(&note(DockSide::Left)),
            "{} after the second d",
            locale.id()
        );
        assert!(
            !text.contains(&note(DockSide::Right)),
            "{} after the second d",
            locale.id()
        );
        h.type_char('d');
        assert_eq!(h.app.settings().help_dock, DockSide::Centre);
        assert!(
            !h.text().contains(&note(DockSide::Left)),
            "{} after the third d",
            locale.id()
        );
    }
    crate::i18n::set_locale(crate::i18n::Locale::EnUs);
}

#[test]
fn clicking_the_drawn_dock_label_on_a_narrow_screen_only_says_why_it_cannot_dock() {
    let label = crate::widgets::overlay::dock::placement_button(DockSide::Centre).unavailable();
    let last = crate::text::columns_of(&label) - 1;
    for side in [DockSide::Centre, DockSide::Left, DockSide::Right] {
        for offset in [0, last] {
            let mut storage = MemoryStorage::new();
            storage.settings = Some(Settings {
                help_dock: side,
                ..Settings::default()
            });
            let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
            h.start_first_game();
            h.type_char('?');
            assert_eq!(h.text().contains("Docking needs"), side != DockSide::Centre);
            let (column, row) = h.find(&label).expect("drawn centre dock button");
            h.click(column + offset, row);
            assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
            assert!(h.text().contains("Docking needs 130 columns."), "{side:?}");
            assert_eq!(h.app.settings().help_dock, side);
            let saved = h.storage.borrow().settings.as_ref().map(|s| s.help_dock);
            assert_eq!(saved, Some(side));
        }
    }
}

#[test]
fn the_frame_beside_the_unavailable_dock_label_is_no_mouse_target() {
    let label = crate::widgets::overlay::dock::placement_button(DockSide::Centre).unavailable();
    let mut h = harness(100, 30);
    h.start_first_game();
    h.type_char('?');
    let (column, row) = h.find(&label).expect("drawn centre dock button");
    for beside in [column - 1, column + crate::text::columns_of(&label)] {
        h.click(beside, row);
        assert!(!h.text().contains("Docking needs"), "column {beside}");
    }
}

#[test]
fn the_chosen_side_is_remembered_in_the_settings() {
    let mut storage = MemoryStorage::new();
    storage.settings = Some(Settings {
        help_dock: DockSide::Left,
        ..Settings::default()
    });
    let mut h = Harness::with(storage, TRUE_COLOR, 130, 40);
    h.start_first_game();
    h.type_char('?');
    assert!(column_of(&mut h, "Dock: left").is_some_and(|column| column < 30));
    let saved = h.storage.borrow().settings.as_ref().map(|s| s.help_dock);
    assert_eq!(saved, Some(DockSide::Left));
}

#[test]
fn a_failed_save_alerts_at_once_behind_docked_help_without_the_focus() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    assert!(h.app.board().clock_running());
    h.storage.borrow_mut().failing = true;
    h.type_char('s');
    assert!(
        matches!(
            h.app.modal(),
            Some(Modal::Text(TextDialog::Alert {
                message: "common.error.storage"
            }))
        ),
        "{}",
        h.text()
    );
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none(), "{}", h.text());
}

#[test]
fn an_alert_behind_focused_docked_help_waits_until_the_board_gets_the_keys_back() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    h.press(KeyCode::F(6));
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    assert!(!h.app.board().clock_running());
    h.storage.borrow_mut().failing = true;
    h.type_char('d');
    assert!(
        matches!(h.app.modal(), Some(Modal::Help(_))),
        "{}",
        h.text()
    );
    h.press(KeyCode::F(6));
    assert!(
        matches!(
            h.app.modal(),
            Some(Modal::Text(TextDialog::Alert {
                message: "common.error.storage"
            }))
        ),
        "{}",
        h.text()
    );
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none(), "{}", h.text());
    assert!(h.app.board().clock_running(), "{}", h.text());
}

#[test]
fn the_board_keeps_the_keys_while_the_docked_window_is_open() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    assert!(h.app.modal().is_some());
    assert!(h.app.board().clock_running());
    h.press(KeyCode::F(6));
    assert!(!h.app.board().clock_running());
    h.press(KeyCode::F(6));
    assert!(h.app.board().clock_running());
    assert!(h.app.modal().is_some());
}

#[test]
fn f6_focuses_the_docked_window_and_tab_then_steps_its_tabs() {
    use crate::widgets::overlay::HelpTab;

    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    h.press(KeyCode::F(6));
    h.press(KeyCode::Tab);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Help(state)) if state.tab == HelpTab::Rules
    ));
    h.press(KeyCode::F(6));
    h.press(KeyCode::Tab);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Help(state)) if state.tab == HelpTab::Rules
    ));
}

#[test]
fn question_mark_closes_a_docked_window_the_board_has_the_keys_of() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    h.type_char('?');
    assert!(h.app.modal().is_none());
}

#[test]
fn a_click_on_the_placement_button_cycles_the_side_and_keeps_the_window_open() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    let label = crate::widgets::overlay::dock::placement_button(DockSide::Centre).label();
    let (column, row) = h.find(&label).unwrap_or((0, 0));
    h.click(column + 2, row);
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    assert_eq!(h.app.settings().help_dock, DockSide::Right);
}

#[test]
fn a_click_inside_the_docked_window_gives_it_the_focus() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    h.click(115, 20);
    assert!(!h.app.board().clock_running());
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
}

#[test]
fn the_wheel_outside_the_docked_window_does_not_reach_it() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::ScrollDown,
        column: 10,
        row: 10,
        modifiers: ratatui::crossterm::event::KeyModifiers::NONE,
    }));
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    assert!(h.app.board().clock_running());
}

#[test]
fn esc_closes_a_docked_help_window_before_the_board_when_nothing_is_picked() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::Board);
}

#[test]
fn esc_puts_a_picked_card_back_and_keeps_the_docked_help_window_open() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    assert!(pick_up_a_card(&mut h));
    h.press(KeyCode::Esc);
    assert!(!h.app.board().carrying());
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    assert_eq!(h.app.screen(), Screen::Board);
}

#[test]
fn esc_without_a_docked_help_window_still_leaves_the_board_for_the_menu() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn docked_switching_tabs_keeps_scroll_of_keys_and_rules() {
    let mut h = harness(130, 40);
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    h.press(KeyCode::F(6));
    assert!(h.text().contains("Navigation"));
    for _ in 0..3 {
        h.press(KeyCode::Down);
    }
    assert!(!h.text().contains("Navigation"));

    h.press(KeyCode::Tab);
    assert!(h.text().contains("Goal"));
    for _ in 0..2 {
        h.press(KeyCode::Down);
    }
    assert!(!h.text().contains("Goal"));

    h.press(KeyCode::BackTab);
    assert!(!h.text().contains("Navigation"));

    h.press(KeyCode::Tab);
    assert!(!h.text().contains("Goal"));
}

fn text_row(line: &str, x: u16, width: u16) -> String {
    line.chars()
        .skip(usize::from(x))
        .take(usize::from(width))
        .collect::<String>()
        .trim()
        .to_owned()
}

fn starts_with_words(row: &str, start: &str) -> bool {
    let mut rest = row;
    for word in start.split_whitespace().take(3) {
        let Some(at) = rest.find(word) else {
            return false;
        };
        rest = &rest[at + word.len()..];
    }
    true
}

fn docked_rect(h: &Harness, width: u16, height: u16) -> ratatui::layout::Rect {
    crate::widgets::overlay::dock::split_for(
        ratatui::layout::Rect::new(0, 0, width, height),
        h.app.settings().help_dock,
        h.app.settings().interface_size,
    )
    .expect("docked at this size")
    .0
}

fn first_docked_row(h: &mut Harness, width: u16, height: u16) -> String {
    let rect = docked_rect(h, width, height);
    let lines = h.lines();
    text_row(
        &lines[3],
        rect.x + 2,
        crate::widgets::overlay::dock::text_width(rect),
    )
}

/// The text without its spaces, which depend on the wrapping.
fn plain(text: &str) -> String {
    text.split_whitespace().collect()
}

/// The visible rows of the docked text without their spaces.
fn docked_page(h: &mut Harness, width: u16, height: u16) -> Vec<String> {
    use crate::widgets::overlay::dock;

    let rect = docked_rect(h, width, height);
    let text = dock::parts(rect).text;
    let lines = h.lines();
    (text.y..text.bottom())
        .map(|row| text_row(&lines[usize::from(row)], rect.x + 2, dock::text_width(rect)))
        .map(|row| plain(&row))
        .collect()
}

fn first_centred_rules_row(h: &mut Harness, width: u16, height: u16) -> String {
    let area = ratatui::layout::Rect::new(0, 0, width, height);
    let modal = h.app.modal().expect("help open");
    let frame = crate::widgets::overlay::dock::dock_view::centred_frame_for(
        modal,
        area,
        h.app.settings().interface_size,
    )
    .expect("centred frame");
    let lines = h.lines();
    text_row(
        &lines[usize::from(frame.y + 3)],
        frame.x + 2,
        frame.width - 4,
    )
}

fn tab_scroll(h: &Harness, tab: crate::widgets::overlay::HelpTab) -> u16 {
    if let Some(Modal::Help(state)) = h.app.modal() {
        match tab {
            crate::widgets::overlay::HelpTab::Keys => state.keys.scroll,
            crate::widgets::overlay::HelpTab::Rules => state.rules.scroll,
            crate::widgets::overlay::HelpTab::CommandLine => state.command_line.scroll,
        }
    } else {
        0
    }
}

fn open_docked(h: &mut Harness) {
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    h.press(KeyCode::F(6));
}

fn press_down(h: &mut Harness, count: usize) {
    for _ in 0..count {
        h.press(KeyCode::Down);
    }
}

fn first_two_docked_rows(h: &mut Harness, width: u16, height: u16) -> String {
    let rect = docked_rect(h, width, height);
    let lines = h.lines();
    let text_width = crate::widgets::overlay::dock::text_width(rect);
    let first = text_row(&lines[3], rect.x + 2, text_width);
    let second = text_row(&lines[4], rect.x + 2, text_width);
    format!("{first} {second}")
}

#[test]
fn docked_rules_keeps_its_place_over_resizes_in_two_locales() {
    use crate::widgets::overlay::HelpTab;

    for locale in [crate::i18n::Locale::EnUs, crate::i18n::Locale::UkUa] {
        let mut storage = MemoryStorage::new();
        storage.settings = Some(Settings {
            locale,
            help_dock: DockSide::Right,
            ..Settings::default()
        });
        let mut h = Harness::with(storage, TRUE_COLOR, 160, 50);
        open_docked(&mut h);
        h.press(KeyCode::Tab);
        press_down(&mut h, 6);
        let before = first_docked_row(&mut h, 160, 50);
        let offset = tab_scroll(&h, HelpTab::Rules);
        h.resize(130, 40);
        let at130 = first_two_docked_rows(&mut h, 130, 40);
        assert!(
            starts_with_words(&at130, &before),
            "{}: at 160x50 first row {before:?}, at 130x40 first rows {at130:?}",
            locale.id()
        );
        h.resize(100, 30);
        let at100 = first_centred_rules_row(&mut h, 100, 30);
        assert!(
            starts_with_words(&at100, &before),
            "{}: at 160x50 first row {before:?}, centred at 100x30 first row {at100:?}",
            locale.id()
        );
        h.resize(130, 40);
        h.resize(160, 50);
        assert_eq!(tab_scroll(&h, HelpTab::Rules), offset, "{}", locale.id());
        assert_eq!(first_docked_row(&mut h, 160, 50), before, "{}", locale.id());
    }
    crate::i18n::set_locale(crate::i18n::Locale::EnUs);
}

#[test]
fn docked_command_line_keeps_its_place_over_a_resize() {
    use crate::widgets::overlay::HelpTab;

    let mut h = harness(160, 50);
    open_docked(&mut h);
    h.press(KeyCode::Tab);
    h.press(KeyCode::Tab);
    press_down(&mut h, 14);
    let before = first_docked_row(&mut h, 160, 50);
    let offset = tab_scroll(&h, HelpTab::CommandLine);
    h.resize(130, 40);
    let at130 = first_docked_row(&mut h, 130, 40);
    let first_word = before.split_whitespace().next().unwrap_or_default();
    assert!(
        at130.starts_with(first_word),
        "at 160x50 first row {before:?}, at 130x40 first row {at130:?}"
    );
    h.resize(160, 50);
    assert_eq!(tab_scroll(&h, HelpTab::CommandLine), offset);
    assert_eq!(first_docked_row(&mut h, 160, 50), before);
}

#[test]
fn docked_keys_keeps_its_place_over_a_resize() {
    use crate::widgets::overlay::HelpTab;

    let mut h = harness(160, 50);
    open_docked(&mut h);
    press_down(&mut h, 25);
    let before = first_docked_row(&mut h, 160, 50);
    let offset = tab_scroll(&h, HelpTab::Keys);
    h.resize(130, 40);
    let at130 = first_docked_row(&mut h, 130, 40);
    assert!(
        starts_with_words(&at130, &before),
        "at 160x50 first row {before:?}, at 130x40 first row {at130:?}"
    );
    h.resize(160, 50);
    assert_eq!(tab_scroll(&h, HelpTab::Keys), offset);
    assert_eq!(first_docked_row(&mut h, 160, 50), before);
}

#[test]
fn docked_rules_keeps_its_place_through_centred_and_back() {
    use crate::widgets::overlay::HelpTab;

    let mut h = harness(160, 50);
    open_docked(&mut h);
    h.press(KeyCode::Tab);
    press_down(&mut h, 6);
    let before = first_docked_row(&mut h, 160, 50);
    let offset = tab_scroll(&h, HelpTab::Rules);
    h.type_char('d');
    h.type_char('d');
    let centred = first_centred_rules_row(&mut h, 160, 50);
    assert!(
        starts_with_words(&centred, &before),
        "docked first row {before:?}, centred first row {centred:?}"
    );
    h.type_char('d');
    assert_eq!(tab_scroll(&h, HelpTab::Rules), offset);
    assert_eq!(first_docked_row(&mut h, 160, 50), before);
}

#[test]
fn docked_rules_stays_at_the_start_and_the_end_over_a_resize() {
    use crate::widgets::overlay::HelpTab;

    let mut h = harness(160, 50);
    open_docked(&mut h);
    h.press(KeyCode::Tab);
    let top = first_docked_row(&mut h, 160, 50);
    h.resize(130, 40);
    assert_eq!(tab_scroll(&h, HelpTab::Rules), 0);
    assert_eq!(first_docked_row(&mut h, 130, 40), top);
    h.resize(160, 50);
    h.press(KeyCode::End);
    let end_top = first_docked_row(&mut h, 160, 50);
    let end_offset = tab_scroll(&h, HelpTab::Rules);
    h.resize(130, 40);
    let rect = docked_rect(&h, 130, 40);
    if let Some(Modal::Help(state)) = h.app.modal() {
        assert!(
            tab_scroll(&h, HelpTab::Rules)
                <= crate::widgets::overlay::dock::max_scroll(state, rect)
        );
    }
    let page = docked_page(&mut h, 130, 40);
    let kept = page.concat().find(&plain(&end_top));
    assert!(
        kept.is_some_and(|at| at < page[0].len()),
        "{end_top}: {page:?}"
    );
    h.resize(160, 50);
    assert_eq!(tab_scroll(&h, HelpTab::Rules), end_offset);
}

/// A game beside Help docked at the left, and the column of the border between them.
fn game_beside_help_on_the_left(width: u16) -> (Harness, usize) {
    let mut storage = MemoryStorage::new();
    storage.settings = Some(Settings {
        help_dock: DockSide::Left,
        ..both_panels()
    });
    let mut h = Harness::with(storage, TRUE_COLOR, width, 40);
    h.start_first_game();
    h.type_char('?');
    let corner = h.lines()[0].chars().position(|symbol| symbol == '╗');
    (h, corner.expect("the corner of the docked window"))
}

#[test]
fn the_rows_of_the_board_keep_a_free_cell_beside_help_docked_at_the_left() {
    for width in [130, 160, 200] {
        let (mut h, border) = game_beside_help_on_the_left(width);

        let lines = h.lines();

        let [.., now, possible] = lines.as_slice() else {
            panic!("the two rows under the board");
        };
        for row in [now, possible] {
            let beside: String = row.chars().skip(border + 1).take(2).collect();
            assert!(beside.starts_with(' ') && !beside.ends_with(' '), "{row}");
        }
        let header: Vec<char> = lines[0].chars().collect();
        assert_eq!(header[border + 1], ' ', "{}", lines[0]);
    }
}

#[test]
fn a_click_on_the_first_button_beside_help_docked_at_the_left_runs_it() {
    let (mut h, border) = game_beside_help_on_the_left(160);
    let row = u16::try_from(h.lines().len() - 1).expect("row");
    let line = h.lines().pop().expect("the Do: row");
    let start = line.chars().skip(border).position(|symbol| symbol == 's');
    let column = u16::try_from(border + start.expect("the stock button")).expect("column");
    let before = h.app.board().session().map(|session| session.moves_made());

    h.click(column, row);

    let after = h.app.board().session().map(|session| session.moves_made());
    assert_eq!(before, Some(0), "{line}");
    assert_eq!(after, Some(1), "{line}");
}
