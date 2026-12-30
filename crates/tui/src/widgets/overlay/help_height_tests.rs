//! The Help window has one size on every tab: the same rectangle on Keys, Rules and Command line at
//! each size, a height that is a share of the terminal, and no logo cell above its border.

use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;

use super::tabs::HelpTab;
use crate::Modal;
use crate::i18n::{self, Locale};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::widgets::logo::logo;
use crate::widgets::overlay::help;

const SIZES: [(u16, u16); 2] = [(100, 30), (200, 60)];
const LOGO_GLYPHS: [char; 3] = ['█', '▀', '▄'];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Keys,
    Rules,
    CommandLine,
}

const TABS: [Tab; 3] = [Tab::Keys, Tab::Rules, Tab::CommandLine];

fn open(tab: Tab, (width, height): (u16, u16)) -> Harness {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, width, height);
    i18n::set_locale(Locale::EnUs);
    match tab {
        Tab::Keys => h.type_char('?'),
        Tab::CommandLine => {
            h.type_char('?');
            h.press(KeyCode::Left);
        }
        Tab::Rules => h.type_char('i'),
    }
    h.lines();
    h
}

fn frame_of(lines: &[String]) -> Rect {
    let top_left = lines
        .iter()
        .enumerate()
        .find_map(|(y, line)| line.chars().position(|ch| ch == '╔').map(|x| (x, y)));
    let bottom_right = lines.iter().enumerate().rev().find_map(|(y, line)| {
        line.chars()
            .enumerate()
            .filter(|(_, ch)| *ch == '╝')
            .last()
            .map(|(x, _)| (x, y))
    });
    let (Some((x, y)), Some((right, bottom))) = (top_left, bottom_right) else {
        panic!("no double border is drawn");
    };
    Rect::new(
        u16::try_from(x).unwrap_or(u16::MAX),
        u16::try_from(y).unwrap_or(u16::MAX),
        u16::try_from(right - x + 1).unwrap_or(u16::MAX),
        u16::try_from(bottom - y + 1).unwrap_or(u16::MAX),
    )
}

fn logo_top(lines: &[String]) -> Option<usize> {
    let first = logo(true)[0].trim();
    lines.iter().position(|line| line.contains(first))
}

#[test]
fn every_help_tab_draws_the_window_at_the_same_rectangle_at_both_sizes() {
    for size in SIZES {
        let frames: Vec<(Tab, Rect)> = TABS
            .into_iter()
            .map(|tab| (tab, frame_of(&open(tab, size).lines())))
            .collect();
        let first = frames[0].1;
        for (tab, frame) in &frames {
            assert_eq!(*frame, first, "{tab:?} at {size:?}");
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn the_window_height_is_a_share_of_the_terminal_height() {
    assert_eq!(frame_of(&open(Tab::Keys, (100, 30)).lines()).height, 28);
    assert_eq!(frame_of(&open(Tab::Keys, (200, 60)).lines()).height, 36);
}

#[test]
fn switching_between_keys_and_command_line_keeps_the_rectangle() {
    for size in SIZES {
        let mut h = open(Tab::Keys, size);
        let before = frame_of(&h.lines());
        h.press(KeyCode::Left);
        assert!(matches!(
            h.app.modal(),
            Some(Modal::Help(state)) if state.tab == HelpTab::CommandLine
        ));
        assert_eq!(frame_of(&h.lines()), before, "{size:?}");
    }
}

#[test]
fn no_logo_cell_is_drawn_above_the_window_border() {
    for size in SIZES {
        for tab in TABS {
            let mut h = open(tab, size);
            let lines = h.lines();
            let frame = frame_of(&lines);
            for line in lines.iter().take(usize::from(frame.y)) {
                let above: String = line
                    .chars()
                    .skip(usize::from(frame.x))
                    .take(usize::from(frame.width))
                    .collect();
                assert!(
                    !above.chars().any(|ch| LOGO_GLYPHS.contains(&ch)),
                    "{tab:?} at {size:?}: logo above the border in {above:?}"
                );
            }
        }
    }
}

#[test]
fn the_logo_is_on_the_menu_so_the_check_above_the_border_means_something() {
    for size in SIZES {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, size.0, size.1);
        i18n::set_locale(Locale::EnUs);
        assert!(
            logo_top(&h.lines()).is_some(),
            "{size:?}: no logo on the menu"
        );
    }
}

#[test]
fn the_logo_stays_under_the_border_at_every_height_from_30_to_60() {
    let mut menu = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
    let logo_base = logo_top(&menu.lines()).unwrap_or(0);
    for height in 30..=60 {
        let frame = help::geometry(Rect::new(0, 0, 100, height)).frame;
        if matches!(height, 30 | 45 | 60) {
            menu = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, height);
            let drawn_logo = logo_top(&menu.lines()).unwrap_or(0);
            let drawn_frame = frame_of(&open(Tab::Keys, (100, height)).lines());
            assert!(
                usize::from(drawn_frame.y) <= drawn_logo,
                "height {height}: window top {} is below the logo row {drawn_logo}",
                drawn_frame.y
            );
        }
        assert!(
            usize::from(frame.y) <= logo_base + usize::from(height - 30) / 3,
            "height {height}: window top {} too low",
            frame.y
        );
    }
}

#[test]
fn the_first_help_page_never_ends_with_the_mouse_heading_alone() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
    i18n::set_locale(Locale::EnUs);
    h.start_first_game();
    h.type_char('?');
    let text = h.text();
    assert!(!text.contains("Mouse"), "{text}");
    for _ in 0..4 {
        h.press(KeyCode::Down);
        let text = h.text();
        if text.contains("Mouse") {
            assert!(text.contains("Click a card"), "{text}");
            return;
        }
    }
    panic!(
        "Mouse heading did not appear while scrolling:\n{}",
        h.text()
    );
}

#[test]
fn the_rules_text_shows_the_rows_of_the_taller_window_at_200_by_60() {
    let mut h = open(Tab::Rules, (200, 60));
    assert!(h.text().contains("1-28 / "), "{}", h.text());
}

#[test]
fn menu_help_shows_main_game_keys_and_never_scrolls_at_100_by_30_in_every_locale() {
    for locale in Locale::offered() {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
        i18n::set_locale(locale);
        h.type_char('?');
        let text = h.text();
        let heading = crate::i18n::t("help.group.in_game").into_owned();
        assert!(text.contains(&heading), "{locale:?}: missing {heading:?}");
        assert!(
            text.contains(crate::i18n::t("help.action.stock").as_ref()),
            "{locale:?}: missing stock key"
        );
        assert!(
            text.contains(crate::i18n::t("help.action.undo").as_ref()),
            "{locale:?}: missing undo key"
        );
        assert!(
            text.contains(crate::i18n::t("help.action.pause").as_ref()),
            "{locale:?}: missing pause key"
        );
        let footer = h
            .lines()
            .into_iter()
            .find(|line| line.contains("Tab: Next tab") || line.contains("Enter:"))
            .unwrap_or_default();
        assert!(
            !footer.contains(" / "),
            "{locale:?}: menu help should not scroll at 100x30:\n{footer}"
        );
        assert!(
            matches!(
                h.app.modal(),
                Some(Modal::Help(state)) if state.keys.max_scroll() == 0
            ),
            "{locale:?}: menu help max_scroll != 0"
        );
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn non_scrolling_screens_stay_unscrolled_at_100_by_30_in_every_locale() {
    use crate::action::Screen;
    use crate::widgets::overlay::HelpKeys;

    for locale in Locale::offered() {
        i18n::set_locale(locale);
        for screen in [
            Screen::MainMenu,
            Screen::Settings,
            Screen::Stats,
            Screen::Achievements,
        ] {
            let keys = HelpKeys::new().with_scope(screen);
            assert_eq!(
                keys.max_scroll(),
                0,
                "{locale:?} {screen:?} unexpectedly scrolls at 100x30"
            );
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn keys_page_leaves_one_free_column_on_left_and_before_scrollbar() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
    i18n::set_locale(Locale::EnUs);
    h.start_first_game();
    h.type_char('?');
    let lines = h.lines();
    let frame = frame_of(&lines);
    let body_start = usize::from(frame.y) + 2;
    let body_end = usize::from(frame.bottom()) - 5;
    for line in &lines[body_start..body_end] {
        let row: Vec<char> = line
            .chars()
            .skip(usize::from(frame.x))
            .take(usize::from(frame.width))
            .collect();
        assert_eq!(row[1], ' ', "left margin missing in {line:?}");
        assert_eq!(
            row[row.len() - 3],
            ' ',
            "gap before scrollbar missing in {line:?}"
        );
    }
}

#[test]
fn keys_page_has_a_blank_row_before_later_headings_on_board() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 100, 30);
    i18n::set_locale(Locale::EnUs);
    h.start_first_game();
    h.type_char('?');
    let lines = h.lines();
    let frame = frame_of(&lines);
    let body = &lines[usize::from(frame.y) + 2..usize::from(frame.bottom()) - 5];
    for heading in ["Moves", "Game", "App"] {
        let (row, col) = body
            .iter()
            .enumerate()
            .find_map(|(row, line)| {
                let col = line.find(heading)?;
                Some((row, line[..col].chars().count()))
            })
            .unwrap_or_else(|| panic!("missing heading {heading}"));
        assert!(row > 0, "{heading} is on the first row");
        let prev: String = body[row - 1].chars().skip(col).take(20).collect();
        assert!(
            prev.trim().is_empty(),
            "no blank row before {heading}: {prev:?}"
        );
    }
}
