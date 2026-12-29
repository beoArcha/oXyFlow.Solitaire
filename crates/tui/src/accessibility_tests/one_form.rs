//! The windows and the statistics are drawn from the shared parts: every button is framed,
//! one frame shows the focus, no key stands twice, and a click on a key does what the key does.

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::KeyCode;

use super::footer::{each_locale, observed, sized};
use crate::action::{BoardCommand, DockCommand, Nav, Screen, StatsCommand};
use crate::dialog::DialogRequest;
use crate::i18n::{Locale, t, tf};
use crate::input::{KeySpec, primary_key};
use crate::screens::Effect;
use crate::settings::{Aid, Settings};
use crate::storage::Outcome;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::test_support::{Harness, TRUE_COLOR, close_label, close_label_of};
use crate::widgets::controls::keys::{CHOOSE_KEY, keyed, labelled};
use crate::widgets::overlay::HelpTab;

const SIZE: (u16, u16) = (100, 30);
const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SOUND_ROWS: usize = 3;

/// What the quick options depend on.
#[derive(Debug, Clone, Copy)]
struct Quick {
    sound_device: bool,
    best_move: bool,
}

const FULL: Quick = Quick {
    sound_device: true,
    best_move: true,
};

fn quick(locale: Locale) -> Harness {
    quick_with(locale, FULL)
}

fn quick_with(locale: Locale, shown: Quick) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            best_move: shown.best_move,
            ..Settings::for_caps(&TRUE_COLOR)
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, SIZE.0, SIZE.1);
    h.audio.borrow_mut().no_device = !shown.sound_device;
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(7),
        undo_allowed: true,
    });
    h.lines();
    h.type_char('o');
    h
}

fn stats(locale: Locale) -> Harness {
    let games = [1, 2]
        .map(|id| HistoryRow::finished(id, KLONDIKE, 7, Outcome::Won, 60_000))
        .to_vec();
    let mut h = sized(locale, games, SIZE);
    h.app.apply(Effect::Goto(Screen::Stats));
    h
}

fn quick_buttons(best_move: bool) -> Vec<String> {
    let mut buttons = vec![
        keyed(BoardCommand::NewGame, &t("board.moves.label.new_game")),
        keyed(BoardCommand::Restart, &t("board.moves.label.restart")),
        keyed(BoardCommand::Winnable, &t("board.moves.label.winnable")),
        close_label_of(BoardCommand::Options),
    ];
    if best_move {
        let word = t("board.moves.label.best_move");
        buttons.push(keyed(BoardCommand::BestMove, &word));
    }
    buttons
}

fn stats_buttons() -> Vec<String> {
    vec![
        t("stats.button.replay").into_owned(),
        keyed(StatsCommand::CopySeed, &t("stats.button.copy")),
        keyed(StatsCommand::CheckWinnable, &t("stats.button.check")),
        keyed(StatsCommand::CheckAllWinnable, &t("stats.button.check_all")),
        keyed(Nav::Back, &t("stats.button.back")),
    ]
}

/// The hint of the arrow keys, which share one label.
fn choose_hint() -> String {
    let arrows = [Nav::Up, Nav::Down].map(|nav| primary_key(nav).unwrap_or_default());
    labelled(&arrows.join("/"), &t(CHOOSE_KEY))
}

/// The text inside the frames of the buttons on `line`: `[ … ]` and, with the focus, `► … ◄`.
fn framed(line: &str) -> (Vec<String>, Vec<String>) {
    let between = |open: &str, close: &str| {
        line.split(open)
            .skip(1)
            .filter_map(|rest| rest.split_once(close))
            .map(|(label, _)| label.trim_end().to_owned())
            .collect()
    };
    (between("[ ", " ]"), between("► ", " ◄"))
}

/// The keys at the start of a hint, up to the punctuation of the language.
fn keys_of(hint: &str) -> String {
    let mark = labelled("", "");
    hint.split_once(mark.trim_end())
        .map_or_else(String::new, |(keys, _)| keys.trim().to_owned())
}

/// The entries of a key line, without the frame of its window, what stands beside the window and
/// the scroll position at the right end.
fn hints(line: &str) -> impl Iterator<Item = &str> {
    let inside = line
        .split_once('║')
        .and_then(|(_, rest)| rest.rsplit_once('║'))
        .map_or(line, |(inside, _)| inside);
    inside
        .split("  ")
        .map(str::trim)
        .filter(|entry| !entry.is_empty() && !entry.contains(" / ") && *entry != version())
}

/// The drawn frame has the framed `buttons` and no others, at most one of them with the focus, and
/// its row `key_line` names no key that a button names.
pub(crate) fn assert_one_form(h: &mut Harness, buttons: &[String], key_line: usize, context: &str) {
    let lines = h.lines();
    let rows = lines.iter().map(|line| framed(line));
    let (plain, focused): (Vec<_>, Vec<_>) = rows.unzip();
    let (plain, focused) = (plain.concat(), focused.concat());
    let text = lines.join("\n");
    let mut shown = [plain.clone(), focused.clone()].concat();
    let mut expected = buttons.to_vec();
    shown.sort();
    expected.sort();
    assert_eq!(shown, expected, "{context}\n{text}");
    assert!(focused.len() <= 1, "{context}\n{text}");
    let line_keys: Vec<String> = hints(&lines[key_line]).map(keys_of).collect();
    assert!(
        line_keys.iter().all(|keys| !keys.is_empty()),
        "{context}: a hint is cut or has another form\n{text}"
    );
    for button in plain.iter().chain(&focused) {
        let key = keys_of(button);
        assert!(
            key.is_empty() || !line_keys.contains(&key),
            "{context}: {key:?} stands twice\n{text}"
        );
    }
}

/// What the main menu shows beside its key line.
pub(crate) fn version() -> String {
    tf(
        "menu.version",
        &[("version", crate::test_support::TEST_VERSION)],
    )
}

pub(crate) fn row_with(h: &mut Harness, text: &str) -> usize {
    h.lines()
        .iter()
        .position(|line| line.contains(text))
        .unwrap_or_else(|| panic!("{text:?} is not drawn\n{}", h.text()))
}

#[test]
fn the_quick_options_have_one_form_at_every_focus_in_every_language() {
    each_locale(|locale| {
        let silent = Quick {
            sound_device: false,
            ..FULL
        };
        let without_best_move = Quick {
            best_move: false,
            ..FULL
        };
        for shown in [FULL, silent, without_best_move] {
            let mut h = quick_with(locale, shown);
            let buttons = quick_buttons(shown.best_move);
            for step in 0..SOUND_ROWS + Aid::ALL.len() + buttons.len() {
                let key_line = row_with(&mut h, &choose_hint());
                let context = format!("{locale:?} {shown:?} step {step}");
                assert_one_form(&mut h, &buttons, key_line, &context);
                h.press(KeyCode::Down);
            }
        }
    });
}

#[test]
fn the_possible_moves_have_one_form_at_every_focus_in_every_language() {
    each_locale(|locale| {
        let mut h = quick(locale);
        h.press(KeyCode::Esc);
        h.type_char('v');
        let entries = h.app.board().window_entries();
        let close = close_label_of(BoardCommand::Moves);
        for step in 0..=entries.len() {
            let key_line = row_with(&mut h, &choose_hint());
            let context = format!("{locale:?} step {step}");
            assert_one_form(&mut h, std::slice::from_ref(&close), key_line, &context);
            h.press(KeyCode::Down);
        }
    });
}

#[test]
fn a_click_on_the_key_line_of_the_possible_moves_runs_the_focused_move() {
    each_locale(|locale| {
        let open = || {
            let mut h = quick(locale);
            h.press(KeyCode::Esc);
            h.type_char('v');
            h
        };
        let (mut by_key, mut by_click) = (open(), open());
        let entry = by_click.app.board().window_entries().swap_remove(0);
        let run = keyed(Nav::Select, &entry.label);
        let (column, row) = by_click.find(&run).expect("the key is drawn");
        by_key.press(KeyCode::Enter);
        by_click.click(column, row);
        assert_eq!(observed(&mut by_click), observed(&mut by_key), "{locale:?}");
        assert_ne!(observed(&mut by_click), observed(&mut open()), "{locale:?}");
    });
}

#[test]
fn the_statistics_have_one_form_at_every_focus_in_every_language() {
    each_locale(|locale| {
        let mut h = stats(locale);
        let buttons = stats_buttons();
        for step in 0..=buttons.len() {
            let context = format!("{locale:?} step {step}");
            assert_one_form(&mut h, &buttons, usize::from(SIZE.1) - 1, &context);
            h.press(KeyCode::Tab);
        }
    });
}

#[test]
fn the_statistics_without_a_game_have_one_form_too() {
    each_locale(|locale| {
        let mut h = sized(locale, Vec::new(), SIZE);
        h.app.apply(Effect::Goto(Screen::Stats));
        let back = [keyed(Nav::Back, &t("stats.button.back"))];
        for step in 0..=back.len() {
            let context = format!("{locale:?} step {step}");
            assert_one_form(&mut h, &back, usize::from(SIZE.1) - 1, &context);
            h.press(KeyCode::Tab);
        }
    });
}

#[test]
fn a_click_on_keys_that_share_a_label_does_nothing() {
    each_locale(|locale| {
        for mut h in [quick(locale), stats(locale)] {
            let shown = |h: &mut Harness| (h.app.screen(), h.app.settings().clone(), h.text());
            let before = shown(&mut h);
            let (column, row) = h.find(&choose_hint()).expect("the arrows are drawn");
            for offset in 0..crate::text::columns_of(&choose_hint()) {
                h.click(column + offset, row);
                assert_eq!(shown(&mut h), before, "{locale:?} column {offset}");
            }
        }
    });
}

#[test]
fn a_click_on_a_key_of_the_quick_options_does_what_the_key_does() {
    each_locale(|locale| {
        let toggle = labelled("Enter", &t("settings.footer.toggle"));
        let mut by_key = quick(locale);
        let mut by_click = quick(locale);
        let (column, row) = by_click.find(&toggle).expect("the key is drawn");
        by_key.press(KeyCode::Enter);
        by_click.click(column + 1, row);
        assert_eq!(observed(&mut by_click), observed(&mut by_key), "{locale:?}");
        assert_ne!(observed(&mut by_click), observed(&mut quick(locale)));
    });
}

#[test]
fn the_statistics_leave_out_the_arrows_when_there_is_one_game() {
    each_locale(|locale| {
        let one = vec![HistoryRow::finished(1, KLONDIKE, 7, Outcome::Won, 60_000)];
        let mut h = sized(locale, one, SIZE);
        h.app.apply(Effect::Goto(Screen::Stats));
        let lines = h.lines();
        let choose = t(CHOOSE_KEY);
        assert!(!lines[usize::from(SIZE.1) - 1].contains(&*choose));
    });
}

fn key_line_with(h: &mut Harness, action: Nav, label: &str) -> usize {
    row_with(h, &keyed(action, &t(label)))
}

#[test]
fn the_guide_and_every_help_tab_have_one_form_in_every_language() {
    each_locale(|locale| {
        for (open, close) in [
            ('g', close_label_of(BoardCommand::Guide)),
            ('?', close_label()),
        ] {
            let mut h = quick(locale);
            h.press(KeyCode::Esc);
            h.type_char(open);
            for tab in HelpTab::ALL {
                let key_line = key_line_with(&mut h, Nav::Select, "menu.footer.close");
                let context = format!("{locale:?} {open} {tab:?}");
                assert_one_form(&mut h, std::slice::from_ref(&close), key_line, &context);
                h.press(KeyCode::Tab);
            }
        }
    });
}

/// The end of a won game without the celebration, whose Skip button has the key Esc.
fn win(locale: Locale) -> Harness {
    let mut h = quick(locale);
    h.press(KeyCode::Esc);
    let settings = Settings {
        reduced_motion: true,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(settings));
    h.app.apply(Effect::Open(DialogRequest::Win));
    h
}

#[test]
fn the_win_window_has_one_form_at_every_focus_in_every_language() {
    each_locale(|locale| {
        let mut h = win(locale);
        let mute_now = labelled("x", &t("common.dialog.win_mute_now"));
        let shift_x = KeySpec::ch('X').display();
        let sound = [
            labelled(&shift_x, &t("common.dialog.win_mute_always")),
            labelled(&shift_x, &t("common.dialog.win_sound_on")),
        ];
        let main = ["new_game", "same_seed", "menu"]
            .map(|key| t(&format!("help.overlay.{key}")).into_owned());
        for (silent, always) in sound.iter().enumerate() {
            let mut buttons = main.to_vec();
            buttons.push(always.clone());
            if silent == 0 {
                buttons.push(mute_now.clone());
            } else {
                h.type_char('X');
                assert!(!h.text().contains(&mute_now), "{locale:?}");
            }
            for step in 0..=buttons.len() {
                let context = format!("{locale:?} silent {silent} step {step}");
                let key_line = key_line_with(&mut h, Nav::Back, "menu.footer.close");
                assert_one_form(&mut h, &buttons, key_line, &context);
                h.press(KeyCode::Tab);
            }
        }
    });
}

#[test]
fn mute_now_has_the_form_of_an_unavailable_button_once_the_sound_is_muted() {
    each_locale(|locale| {
        let mut h = win(locale);
        h.type_char('x');
        let muted = format!("( {} )", t("common.dialog.win_muted_now"));
        assert!(h.text().contains(&muted), "{locale:?}\n{}", h.text());
    });
}

#[test]
fn a_click_on_the_focus_key_of_the_docked_help_moves_the_focus_both_ways() {
    each_locale(|locale| {
        let mut h = sized(locale, Vec::new(), (130, 40));
        h.start_first_game();
        h.type_char('?');
        h.type_char('d');
        let key = keyed(DockCommand::Focus, &t("help.dock.focus"));
        let (column, row) = h.find(&key).expect("the key is drawn");
        let close = close_label();
        assert!(h.text().contains(&format!("[ {close} ]")), "{locale:?}");
        h.click(column, row);
        assert!(h.text().contains(&format!("► {close} ◄")), "{locale:?}");
        h.click(column, row);
        assert!(h.text().contains(&format!("[ {close} ]")), "{locale:?}");
    });
}
