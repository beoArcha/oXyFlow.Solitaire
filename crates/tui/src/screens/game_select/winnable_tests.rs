use oxysol_core::{
    FreeCellCells, FreeCellRules, GameOptions, ScorpionRules, Session, Variant, YukonRules,
};
use ratatui::crossterm::event::KeyCode;

use crate::action::Screen;
use crate::game_ui::variant_label_key;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

fn off() -> String {
    super::expected_switch_line("settings.row.winnable_only", "w", false)
}

fn on() -> String {
    super::expected_switch_line("settings.row.winnable_only", "w", true)
}
const SLOW: &str = "(the search can take long)";

fn select() -> Harness {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    h
}

fn stored_winnable(h: &Harness) -> bool {
    h.storage
        .borrow()
        .settings
        .as_ref()
        .is_some_and(|settings| settings.winnable_only)
}

#[test]
fn the_option_is_visible_and_starts_off() {
    let mut h = select();
    assert!(h.text().contains(&off()));
    assert!(!h.text().contains(&*t("menu.winnable.no_search_hint")));
}

#[test]
fn enter_on_the_focused_toggle_switches_it_and_it_is_remembered() {
    let mut h = select();
    h.press(KeyCode::Tab);
    h.press(KeyCode::Tab);
    h.press(KeyCode::Enter);
    assert!(h.text().contains(&on()));
    assert!(h.app.settings().winnable_only);
    assert!(stored_winnable(&h));
    assert_eq!(h.app.screen(), Screen::GameSelect);
    h.type_char(' ');
    assert!(h.text().contains(&off()));
    assert!(!stored_winnable(&h));
}

#[test]
fn a_click_on_the_toggle_switches_it_without_starting_a_game() {
    let mut h = select();
    let label = t("settings.row.winnable_only").into_owned();
    let (column, row) = h.find(&label).unwrap_or_default();
    h.click(column + 4, row);
    assert!(h.text().contains(&on()));
    assert!(stored_winnable(&h));
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert!(h.storage.borrow().history.is_empty());
}

fn click_in_switch_line(h: &mut Harness, needle: &str, offset: u16) {
    let label = t("settings.row.winnable_only").into_owned();
    let found = h.lines().iter().enumerate().find_map(|(row, line)| {
        if !line.contains(&label) {
            return None;
        }
        let byte = line.find(needle)?;
        let column = u16::try_from(line[..byte].chars().count()).ok()?;
        Some((column + offset, u16::try_from(row).ok()?))
    });
    let (column, row) = found.unwrap_or_default();
    h.click(column, row);
}

#[test]
fn a_click_on_an_answer_sets_it_and_a_click_on_the_chosen_one_keeps_it() {
    let mut h = select();
    let off_word = t("settings.value.off").into_owned();
    let on_word = t("settings.value.on").into_owned();
    click_in_switch_line(&mut h, &on_word, 1);
    assert!(h.text().contains(&on()));
    assert!(h.app.settings().winnable_only);
    click_in_switch_line(&mut h, &format!("● {on_word}"), 1);
    assert!(h.text().contains(&on()));
    assert!(h.app.settings().winnable_only);
    click_in_switch_line(&mut h, &off_word, 1);
    assert!(h.text().contains(&off()));
    assert!(!h.app.settings().winnable_only);
    assert_eq!(h.app.screen(), Screen::GameSelect);
}

#[test]
fn the_switch_uses_the_same_words_in_ascii() {
    let storage = MemoryStorage {
        settings: Some(Settings {
            winnable_only: true,
            ..Settings::for_caps(&PLAIN)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, PLAIN, 120, 40);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    let label = t("settings.row.winnable_only").into_owned();
    assert!(h.text().contains(&format!("w: {label}")), "{}", h.text());
    let mark = crate::glyphs::Glyphs::new(crate::settings::GlyphMode::Ascii).selected;
    let ascii_on = super::expected_switch_line_mark("settings.row.winnable_only", "w", true, mark);
    assert!(h.text().contains(&ascii_on), "{}", h.text());
    h.press(KeyCode::Tab);
    h.press(KeyCode::Tab);
    assert!(
        h.text().contains(&format!("> w: {label}")),
        "ASCII focus marker in {}",
        h.text()
    );
}

#[test]
fn scorpion_is_searched_when_winnable_only_is_on() {
    let storage = MemoryStorage {
        settings: Some(Settings {
            winnable_only: true,
            ..Settings::default()
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.solver.borrow_mut().accept_nth = Some(2);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    let variant = Variant::Scorpion(ScorpionRules::Classic);
    h.focus_game_variant(variant);
    assert!(h.text().contains(&on()), "{}", h.text());
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(|s| s.variant()), Some(variant));
    assert!(
        !h.solver.borrow().submitted.is_empty(),
        "seeds are queued for Scorpion now that it has a model"
    );
}

#[test]
fn the_last_choice_is_offered_again_on_the_next_start() {
    let storage = MemoryStorage {
        settings: Some(Settings {
            winnable_only: true,
            ..Settings::default()
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.press(KeyCode::Enter);
    assert!(h.text().contains(&on()));
}

#[test]
fn the_variants_that_are_rarely_proven_say_the_search_can_take_long() {
    let mut h = select();
    assert!(!h.text().contains(SLOW));
    h.press(KeyCode::Tab);
    h.press(KeyCode::Tab);
    h.press(KeyCode::Enter);
    let lines = h.lines();
    let noted: Vec<&String> = lines.iter().filter(|line| line.contains(SLOW)).collect();
    assert_eq!(noted.len(), 4, "{lines:#?}");
    let names = [
        "Pyramid, Classic",
        "Russian Solitaire",
        "Scorpion ",
        "Three Blind Mice",
    ];
    for name in names {
        assert!(noted.iter().any(|line| line.contains(name)), "{name}");
    }
}

#[test]
fn golf_options_are_searched_for_a_winnable_deal() {
    let cases = [
        GameOptions {
            golf_wrap: true,
            ..GameOptions::DEFAULT
        },
        GameOptions {
            golf_king_stops: true,
            ..GameOptions::DEFAULT
        },
        GameOptions {
            golf_wrap: true,
            golf_king_stops: true,
            ..GameOptions::DEFAULT
        },
    ];
    let variant = Variant::Golf;
    for options in cases {
        let storage = MemoryStorage {
            settings: Some(Settings {
                winnable_only: true,
                game_options: options,
                ..Settings::default()
            }),
            ..MemoryStorage::default()
        };
        let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
        h.solver.borrow_mut().accept_nth = Some(2);
        h.press(KeyCode::Enter);
        h.focus_game_variant(variant);
        h.press(KeyCode::Enter);
        let submitted = h.solver.borrow().submitted.clone();
        assert!(!submitted.is_empty(), "{options:?}");
        assert!(
            submitted
                .iter()
                .all(|query| query.variant == variant && query.options == options),
            "{options:?}"
        );
        assert_eq!(
            h.app.board().session().map(|session| session.variant()),
            Some(variant),
            "{options:?}"
        );
    }
}

#[test]
fn freecell_cells_are_searched_for_a_winnable_deal() {
    for rules in [FreeCellRules::Classic, FreeCellRules::BakersGame] {
        for cells in [FreeCellCells::One, FreeCellCells::Two, FreeCellCells::Three] {
            let variant = Variant::FreeCell(rules);
            let options = GameOptions {
                freecell_cells: cells,
                ..GameOptions::DEFAULT
            };
            let storage = MemoryStorage {
                settings: Some(Settings {
                    winnable_only: true,
                    game_options: options,
                    ..Settings::default()
                }),
                ..MemoryStorage::default()
            };
            let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
            h.solver.borrow_mut().accept_nth = Some(2);
            h.press(KeyCode::Enter);
            h.focus_game_variant(variant);
            h.press(KeyCode::Enter);
            let submitted = h.solver.borrow().submitted.clone();
            assert!(!submitted.is_empty(), "{rules:?} {cells:?}");
            assert!(
                submitted
                    .iter()
                    .all(|query| query.variant == variant && query.options == options),
                "{rules:?} {cells:?}"
            );
            assert_eq!(
                h.app.board().session().map(|session| session.variant()),
                Some(variant),
                "{rules:?} {cells:?}"
            );
        }
    }
}

#[test]
fn every_yukon_variant_searches_for_a_winnable_deal_and_deals_it_marked() {
    let family = [
        YukonRules::Classic,
        YukonRules::Russian,
        YukonRules::Alaska,
        YukonRules::Moosehide,
        YukonRules::Australian,
    ];
    for rules in family {
        let storage = MemoryStorage {
            settings: Some(Settings {
                winnable_only: true,
                ..Settings::default()
            }),
            ..MemoryStorage::default()
        };
        let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
        h.solver.borrow_mut().accept_nth = Some(2);
        h.press(KeyCode::Enter);
        let variant = Variant::Yukon(rules);
        h.focus_game_variant(variant);
        h.press(KeyCode::Enter);
        let submitted = h.solver.borrow().submitted.clone();
        assert!(!submitted.is_empty(), "{rules:?}");
        assert!(submitted.iter().all(|query| query.variant == variant));
        assert_eq!(h.app.screen(), Screen::Board, "{rules:?}");
        assert_eq!(h.app.board().session().map(|s| s.variant()), Some(variant));
        assert!(h.text().contains("This deal: √ winnable"), "{rules:?}");
    }
}

#[test]
fn the_polish_texts_exist_for_the_option_and_the_note() {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale: Locale::PlPl,
            winnable_only: true,
            ..Settings::default()
        }),
        ..MemoryStorage::default()
    };
    set_locale(Locale::PlPl);
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.press(KeyCode::Enter);
    let text = h.text();
    assert!(text.contains(&on()), "{text}");
    assert!(text.contains("szukanie może długo trwać"), "{text}");
}

#[test]
fn every_scorpion_variant_searches_for_a_winnable_deal_and_checks_chosen_and_resumed_deals() {
    for rules in [
        ScorpionRules::Classic,
        ScorpionRules::Wasp,
        ScorpionRules::ThreeBlindMice,
    ] {
        let variant = Variant::Scorpion(rules);
        let storage = MemoryStorage {
            settings: Some(Settings {
                winnable_only: true,
                ..Settings::default()
            }),
            ..MemoryStorage::default()
        };
        let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
        h.solver.borrow_mut().accept_nth = Some(2);
        h.press(KeyCode::Enter);
        h.focus_game_variant(variant);
        assert!(
            !h.text().contains("(no search for winnable deals)"),
            "{rules:?}"
        );
        h.press(KeyCode::Enter);
        assert_eq!(h.app.screen(), Screen::Board, "{rules:?}");
        assert!(h.app.modal().is_none(), "{rules:?}");
        assert!(!h.solver.borrow().submitted.is_empty(), "{rules:?}");
        assert!(h.text().contains("This deal: √ winnable"), "{rules:?}");

        let before_start = h.solver.borrow().submitted.len();
        h.app.apply(crate::effect::Effect::Start {
            variant,
            seed: Some(42),
            undo_allowed: true,
        });
        assert!(
            h.solver.borrow().submitted.len() > before_start,
            "{rules:?}"
        );

        let record = Session::new(variant, 7).record();
        let saved_storage = MemoryStorage {
            saved: crate::storage::memory::SavedDeals::with_game(crate::storage::SavedGame {
                id: crate::storage::GameId(1),
                record,
                elapsed_ms: 1_000,
                undo_allowed: true,
            }),
            history: vec![crate::storage::memory::HistoryRow::open(1, variant, 7)],
            ..MemoryStorage::default()
        };
        let mut h2 = Harness::with(saved_storage, TRUE_COLOR, 120, 40);
        h2.app.apply(crate::effect::Effect::Resume);
        assert_eq!(h2.app.screen(), Screen::Board, "{rules:?}");
        assert!(!h2.solver.borrow().submitted.is_empty(), "{rules:?}");
    }
}

fn scorpion_selected() -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            winnable_only: true,
            ..Settings::default()
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    h
}

fn marked_as_without_search(variant: Variant) -> String {
    let name = t(&variant_label_key(variant)).into_owned();
    tf("common.select.no_search", &[("variant", &name)])
}

fn row_of(h: &mut Harness, needle: &str) -> u16 {
    h.find(needle).expect("a line of the screen").1
}

#[test]
fn modeled_variants_carry_no_without_search_mark() {
    let mut h = scorpion_selected();
    let text = h.text();
    for variant in [
        Variant::Scorpion(ScorpionRules::Classic),
        Variant::Klondike(oxysol_core::DrawCount::One),
    ] {
        assert!(
            !text.contains(&marked_as_without_search(variant)),
            "{variant:?} has a solver and carries no no-search mark\n{text}"
        );
    }
}

#[test]
fn modeled_games_keep_the_switch_on_without_the_no_search_note() {
    let mut h = scorpion_selected();
    for variant in [
        Variant::Scorpion(ScorpionRules::Classic),
        Variant::Klondike(oxysol_core::DrawCount::One),
    ] {
        h.focus_game_variant(variant);
        let text = h.text();
        assert!(text.contains(&on()), "{variant:?} focused\n{text}");
        assert!(
            !text.contains(t("menu.winnable.no_search_hint").as_ref()),
            "{variant:?} focused: the note does not warn about no search\n{text}"
        );
    }
}

#[test]
fn a_game_without_search_shows_the_no_search_note_only_while_winnable_only_is_on() {
    let note = t("menu.winnable.no_search_hint").into_owned();
    let variant = Variant::BelleLucie;
    let mut on = scorpion_selected();
    on.focus_game_variant(variant);
    assert!(on.text().contains(&note), "{}", on.text());
    let mut off = select();
    off.focus_game_variant(variant);
    assert!(!off.text().contains(&note), "{}", off.text());
}

#[test]
fn the_no_search_note_fits_at_100_by_30_in_every_locale() {
    for locale in Locale::offered() {
        set_locale(locale);
        let note = t("menu.winnable.no_search_hint").into_owned();
        assert!(
            note.chars().count() <= 96,
            "{locale:?}: {note:?} exceeds inner width of 100x30"
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_focused_switch_keeps_the_no_search_note_of_the_last_focused_game() {
    let note = t("menu.winnable.no_search_hint").into_owned();
    let mut h = scorpion_selected();
    h.focus_game_variant(Variant::BelleLucie);
    assert!(h.text().contains(&note), "{}", h.text());
    h.press(KeyCode::Tab);
    assert!(h.text().contains(&note), "{}", h.text());
    h.press(KeyCode::Tab);
    assert!(h.text().contains(&note), "{}", h.text());
    h.press(KeyCode::Tab);
    assert!(h.text().contains(&note), "{}", h.text());
}

#[test]
fn moving_focus_between_scorpion_and_klondike_moves_no_chrome_row() {
    let mut h = scorpion_selected();
    let positions_of = |h: &mut Harness| {
        (
            row_of(h, &t("common.select.title")),
            row_of(h, &t(&variant_label_key(Variant::ALL[0]))),
            row_of(h, &t("settings.row.winnable_only")),
        )
    };
    h.focus_game_variant(Variant::Scorpion(ScorpionRules::Classic));
    let scorpion_positions = positions_of(&mut h);
    h.focus_game_variant(Variant::Klondike(oxysol_core::DrawCount::One));
    assert_eq!(positions_of(&mut h), scorpion_positions);
}

#[test]
fn a_focused_switch_shows_its_key_line() {
    let mut h = scorpion_selected();
    h.focus_game_variant(Variant::Scorpion(ScorpionRules::Classic));
    h.press(KeyCode::Tab);
    let text = h.text();
    assert!(text.contains("Left/Right: Change"), "{text}");
    assert!(text.contains("Enter: On/Off"), "{text}");
}

#[test]
fn a_family_heading_shows_the_fold_hint() {
    let mut h = scorpion_selected();
    h.focus_game_variant(Variant::Scorpion(ScorpionRules::Classic));
    h.press(KeyCode::Up);
    assert_eq!(h.app.game_select_focused_variant(), None, "the heading");
    let text = h.text();
    assert!(text.contains(t("menu.heading_hint").as_ref()), "{text}");
    assert!(
        !text.contains(t("menu.winnable.no_search_hint").as_ref()),
        "{text}"
    );
}
