//! What the language selector and the seed prompt need to fit at 100 by 30: the keys of the focused
//! selector, the scroll bar of the open list, and a menu that keeps its place in the middle.

use oxysol_core::Variant;
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use crate::action::{Nav, Screen};
use crate::effect::Effect;
use crate::i18n::{Locale, t, tf};
use crate::input::{Input, primary_key};
use crate::settings::{GlyphMode, Settings};
use crate::storage::Outcome;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};
use crate::widgets::controls::keys::labelled;

/// The rows of the smallest screen the game takes.
const ROWS: u16 = 30;
/// The rows between the corner selector and the end of the screen that the list may cover.
const FOOTER_ROW: usize = ROWS as usize - 1;

fn menu(locale: Locale, unicode: bool) -> Harness {
    let caps = if unicode { TRUE_COLOR } else { PLAIN };
    let glyph_mode = if unicode {
        GlyphMode::Unicode
    } else {
        GlyphMode::Ascii
    };
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            glyph_mode,
            low_vision_offered: true,
            ..Settings::for_caps(&caps)
        }),
        ..MemoryStorage::new()
    };
    Harness::with(storage, caps, 100, ROWS)
}

fn open_list(h: &mut Harness) {
    h.press(KeyCode::BackTab);
    h.press(KeyCode::Enter);
}

fn mouse(h: &mut Harness, kind: MouseEventKind, (column, row): (u16, u16)) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

/// The cells of the scroll bar of the open list, top to bottom, and the column they are in.
fn bar(h: &mut Harness) -> (u16, Vec<(u16, char)>) {
    let lines = h.lines();
    let columns = |line: &str| line.chars().collect::<Vec<char>>();
    let frame_row = lines
        .iter()
        .find(|line| line.contains('┐') && line.matches('─').count() > 4)
        .expect("the list has a frame");
    let border = columns(frame_row)
        .iter()
        .position(|c| *c == '┐')
        .expect("the list has a frame");
    let cells = lines
        .iter()
        .enumerate()
        .filter_map(|(row, line)| {
            let shown = *columns(line).get(border - 1)?;
            matches!(shown, '█' | '░').then_some((u16::try_from(row).unwrap_or(0), shown))
        })
        .collect();
    (u16::try_from(border - 1).unwrap_or(0), cells)
}

#[test]
fn the_focused_selector_names_its_own_keys_whole_in_every_locale() {
    for locale in Locale::offered() {
        for unicode in [true, false] {
            let mut h = menu(locale, unicode);
            let names = [Nav::Left, Nav::Right].map(|nav| primary_key(nav).unwrap_or_default());
            let change = labelled(&names.join("/"), &t("menu.footer.change"));
            assert!(!h.lines()[FOOTER_ROW].contains(&change), "{locale:?}");

            h.press(KeyCode::BackTab);

            let footer = h.lines()[FOOTER_ROW].clone();
            for hint in [
                change,
                labelled("Enter", &t("menu.footer.open")),
                labelled("Esc", &t("help.action.quit")),
                labelled("?", &t("help.action.help")),
                tf(
                    "menu.version",
                    &[("version", crate::test_support::TEST_VERSION)],
                ),
            ] {
                assert!(footer.contains(&hint), "{locale:?}: {hint:?} in {footer:?}");
            }
        }
    }
}

#[test]
fn a_list_longer_than_the_screen_has_a_scroll_bar_and_no_empty_row() {
    let mut h = menu(Locale::EnUs, true);
    open_list(&mut h);

    let (_, cells) = bar(&mut h);
    let lines = h.lines();
    let last = usize::from(cells.last().expect("the list has a scroll bar").0);

    assert_eq!(cells.first().map(|cell| cell.1), Some('█'));
    assert_eq!(cells.last().map(|cell| cell.1), Some('░'));
    assert!(lines[last].contains('▀'), "{}", lines[last]);
    assert!(lines[last + 1].contains('└'), "{}", lines[last + 1]);
    assert!(last + 1 < FOOTER_ROW, "the list covers the key line");
}

#[test]
fn the_open_list_shows_at_least_twelve_languages_at_100_by_30() {
    let mut h = menu(Locale::EnUs, true);
    open_list(&mut h);
    let lines = h.lines();
    let shown = Locale::offered()
        .iter()
        .filter(|locale| lines.iter().any(|line| line.contains(locale.own_name())))
        .count();
    assert!(shown >= 12, "only {shown} languages are shown");
}

#[test]
fn a_list_that_fits_has_no_scroll_bar() {
    let mut h = menu(Locale::EnUs, true);
    h.resize(130, 90);
    open_list(&mut h);

    let (_, cells) = bar(&mut h);

    assert_eq!(cells, []);
}

#[test]
fn the_scroll_bar_pages_and_drags_the_list_and_keeps_it_open() {
    let last = *Locale::offered().last().expect("languages are offered");
    let mut h = menu(Locale::EnUs, true);
    open_list(&mut h);
    assert!(!h.text().contains(last.own_name()));
    let (column, cells) = bar(&mut h);
    let (top, bottom) = (cells[0].0, cells[cells.len() - 1].0);

    for _ in 0..Locale::offered().len() {
        if h.text().contains(last.own_name()) {
            break;
        }
        mouse(
            &mut h,
            MouseEventKind::Down(MouseButton::Left),
            (column, bottom),
        );
    }
    assert!(h.text().contains(last.own_name()));
    assert_eq!(h.app.settings().locale, Locale::EnUs);

    let thumb = bar(&mut h).1.iter().find(|cell| cell.1 == '█').copied();
    let thumb = thumb.expect("the bar has a thumb").0;
    mouse(
        &mut h,
        MouseEventKind::Down(MouseButton::Left),
        (column, thumb),
    );
    mouse(
        &mut h,
        MouseEventKind::Drag(MouseButton::Left),
        (column, top),
    );

    assert!(!h.text().contains(last.own_name()));
    assert_eq!(bar(&mut h).1, cells);

    mouse(&mut h, MouseEventKind::Up(MouseButton::Left), (column, top));
    mouse(
        &mut h,
        MouseEventKind::Drag(MouseButton::Left),
        (column, bottom),
    );
    assert_eq!(bar(&mut h).1, cells, "a drag after the release scrolls");
}

#[test]
fn the_wheel_scrolls_the_open_list_with_its_highlight() {
    let last = *Locale::offered().last().expect("languages are offered");
    let mut h = menu(Locale::EnUs, true);
    open_list(&mut h);
    let (column, cells) = bar(&mut h);

    for _ in 1..Locale::offered().len() {
        mouse(&mut h, MouseEventKind::ScrollDown, (column - 1, cells[0].0));
    }

    assert!(h.text().contains(last.own_name()));
    assert_ne!(bar(&mut h).1, cells);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().locale, last);
}

#[test]
fn the_seed_prompt_and_the_largest_seed_fit_in_every_locale() {
    for locale in Locale::offered() {
        let mut h = menu(locale, true);
        h.open_menu_entry("new_game_from_seed");
        h.press(KeyCode::Enter);
        h.press(KeyCode::Enter);

        let text = h.text();

        assert!(text.contains(&*t("menu.seed.prompt")), "{locale:?}: {text}");
        assert!(!text.contains(&u64::MAX.to_string()), "{locale:?}: {text}");
        assert!(t("menu.seed.prompt").contains("20"), "{locale:?}");
        assert!(
            t("menu.seed.error_out_of_range").contains(&u64::MAX.to_string()),
            "{locale:?}"
        );
    }
}

/// The last row of the seed options, of the levels page and of the played seeds, in turn. The
/// history gets a game first, because the played seeds open only with one.
fn seed_list_footers(h: &mut Harness) -> [String; 3] {
    let played = HistoryRow::finished(1, Variant::ALL[0], 10, Outcome::Won, 60_000);
    h.storage.borrow_mut().history.push(played);
    h.app.apply(Effect::Goto(Screen::MainMenu));
    h.open_menu_entry("new_game_from_seed");
    h.press(KeyCode::Enter);
    let options = h.lines()[FOOTER_ROW].clone();
    h.press(KeyCode::Up);
    h.press(KeyCode::Enter);
    assert!(h.text().contains(&*t("menu.seed.levels_prompt")));
    let levels = h.lines()[FOOTER_ROW].clone();
    h.press(KeyCode::Esc);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert!(h.text().contains(&*t("menu.seed.played_prompt")));
    [options, levels, h.lines()[FOOTER_ROW].clone()]
}

#[test]
fn the_seed_lists_name_all_their_keys_whole_in_every_locale() {
    let hint = |key: &str, label: &str| labelled(key, &t(label));
    for locale in Locale::offered() {
        let mut h = menu(locale, true);
        let footers = seed_list_footers(&mut h);
        let enters = ["menu.footer.open", "menu.footer.play", "menu.footer.play"];
        for (footer, enter) in footers.iter().zip(enters) {
            for part in [
                hint("Enter", enter),
                hint("Esc", "help.action.back"),
                hint("?", "help.action.help"),
            ] {
                assert!(footer.contains(&part), "{locale:?}: {part:?} in {footer:?}");
            }
        }
    }
}

#[test]
fn the_help_key_opens_help_on_a_seed_list_and_is_text_on_the_typing_page() {
    let mut h = menu(Locale::EnUs, true);
    h.open_menu_entry("new_game_from_seed");
    h.press(KeyCode::Enter);
    h.type_char('?');
    assert!(matches!(h.app.modal(), Some(crate::Modal::Help(_))));
    h.press(KeyCode::Esc);

    h.press(KeyCode::Enter);
    h.type_char('?');

    assert!(h.app.modal().is_none());
    let keys = h.lines()[FOOTER_ROW].clone();
    assert!(!keys.contains("?: ") && keys.contains("F1: Help"), "{keys}");
}

#[test]
fn the_menu_stands_in_the_middle_once_the_question_is_answered() {
    for (width, height) in [(100, 30), (130, 40), (200, 60)] {
        let mut h = menu(Locale::EnUs, true);
        h.resize(width, height);

        let lines = h.lines();
        let rows: Vec<usize> = (5..lines.len() - 1)
            .filter(|row| !lines[*row].trim().is_empty())
            .collect();
        let above = rows[0];
        let below = lines.len() - 2 - rows[rows.len() - 1];

        assert!(
            above.abs_diff(below) <= 1,
            "{width}x{height}: {above} rows above, {below} below"
        );
    }
}
