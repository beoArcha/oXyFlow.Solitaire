use super::{MainMenu, items};
use crate::Modal;
use crate::action::Screen;
use crate::caps::ColorDepth;
use crate::i18n::{Locale, set_locale};
use crate::settings::{GameGroup, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TEST_VERSION, TRUE_COLOR};
use crate::theme::{Theme, Token};
use crate::widgets::overlay::TextDialog;
use oxysol_core::{Catalog, GameFamily, Session, Variant};
use ratatui::crossterm::event::KeyCode;

fn assert_focus_bar(h: &mut Harness, label: &str, width: u16) {
    let (column, row) = h.find(label).expect("the focused label is drawn");
    let x = column
        .checked_sub(2)
        .expect("two columns of marker before the label");
    let bg = Theme::new(h.app.settings().theme, ColorDepth::TrueColor).color(Token::FocusBg);
    let buffer = h.terminal.backend().buffer();
    for column in x..x + width {
        assert_eq!(buffer[(column, row)].bg, bg, "column {column} of {label}");
    }
    if x > 0 {
        assert_ne!(buffer[(x - 1, row)].bg, bg, "left of {label}");
    }
    let right = x + width;
    if right < buffer.area.width {
        assert_ne!(buffer[(right, row)].bg, bg, "right of {label}");
    }
}

fn plain_menu() -> Harness {
    set_locale(Locale::EnUs);
    Harness::with(
        MemoryStorage {
            settings: Some(Settings {
                low_vision_offered: true,
                ..Settings::for_caps(&TRUE_COLOR)
            }),
            ..MemoryStorage::new()
        },
        TRUE_COLOR,
        100,
        30,
    )
}

#[test]
fn the_focus_bar_spans_the_list_in_the_menu_and_on_the_seed_options() {
    let entries = [
        "New game",
        "New game from seed",
        "Statistics",
        "Achievements",
        "Settings",
        "How to play",
        "Help",
        "Quit",
    ];
    let menu_width = entries
        .iter()
        .map(|text| crate::text::width(text))
        .max()
        .unwrap_or(0) as u16
        + 2;
    let mut menu = plain_menu();
    assert_focus_bar(&mut menu, "New game", menu_width);

    let choices = [
        "Type a seed",
        "Played seeds",
        "Random replay",
        "Difficulty levels",
    ];
    let seed_width = choices
        .iter()
        .map(|text| crate::text::width(text))
        .max()
        .unwrap_or(0) as u16
        + 2;
    let mut seed = plain_menu();
    seed.press(KeyCode::Down);
    seed.press(KeyCode::Enter);
    seed.press(KeyCode::Enter);
    assert_eq!(seed.app.screen(), Screen::MainMenu);
    assert_focus_bar(&mut seed, "Type a seed", seed_width);
}

fn with_save() -> MemoryStorage {
    MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(crate::storage::SavedGame {
            id: crate::storage::GameId(3),
            record: Session::new(Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 5)
                .record(),
            elapsed_ms: 1_000,
            undo_allowed: true,
        }),
        ..MemoryStorage::new()
    }
}

fn type_text(h: &mut Harness, text: &str) {
    for c in text.chars() {
        h.type_char(c);
    }
}

/// Opens "New game from seed": the game list comes first.
fn open_game_list(h: &mut Harness) {
    h.open_menu_entry("new_game_from_seed");
}

/// The typing page of the first game: the game list, the first game, then "Type a seed".
fn open_typing(h: &mut Harness) {
    open_game_list(h);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
}

#[test]
fn every_item_is_reached_by_keyboard() {
    let offered: Vec<items::MenuItem> = items::MenuItem::ALL
        .into_iter()
        .filter(|item| item.offered(false))
        .collect();
    let mut walked = Harness::new();
    let mut visited = Vec::new();
    for _ in 0..offered.len() {
        visited.push(walked.app.menu_index());
        walked.press(KeyCode::Down);
    }
    assert_eq!(
        visited,
        (0..offered.len()).map(Some).collect::<Vec<_>>(),
        "the walk visits exactly the entries the menu offers"
    );
    assert_eq!(
        walked.app.menu_index(),
        None,
        "Down on the last entry leaves the item list"
    );

    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    h.press(KeyCode::Esc);
    open_game_list(&mut h);
    assert!(h.text().contains("New game from seed"));
    h.press(KeyCode::Esc);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Stats);
    h.press(KeyCode::Esc);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Achievements);
    h.press(KeyCode::Esc);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Settings);
    h.press(KeyCode::Esc);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Help(state)) if state.tab == crate::widgets::overlay::HelpTab::Rules
    ));
    h.press(KeyCode::Esc);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Help(state)) if state.tab == crate::widgets::overlay::HelpTab::Keys
    ));
    h.press(KeyCode::Esc);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(crate::widgets::overlay::TextDialog::Confirm {
            prompt: "board.confirm.quit",
            ..
        }))
    ));
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    assert!(!h.app.should_quit());
    h.press(KeyCode::Enter);
    h.press(KeyCode::Right);
    h.press(KeyCode::Enter);
    assert!(h.app.should_quit());
}

#[test]
fn every_item_is_reached_by_mouse() {
    for label in [
        "New game from seed",
        "Statistics",
        "Achievements",
        "Settings",
        "How to play",
        "Help",
        "Quit",
    ] {
        let mut h = Harness::new();
        let (column, row) = h.find(label).unwrap_or_default();
        h.click(column, row);
        match label {
            "Statistics" => assert_eq!(h.app.screen(), Screen::Stats),
            "Achievements" => assert_eq!(h.app.screen(), Screen::Achievements),
            "Settings" => assert_eq!(h.app.screen(), Screen::Settings),
            "How to play" => assert!(matches!(
                h.app.modal(),
                Some(Modal::Help(state)) if state.tab == crate::widgets::overlay::HelpTab::Rules
            )),
            "Help" => assert!(matches!(
                h.app.modal(),
                Some(Modal::Help(state)) if state.tab == crate::widgets::overlay::HelpTab::Keys
            )),
            "Quit" => {
                assert!(matches!(
                    h.app.modal(),
                    Some(Modal::Text(crate::widgets::overlay::TextDialog::Confirm {
                        prompt: "board.confirm.quit",
                        ..
                    }))
                ));
                h.press(KeyCode::Right);
                h.press(KeyCode::Enter);
                assert!(h.app.should_quit());
            }
            _ => assert!(h.text().contains("choose a game")),
        }
    }
    let mut h = Harness::new();
    let (column, row) = h.find("New game").unwrap_or_default();
    h.click(column, row);
    assert_eq!(h.app.screen(), Screen::GameSelect);
}

#[test]
fn resume_is_hidden_without_a_save_and_first_with_one() {
    let mut without = Harness::new();
    assert!(!without.text().contains("Resume"));
    let mut with = Harness::with(with_save(), TRUE_COLOR, 120, 40);
    assert!(with.text().contains("Resume"));
    with.press(KeyCode::Enter);
    assert_eq!(with.app.screen(), Screen::Board);
    assert!(with.app.board().session().is_some_and(|s| s.seed() == 5));
}

#[test]
fn resume_moves_the_other_items_down_by_one() {
    let mut h = Harness::with(with_save(), TRUE_COLOR, 120, 40);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
}

#[test]
fn a_typed_seed_reaches_the_session_for_every_variant() {
    for variant in Variant::ALL {
        let mut h = Harness::new();
        open_game_list(&mut h);
        h.focus_game_variant(variant);
        h.press(KeyCode::Enter);
        assert!(h.text().contains("Type a seed"));
        h.press(KeyCode::Enter);
        type_text(&mut h, "12345");
        h.press(KeyCode::Enter);
        assert_eq!(h.app.screen(), Screen::Board);
        assert!(
            h.app
                .board()
                .session()
                .is_some_and(|s| s.variant() == variant && s.seed() == 12_345),
            "{variant:?}"
        );
        let history = h.storage.borrow().history.clone();
        assert_eq!((history[0].variant, history[0].seed), (variant, 12_345));
    }
}

#[test]
fn the_largest_seed_is_accepted() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_text(&mut h, "18446744073709551615");
    h.press(KeyCode::Enter);
    assert!(
        h.app
            .board()
            .session()
            .is_some_and(|s| s.seed() == u64::MAX)
    );
}

#[test]
fn a_non_numeric_seed_is_refused_with_a_message() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_text(&mut h, "4x");
    assert!(h.text().contains("A seed is a whole number"));
    assert!(h.text().contains("4_"));
    assert!(!h.text().contains("4x"));
    h.now += std::time::Duration::from_millis(600);
    type_text(&mut h, "2");
    assert!(!h.text().contains("A seed is a whole number"));
    assert!(h.text().contains("42_"));
    assert!(h.text().contains("New game from seed"));
    assert!(h.app.board().session().is_none());
    assert!(h.storage.borrow().history.is_empty());
}

#[test]
fn an_empty_or_out_of_range_seed_is_refused_with_a_message() {
    let mut h = Harness::new();
    open_typing(&mut h);
    h.press(KeyCode::Enter);
    assert!(h.text().contains("Type a seed first."));
    type_text(&mut h, "18446744073709551616");
    h.press(KeyCode::Enter);
    assert!(h.text().contains("This seed is too large"));
    assert!(h.app.board().session().is_none());
}

#[test]
fn backspace_deletes_a_character_and_clears_the_message() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_text(&mut h, "7a");
    h.now += std::time::Duration::from_millis(600);
    h.send(crate::input::Input::Tick);
    assert!(h.text().contains("A seed is a whole number"));
    assert!(h.text().contains("7_"));
    h.press(KeyCode::Backspace);
    assert!(!h.text().contains("A seed is a whole number"));
    type_text(&mut h, "7");
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(h.app.board().session().is_some_and(|s| s.seed() == 7));
}

#[test]
fn escape_goes_back_one_page_at_a_time() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_text(&mut h, "99");
    h.press(KeyCode::Esc);
    assert!(h.text().contains("Difficulty levels"));
    assert!(!h.text().contains("99"));
    h.press(KeyCode::Esc);
    assert!(h.text().contains("choose a game"));
    h.press(KeyCode::Esc);
    assert!(h.text().contains("New game"));
    assert!(!h.text().contains("choose a game"));
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn seed_buttons_work_by_mouse() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_text(&mut h, "77");
    let (column, row) = h.find("Continue").unwrap_or_default();
    h.click(column, row);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(h.app.board().session().is_some_and(|s| s.seed() == 77));
    let mut back = Harness::new();
    open_typing(&mut back);
    let (column, row) = back.find("Back").unwrap_or_default();
    back.click(column, row);
    assert!(back.text().contains("Difficulty levels"));
    assert!(!back.text().contains("Continue"));
}

#[test]
fn an_invalid_seed_is_refused_by_the_continue_button() {
    let mut h = Harness::new();
    open_typing(&mut h);
    let (column, row) = h.find("Continue").unwrap_or_default();
    h.click(column, row);
    assert!(h.text().contains("Type a seed first."));
    assert!(h.text().contains("Continue"));
}

#[test]
fn seed_entry_renders_in_polish_and_in_ascii() {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale: Locale::PlPl,
            ..Settings::for_caps(&PLAIN)
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, PLAIN, 120, 40);
    open_typing(&mut h);
    let text = h.text();
    let template = crate::i18n::t("menu.seed.title_game").into_owned();
    let prefix = template.split('{').next().unwrap_or_default().trim_end();
    assert!(text.contains(prefix), "{text}");
    assert!(
        text.chars()
            .all(|ch| ch.is_ascii() || crate::glyphs::is_wgl4(ch))
    );
}

#[test]
fn the_polish_seed_item_fits_at_100_by_30() {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale: Locale::PlPl,
            ..Settings::for_caps(&PLAIN)
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, PLAIN, 100, 30);
    let label = crate::i18n::t("menu.new_game_from_seed").into_owned();
    let text = h.text();
    assert!(text.contains(&label), "{label}\n{text}");
    crate::i18n::set_locale(Locale::EnUs);
}

#[test]
fn the_seed_parser_accepts_digits_and_names_each_refusal() {
    use crate::clipboard::{DealError, ParsedDeal, parse_deal};
    let plain = |seed| {
        Ok(ParsedDeal {
            variant: None,
            seed,
        })
    };
    assert_eq!(parse_deal("0"), plain(0));
    assert_eq!(parse_deal("00042"), plain(42));
    assert_eq!(parse_deal(""), Err(DealError::Empty));
    assert_eq!(parse_deal("-1"), Err(DealError::NotNumeric));
    assert_eq!(parse_deal("1 2"), Err(DealError::NotNumeric));
    assert_eq!(
        parse_deal("18446744073709551616"),
        Err(DealError::OutOfRange)
    );
}

#[test]
fn the_entries_are_one_ordered_table_of_real_labels() {
    let labels: Vec<&str> = items::entries(false)
        .iter()
        .map(|entry| entry.label_key())
        .collect();
    assert_eq!(
        labels,
        [
            "common.menu.new_game",
            "menu.new_game_from_seed",
            "stats.label",
            "menu.achievements",
            "common.menu.settings",
            "menu.how_to_play.label",
            "menu.help",
            "common.menu.quit",
        ]
    );
    let with_save = items::entries(true);
    assert_eq!(with_save.len(), labels.len() + 1);
    assert_eq!(with_save[0].label_key(), "menu.resume");
    assert!(with_save[0].resumes());
    for entry in &with_save {
        assert_ne!(
            crate::i18n::t(entry.label_key()).as_ref(),
            entry.label_key(),
            "{} has no label",
            entry.label_key()
        );
    }
}

#[test]
fn the_folded_families_place_the_focus_before_the_first_draw() {
    let menu = MainMenu::start(Some(5), TEST_VERSION, Catalog::STANDARD);
    let folded: Vec<GameGroup> = GameFamily::ALL.into_iter().map(GameGroup::Family).collect();
    assert_eq!(
        menu.focus_place(&[], &folded),
        (super::stages::VIEW_GAMES, 0),
        "every group is folded, so the first family heading has the focus"
    );
}

#[test]
fn the_menu_shows_its_items_again_after_a_game_from_a_seed() {
    let mut h = Harness::new();
    open_typing(&mut h);
    type_text(&mut h, "7");
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    let text = h.text();
    assert!(text.contains("New game from seed"), "{text}");
    assert!(!text.contains("Type a seed"), "{text}");
}

#[test]
fn the_menu_shows_its_tagline_and_version_in_both_locales() {
    for locale in Locale::offered() {
        let storage = MemoryStorage {
            settings: Some(Settings {
                locale,
                ..Settings::default()
            }),
            ..MemoryStorage::new()
        };
        let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
        let tagline = crate::i18n::t("common.app.tagline").into_owned();
        let version = format!("v{}", crate::test_support::TEST_VERSION);
        let text = h.text();
        assert!(text.contains(&tagline), "{text}");
        assert!(text.contains(&version), "{text}");
        crate::i18n::set_locale(Locale::EnUs);
    }
}

fn asks_to_quit(h: &Harness) -> bool {
    matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Confirm {
            prompt: "board.confirm.quit",
            ..
        }))
    )
}

#[test]
fn escape_on_the_item_list_asks_and_yes_quits() {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    h.press(KeyCode::Esc);
    assert!(asks_to_quit(&h));
    assert!(!h.app.should_quit());
    h.press(KeyCode::Tab);
    h.press(KeyCode::Enter);
    assert!(h.app.should_quit());
}

#[test]
fn no_closes_the_quit_question_and_keeps_the_focus() {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    h.press(KeyCode::Esc);
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    assert!(!h.app.should_quit());
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Stats);
}

#[test]
fn a_second_escape_closes_the_quit_question_and_keeps_the_focus() {
    let mut h = Harness::new();
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    h.press(KeyCode::Esc);
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert!(!h.app.should_quit());
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Stats);
}

#[test]
fn escape_in_the_seed_pages_goes_back_without_asking() {
    let mut h = Harness::new();
    open_typing(&mut h);
    h.press(KeyCode::Esc);
    h.press(KeyCode::Esc);
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::MainMenu);
    h.press(KeyCode::Esc);
    assert!(asks_to_quit(&h));
}
