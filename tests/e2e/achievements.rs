//! The achievements, before and after some are earned, by keys and by mouse.

use oxysol_core::Variant;
use oxysol_core::achievements::{REGISTRY, ids};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::i18n::t;
use oxysol_tui::settings::GlyphMode;
use oxysol_tui::theme::Token;
use oxysol_tui::{Modal, Screen, Zone};
use tempfile::TempDir;

use crate::support::board::{assert_hidden, assert_shown, folder, open_deal, returning};
use crate::support::deals::wins::GOLF_WIN;
use crate::support::harness::{Harness, Setup};
use crate::support::play::Hand;
use crate::support::player::is_refused;
use crate::support::tables::{
    assert_list_moves, assert_no_scroll_bar, drop_table, focused_of, ink_of, open_by_keys, rows,
    theme_color,
};

type Input = fn(&mut Harness);

const OPENS: [Input; 2] = [
    |h| open_by_keys(h, "Achievements"),
    |h| h.click_on("Achievements"),
];

const TOTAL: usize = REGISTRY.len();
const LOAD_FAILED: &str = "The achievements could not be read.";

fn list(h: &mut Harness) -> Vec<String> {
    rows(h, "Condition")
}

/// Every row as it reads when `marker` selects it, in order.
fn all_rows(h: &mut Harness, marker: &str) -> Vec<String> {
    h.press(KeyCode::Home);
    let mut all = Vec::new();
    for _ in 0..TOTAL {
        let shown = list(h);
        all.push(
            focused_of(&shown, marker)
                .expect("the selected row shows")
                .to_owned(),
        );
        h.press(KeyCode::Down);
    }
    all
}

/// The rows of the registry with `sign`, none of them earned.
fn unearned(sign: &str) -> Vec<String> {
    let rows = REGISTRY.iter().map(|entry| {
        let text = |part: &str| t(&format!("achievements.item.{}.{part}", entry.id())).into_owned();
        format!("{sign} {} {} Not yet", text("name"), text("condition"))
    });
    rows.collect()
}

#[test]
fn j_ach_01_every_achievement_is_listed_as_not_yet_earned() {
    let first_win = REGISTRY
        .iter()
        .position(|entry| entry.id() == ids::FIRST_WIN);
    let first_win = first_win.expect("the first win is an achievement");
    for (glyph_mode, marker, sign) in [(GlyphMode::Unicode, "►", "·"), (GlyphMode::Ascii, ">", "-")]
    {
        let folder = folder();
        let mut h = returning(|settings| settings.glyph_mode = glyph_mode).open(folder.path());
        h.click_on("Achievements");
        assert_eq!(h.screen(), Screen::Achievements);
        assert_shown(&mut h, &format!("0 of {TOTAL} earned"));
        assert_shown(&mut h, "Earned (UTC)");
        let rows = all_rows(&mut h, marker);
        assert_eq!(rows, unearned(sign));
        assert_eq!(
            rows[first_win],
            format!("{sign} First win Win a game Not yet")
        );
    }
}

#[test]
fn j_ach_01_the_list_scrolls_at_minimum_size_and_fits_when_tall_enough() {
    let folder = folder();
    let mut h = returning(|_| {}).open(folder.path());
    open_by_keys(&mut h, "Achievements");
    let expected = unearned("·");
    let number = |row: &str| {
        let row = row.trim_start_matches("► ");
        let index = expected.iter().position(|entry| entry == row);
        index.expect("the row is an achievement") + 1
    };
    assert_list_moves(&mut h, TOTAL, |h| {
        let rows = list(h);
        assert!(!rows.is_empty() && rows.len() <= TOTAL);
        let selected = number(focused_of(&rows, "►").expect("the selected row shows"));
        (
            number(&rows[0])..number(&rows[rows.len() - 1]) + 1,
            selected,
        )
    });
    h.resize(100, 32);
    assert_no_scroll_bar(&mut h);
    assert_eq!(list(&mut h).len(), TOTAL);
}

#[test]
fn j_ach_01_every_way_back_leads_to_the_main_menu() {
    let leaves: [Input; 5] = [
        |h| h.press(KeyCode::Esc),
        |h| {
            h.press(KeyCode::Tab);
            assert_shown(h, "► [ Back ]");
            h.press(KeyCode::Enter);
        },
        |h| {
            h.press(KeyCode::Tab);
            h.press(KeyCode::Tab);
            assert_hidden(h, "► [ Back ]");
            h.press(KeyCode::BackTab);
            assert_shown(h, "► [ Back ]");
            h.press(KeyCode::Enter);
        },
        |h| h.click_on("[ Back ]"),
        |h| h.click_on("Esc Back"),
    ];
    let folder = folder();
    let mut h = returning(|_| {}).open(folder.path());
    for open in OPENS {
        for leave in leaves {
            open(&mut h);
            assert_eq!(h.screen(), Screen::Achievements);
            assert!(is_refused(&mut h, |h| h.press(KeyCode::Enter)));
            assert_eq!(h.screen(), Screen::Achievements);
            leave(&mut h);
            assert_eq!(h.screen(), Screen::MainMenu);
        }
    }
}

/// Starts a game of Golf in one run and wins one in the next.
fn after_a_win(folder: &TempDir, zone: Zone) -> Harness {
    let started = Setup {
        start_game: Some(Variant::Golf),
        ..returning(|_| {})
    };
    drop(started.open(folder.path()));
    let codes: Vec<&str> = GOLF_WIN.line.split_whitespace().collect();
    let (before_the_win, last_move) = (codes.len() - 1, codes[codes.len() - 1]);
    let setup = Setup {
        zone,
        ..returning(|_| {})
    };
    let mut h = open_deal(folder.path(), &GOLF_WIN, setup, before_the_win);
    Hand::Keys.attempt(&mut h, &GOLF_WIN, last_move);
    assert!(matches!(h.modal(), Some(Modal::Win(_))));
    h.press_until(KeyCode::Esc, |h| h.screen() == Screen::MainMenu);
    h
}

#[test]
fn j_ach_02_what_a_win_earns_has_its_sign_and_the_time_in_the_zone() {
    let columns = |h: &mut Harness| {
        ["Achievement ", "Condition", "Earned ("].map(|header| h.find(header).map(|cell| cell.0))
    };
    let fresh = folder();
    let mut empty = returning(|_| {}).open(fresh.path());
    empty.click_on("Achievements");
    let columns_before = columns(&mut empty);

    for (open, zone, header, time) in [
        (OPENS[0], Zone::Utc, "Earned (UTC)", "1970-01-01 00:00"),
        (
            OPENS[1],
            Zone::Local { minutes: 90 },
            "Earned (local)",
            "1970-01-01 01:30",
        ),
    ] {
        let folder = folder();
        let mut h = after_a_win(&folder, zone);
        open(&mut h);
        assert_shown(&mut h, &format!("4 of {TOTAL} earned"));
        assert_shown(&mut h, header);
        assert_eq!(columns(&mut h), columns_before);
        let earned: Vec<String> = all_rows(&mut h, "►")
            .into_iter()
            .filter(|row| !row.ends_with("Not yet"))
            .collect();
        assert_eq!(
            earned,
            [
                format!("☺ First game Start your first game {time}"),
                format!("☼ First win Win a game {time}"),
                format!("○ Golf family won Win every Golf variant {time}"),
                format!("§ Win without help Win a game without a hint or an undo {time}"),
            ]
        );
        h.press(KeyCode::Home);
        let (_, row) = h.find("First win").expect("the row shows");
        let line = h.lines()[usize::from(row)].clone();
        for text in ["☼", time] {
            let (before, _) = line
                .split_once(text)
                .expect("the row has its sign and time");
            let column = u16::try_from(before.chars().count()).expect("the row fits the screen");
            assert_eq!(h.buffer()[(column, row)].fg, theme_color(Token::Success));
        }
    }
}

#[test]
fn j_ach_03_achievements_that_cannot_be_read_are_told_and_the_way_back_works() {
    for open in OPENS {
        let folder = folder();
        let mut h = returning(|_| {}).open(folder.path());
        drop_table(&h, "achievements");
        open(&mut h);
        assert_eq!((h.screen(), h.modal()), (Screen::Achievements, None));
        assert_shown(&mut h, LOAD_FAILED);
        assert_eq!(ink_of(&mut h, LOAD_FAILED), theme_color(Token::Error));
        assert_hidden(&mut h, &format!("of {TOTAL} earned"));
        h.press(KeyCode::Esc);
        assert_eq!(h.screen(), Screen::MainMenu);
    }
}
