use super::quit::NO;
use super::*;
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::i18n::{Locale, set_locale, t};
use crate::input::Input;
use crate::settings::{GlyphMode, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::widgets::overlay::TextDialog;
use oxysol_core::Session;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn ctrl_c(h: &mut Harness) {
    h.send(Input::Key(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL,
    )));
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
            h.lines();
            h.press(key);
            h.lines();
            h.press(KeyCode::Enter);
            if h.app.board().carrying() {
                return true;
            }
        }
    }
    false
}

fn quit_question(h: &mut Harness) -> bool {
    h.app.overlays.quit_asked.is_some() && h.text().contains("Quit oXySol?")
}

#[test]
fn ctrl_c_asks_before_it_quits_on_the_board() {
    let mut h = Harness::new();
    h.start_first_game();
    ctrl_c(&mut h);
    assert!(!h.app.should_quit());
    assert!(quit_question(&mut h));
    assert_eq!(h.app.screen(), Screen::Board);
}

#[test]
fn ctrl_c_asks_on_the_main_menu_and_in_the_settings() {
    let mut h = Harness::new();
    ctrl_c(&mut h);
    assert!(!h.app.should_quit());
    assert!(quit_question(&mut h));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    h.open_menu_entry("settings");
    ctrl_c(&mut h);
    assert!(!h.app.should_quit());
    assert!(quit_question(&mut h));
    assert_eq!(h.app.screen(), Screen::Settings);
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::Settings);
    assert!(h.app.modal().is_none());
}

#[test]
fn the_quit_question_opens_over_an_open_window_and_esc_brings_it_back() {
    let mut h = Harness::new();
    h.start_first_game();
    h.type_char('?');
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    ctrl_c(&mut h);
    assert!(!h.app.should_quit());
    assert!(quit_question(&mut h));
    h.press(KeyCode::Esc);
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    assert!(!h.app.should_quit());
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::Board);
}

#[test]
fn ctrl_c_asks_while_a_seed_is_typed() {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h.type_char('7');
    assert!(h.text().contains("7_"));
    ctrl_c(&mut h);
    assert!(!h.app.should_quit());
    assert!(quit_question(&mut h));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert!(h.text().contains("7_"));
}

#[test]
fn the_second_ctrl_c_quits() {
    let mut h = Harness::new();
    h.start_first_game();
    ctrl_c(&mut h);
    assert!(!h.app.should_quit());
    ctrl_c(&mut h);
    assert!(h.app.should_quit());
}

#[test]
fn ctrl_c_quits_from_the_quit_question_that_q_opened() {
    let mut h = Harness::new();
    h.start_first_game();
    h.type_char('q');
    assert!(quit_question(&mut h));
    ctrl_c(&mut h);
    assert!(h.app.should_quit());
}

#[test]
fn ctrl_c_over_a_docked_help_window_leaves_its_side_and_focus_alone() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 130, 40);
    h.start_first_game();
    h.lines();
    h.type_char('?');
    h.type_char('d');
    h.press(KeyCode::F(6));
    assert!(h.text().contains("Dock: right"));
    assert!(h.app.modal_takes_keys());
    let before = h.app.modal().cloned();
    let side = h.app.settings().help_dock;
    ctrl_c(&mut h);
    assert!(quit_question(&mut h));
    h.press(KeyCode::Esc);
    assert!(!h.app.should_quit());
    assert_eq!(h.app.modal().cloned(), before);
    assert_eq!(h.app.settings().help_dock, side);
    assert!(h.app.modal_takes_keys());
    assert!(h.text().contains("Dock: right"));
}

#[test]
fn ctrl_c_over_the_win_screen_does_not_restart_its_celebration() {
    let mut h = Harness::new();
    h.start_first_game();
    h.app.apply(Effect::Open(DialogRequest::Win));
    assert!(matches!(h.app.modal(), Some(Modal::Win { .. })));
    let before = h.app.modal().cloned();
    let cues = h.audio.borrow().cues.len();
    ctrl_c(&mut h);
    assert!(quit_question(&mut h));
    h.press(KeyCode::Esc);
    assert!(!h.app.should_quit());
    assert_eq!(h.app.modal().cloned(), before);
    assert_eq!(h.audio.borrow().cues.len(), cues);
}

#[test]
fn a_click_on_no_closes_the_quit_question_and_a_click_on_yes_quits() {
    let mut h = Harness::new();
    h.start_first_game();
    ctrl_c(&mut h);
    let no = h.find("No").unwrap_or_default();
    h.click(no.0, no.1);
    assert!(!h.app.should_quit());
    assert!(h.app.overlays.quit_asked.is_none());
    assert!(h.app.modal().is_none());
    ctrl_c(&mut h);
    let yes = h.find("Yes").unwrap_or_default();
    h.click(yes.0, yes.1);
    assert!(h.app.should_quit());
}

#[test]
fn esc_in_the_quit_question_keeps_a_picked_card_in_hand() {
    let mut h = Harness::new();
    h.start_first_game();
    assert!(pick_up_a_card(&mut h));
    let seed = h.app.board().session().map(Session::seed);
    ctrl_c(&mut h);
    assert!(quit_question(&mut h));
    h.press(KeyCode::Esc);
    assert!(!h.app.should_quit());
    assert!(h.app.board().carrying());
    assert_eq!(h.app.board().session().map(Session::seed), seed);
}

#[test]
fn q_under_the_notice_asks_before_it_quits() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 90, 25);
    let text = h.text();
    assert!(text.contains("Terminal too small"));
    assert!(text.contains("Press q to quit."));
    h.type_char('q');
    assert!(!h.app.should_quit());
    assert_eq!(h.app.overlays.quit_asked, Some(NO));
    let text = h.text();
    assert!(text.contains("Quit oXySol?"));
    assert!(text.contains("► No ◄"), "{text}");
    assert!(!text.contains("► Yes"), "{text}");
    h.press(KeyCode::Enter);
    assert!(!h.app.should_quit());
    assert!(h.app.overlays.quit_asked.is_none());
    h.type_char('q');
    h.press(KeyCode::Tab);
    assert_eq!(h.app.overlays.quit_asked, Some(0));
    h.press(KeyCode::Enter);
    assert!(h.app.should_quit());
}

#[test]
fn ctrl_c_twice_quits_under_the_notice() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 90, 25);
    assert!(h.text().contains("Terminal too small"));
    ctrl_c(&mut h);
    assert!(!h.app.should_quit());
    assert!(quit_question(&mut h));
    ctrl_c(&mut h);
    assert!(h.app.should_quit());
}

#[cfg(feature = "dev")]
#[test]
fn the_snapshot_has_an_overlay_rect_for_the_quit_question_under_the_notice() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 90, 25);
    ctrl_c(&mut h);
    assert!(quit_question(&mut h));
    let snap = h.app.snapshot();
    assert!(snap.active_overlay.is_some());
    let rect = snap
        .overlay_rect
        .expect("the quit question under the notice must have a rect");
    let area = h.app.screen_rect();
    assert_eq!(
        rect,
        crate::widgets::too_small::quit_question_rect(area).into()
    );
    for button in crate::widgets::too_small::quit_buttons(area) {
        assert!(
            rect.x <= button.x,
            "button {button:?} starts left of {rect:?}"
        );
        assert!(
            button.x + button.width <= rect.x + rect.width,
            "button {button:?} ends right of {rect:?}"
        );
        assert!(
            rect.y <= button.y,
            "button {button:?} starts above {rect:?}"
        );
        assert!(
            button.y + button.height <= rect.y + rect.height,
            "button {button:?} ends below {rect:?}"
        );
    }
}

#[test]
fn esc_and_n_keep_running_under_the_notice() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 90, 25);
    assert!(h.text().contains("Terminal too small"));
    h.type_char('q');
    assert!(quit_question(&mut h));
    h.press(KeyCode::Esc);
    assert!(!h.app.should_quit());
    assert!(h.app.overlays.quit_asked.is_none());
    h.type_char('q');
    h.type_char('n');
    assert!(!h.app.should_quit());
    assert!(h.app.overlays.quit_asked.is_none());
}

#[test]
fn a_click_on_each_button_under_the_notice_chooses_it() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 90, 25);
    assert!(h.text().contains("Terminal too small"));
    h.type_char('q');
    let no = h.find("No").unwrap_or_default();
    h.click(no.0, no.1);
    assert!(!h.app.should_quit());
    assert!(h.app.overlays.quit_asked.is_none());
    h.type_char('q');
    let yes = h.find("Yes").unwrap_or_default();
    h.click(yes.0, yes.1);
    assert!(h.app.should_quit());
}

#[test]
fn the_size_notice_hint_has_no_single_word_on_its_last_line_at_80_by_24() {
    set_locale(Locale::EnUs);
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 80, 24);
    let lines = h.lines();
    let last = lines
        .iter()
        .rfind(|line| !line.trim().is_empty())
        .map(|line| line.trim())
        .unwrap_or_default();
    assert!(
        last.split_whitespace().count() > 1,
        "the notice leaves a single word on its last line: {last:?}"
    );
}

#[test]
fn the_question_and_its_buttons_fit_a_short_terminal() {
    for (width, height) in [(90, 6), (100, 3)] {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, width, height);
        assert!(
            h.text().contains("Terminal too small"),
            "{width} x {height}"
        );
        h.type_char('q');
        let text = h.text();
        let question = h.find("Quit oXySol?").unwrap_or_default();
        let yes = h.find("Yes").unwrap_or_default();
        let no = h.find("No").unwrap_or_default();
        assert_eq!(yes.1, question.1 + 1, "{width} x {height}: {text}");
        assert_eq!(no.1, question.1 + 1, "{width} x {height}: {text}");
        h.click(no.0, no.1);
        assert!(!h.app.should_quit());
        assert!(h.app.overlays.quit_asked.is_none());
        h.type_char('q');
        let yes = h.find("Yes").unwrap_or_default();
        h.click(yes.0, yes.1);
        assert!(h.app.should_quit());
    }
}

#[test]
fn a_hint_wrapped_at_forty_columns_leaves_the_question_and_buttons_visible() {
    for locale in Locale::ALL {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 40, 25);
        set_locale(locale);
        let title = t("common.size.title").into_owned();
        let hint = t("common.size.hint").into_owned();
        let question_text = t("board.confirm.quit").into_owned();
        let yes_label = t("common.dialog.yes").into_owned();
        let no_label = t("common.dialog.no").into_owned();
        let text = h.text();
        assert!(text.contains(&title), "{}: {title:?}\n{text}", locale.id());
        h.type_char('q');
        let rows = h.lines();
        let question = rows.iter().position(|line| line.contains(&question_text));
        let yes = rows.iter().position(|line| line.contains(&yes_label));
        let no = rows.iter().position(|line| line.contains(&no_label));
        assert!(
            question.is_some() && yes.is_some() && no.is_some(),
            "{}: question {question:?}, yes {yes:?}, no {no:?}",
            locale.id()
        );
        let question = question.unwrap_or_default();
        let yes = yes.unwrap_or_default();
        let no = no.unwrap_or_default();
        let above = rows[..question].join("\n");
        assert!(
            crate::test_support::contains_wrapped(&above, &hint),
            "{}: hint missing above question at row {question}:\n{above}",
            locale.id()
        );
        assert!(question < yes && yes == no, "{}", locale.id());
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_window_that_grows_shows_the_dialog_with_the_same_focus() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 90, 25);
    assert!(h.text().contains("Terminal too small"));
    h.type_char('q');
    h.press(KeyCode::Tab);
    assert_eq!(h.app.overlays.quit_asked, Some(0));
    h.resize(120, 40);
    let text = h.text();
    assert!(!text.contains("Terminal too small"), "{text}");
    assert!(text.contains("Quit oXySol?"), "{text}");
    assert!(text.contains("► Yes"), "{text}");
    assert_eq!(h.app.overlays.quit_asked, Some(0));
    h.press(KeyCode::Enter);
    assert!(h.app.should_quit());
}

#[test]
fn q_asks_before_quitting_on_every_screen_with_the_same_question_as_ctrl_c() {
    let screens = [
        Screen::MainMenu,
        Screen::GameSelect,
        Screen::Board,
        Screen::Settings,
        Screen::Stats,
        Screen::Achievements,
    ];
    for screen in screens {
        let mut h = Harness::new();
        match screen {
            Screen::MainMenu => {}
            Screen::GameSelect => h.app.apply(Effect::Goto(Screen::GameSelect)),
            Screen::Board => h.start_first_game(),
            Screen::Settings => h.app.apply(Effect::Goto(Screen::Settings)),
            Screen::Stats => h.app.apply(Effect::Goto(Screen::Stats)),
            Screen::Achievements => h.app.apply(Effect::Goto(Screen::Achievements)),
        }
        assert_eq!(h.app.screen(), screen);
        h.type_char('q');
        assert!(!h.app.should_quit(), "{screen:?} quit without asking");
        assert!(
            quit_question(&mut h),
            "{screen:?} did not open quit question"
        );
        h.press(KeyCode::Esc);
        assert_eq!(h.app.screen(), screen);
        assert!(h.app.overlays.quit_asked.is_none());

        h.type_char('q');
        assert!(quit_question(&mut h), "{screen:?}");
        h.press(KeyCode::Tab);
        h.press(KeyCode::Enter);
        assert!(h.app.should_quit(), "{screen:?}");
    }
}

#[test]
fn q_types_into_focused_text_fields_instead_of_quitting() {
    let mut search = Harness::new();
    search.app.apply(Effect::Goto(Screen::GameSelect));
    search.type_char('/');
    search.type_char('q');
    assert!(!search.app.should_quit());
    assert!(!quit_question(&mut search));
    assert!(search.text().contains(": q_"));

    let mut seed = Harness::new();
    seed.press(KeyCode::Down);
    seed.press(KeyCode::Enter);
    seed.press(KeyCode::Enter);
    seed.press(KeyCode::Enter);
    seed.type_char('q');
    assert!(!seed.app.should_quit());
    assert!(!quit_question(&mut seed));
    assert!(seed.text().contains("[ _"));
    assert!(seed.text().contains("A seed is a whole number"));

    let mut typed = Harness::new();
    typed.app.apply(Effect::Goto(Screen::Settings));
    typed.open_settings_tab("sound");
    typed.type_char('5');
    typed.type_char('q');
    assert!(!typed.app.should_quit());
    assert!(!quit_question(&mut typed));
}

#[test]
fn q_asks_over_every_window_and_no_brings_the_window_back() {
    let windows: [fn() -> DialogRequest<Effect>; 11] = [
        || DialogRequest::Help,
        || DialogRequest::Guide,
        || DialogRequest::Moves,
        || DialogRequest::QuickOptions,
        || DialogRequest::Player,
        || DialogRequest::Win,
        || DialogRequest::Pause,
        || DialogRequest::confirm("board.confirm.restart", Effect::Restart),
        || DialogRequest::alert("board.error.blocked"),
        || DialogRequest::NoMoves { can_undo: true },
        || DialogRequest::NoWin { can_undo: true },
    ];
    for window in windows {
        let name = format!("{:?}", window());
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
        h.start_first_game();
        h.app.apply(Effect::Open(window()));
        assert_q_asks_over_the_window(&mut h, &name);
    }
    let mut check = Harness::new();
    let font = Settings {
        glyph_mode: GlyphMode::Font,
        ..check.app.settings().clone()
    };
    check.app.apply(Effect::Apply(font));
    let window = check.app.modal();
    assert!(matches!(
        window,
        Some(Modal::Text(TextDialog::GraphicsCheck(_)))
    ));
    assert_q_asks_over_the_window(&mut check, "graphics check");

    let mut search = searching();
    search.advance(1);
    let window = search.app.modal();
    assert!(matches!(window, Some(Modal::Text(TextDialog::Search(_)))));
    assert_q_asks_over_the_window(&mut search, "search");
}

fn assert_q_asks_over_the_window(h: &mut Harness, name: &str) {
    let before = h.app.modal().cloned();
    assert!(before.is_some(), "{name} did not open");
    h.type_char('q');
    assert!(quit_question(h), "{name}");
    assert!(!h.app.should_quit(), "{name}");
    h.type_char('n');
    assert!(h.app.overlays.quit_asked.is_none(), "{name}");
    assert_eq!(h.app.modal().cloned(), before);
    h.type_char('q');
    h.press(KeyCode::Tab);
    h.press(KeyCode::Enter);
    assert!(h.app.should_quit(), "{name}");
}

/// A search for a winnable deal whose solver has not answered yet.
fn searching() -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            winnable_only: true,
            ..Settings::default()
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
    h.solver.borrow_mut().held = true;
    h.start_first_game();
    assert!(h.app.solver.search.is_some());
    h
}

#[test]
fn q_asks_while_a_search_has_not_opened_its_window_yet() {
    let mut h = searching();
    assert!(h.app.modal().is_none());
    h.type_char('q');
    assert!(quit_question(&mut h));
    h.type_char('n');
    assert!(h.app.solver.search.is_some());
    assert!(!h.app.should_quit());
}

#[test]
fn the_size_notice_asks_again_when_it_hides_the_question_of_the_main_menu() {
    for ask in [|h: &mut Harness| h.type_char('q'), ctrl_c] {
        let mut h = Harness::new();
        h.press(KeyCode::Esc);
        assert!(h.text().contains("Quit oXySol?"));
        h.resize(90, 25);
        assert!(!h.text().contains("Quit oXySol?"));
        ask(&mut h);
        assert!(quit_question(&mut h));
        assert!(!h.app.should_quit());
    }
}

#[test]
fn q_asks_over_a_docked_help_window_that_has_the_keys() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 130, 40);
    h.start_first_game();
    h.lines();
    h.type_char('?');
    h.type_char('d');
    h.press(KeyCode::F(6));
    assert!(h.app.modal_takes_keys());
    h.type_char('q');
    assert!(quit_question(&mut h));
    h.press(KeyCode::Esc);
    assert!(h.app.modal_takes_keys());
    assert!(h.text().contains("Dock: right"));
}

#[test]
fn q_asks_over_help_that_covers_a_search_field() {
    let mut h = Harness::new();
    h.app.apply(Effect::Goto(Screen::GameSelect));
    h.type_char('/');
    h.press(KeyCode::F(1));
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    h.type_char('q');
    assert!(quit_question(&mut h));
}

#[test]
fn q_does_not_ask_a_second_time_in_the_question_of_the_main_menu() {
    let mut h = Harness::new();
    h.press(KeyCode::Esc);
    assert!(h.text().contains("Quit oXySol?"));
    h.type_char('q');
    assert!(h.app.overlays.quit_asked.is_none());
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert!(!h.app.should_quit());
}
