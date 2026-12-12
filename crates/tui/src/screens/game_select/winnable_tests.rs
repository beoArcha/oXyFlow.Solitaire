use oxysol_core::{GameOptions, ScorpionRules, Session, StockPasses, Variant, YukonRules};
use ratatui::crossterm::event::KeyCode;

use crate::app::Screen;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

fn switch_line(chosen_on: bool) -> String {
    let on_word = t("settings.value.on").into_owned();
    let off_word = t("settings.value.off").into_owned();
    let (on_shown, off_shown) = if chosen_on {
        (format!("[{on_word}]"), format!(" {off_word} "))
    } else {
        (format!(" {on_word} "), format!("[{off_word}]"))
    };
    tf(
        "menu.switch_line",
        &[
            ("label", &t("settings.row.winnable_only")),
            ("key", "w"),
            ("on", &on_shown),
            ("off", &off_shown),
        ],
    )
    .trim()
    .to_owned()
}

fn off() -> String {
    switch_line(false)
}

fn on() -> String {
    switch_line(true)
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
    assert!(h.text().contains(t("menu.winnable.off_hint").as_ref()));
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
    click_in_switch_line(&mut h, &format!(" {on_word} "), 1);
    assert!(h.text().contains(&on()));
    assert!(h.app.settings().winnable_only);
    click_in_switch_line(&mut h, &format!("[{on_word}]"), 1);
    assert!(h.text().contains(&on()));
    assert!(h.app.settings().winnable_only);
    click_in_switch_line(&mut h, &format!(" {off_word}"), 2);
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
    assert!(h.text().contains(&format!("{label} (w):")), "{}", h.text());
    assert!(h.text().contains(&on()), "{}", h.text());
    h.press(KeyCode::Tab);
    h.press(KeyCode::Tab);
    assert!(
        h.text().contains(&format!("> {label} (w):")),
        "ASCII focus marker in {}",
        h.text()
    );
}

#[test]
fn a_game_with_its_rules_changed_is_not_searched_and_the_hint_says_so() {
    let options = GameOptions {
        klondike_passes: StockPasses::Three,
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
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    let variant = Variant::Klondike(oxysol_core::DrawCount::Three);
    h.focus_game_variant(variant);
    assert!(
        h.text().contains(t("menu.winnable.options_hint").as_ref()),
        "{}",
        h.text()
    );
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(|s| s.variant()), Some(variant));
    assert!(
        h.solver.borrow().submitted.is_empty(),
        "no seed is queued for a changed-rules game"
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
    assert_eq!(noted.len(), 2, "{lines:#?}");
    let names = ["Pyramid, Classic", "Russian Solitaire"];
    for name in names {
        assert!(noted.iter().any(|line| line.contains(name)), "{name}");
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
fn the_scorpion_family_skips_winnable_search_chosen_check_and_resume_check() {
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
        h.press(KeyCode::Enter);
        h.focus_game_variant(variant);
        assert!(
            h.text().contains("(no search for winnable deals)"),
            "{rules:?}"
        );
        h.press(KeyCode::Enter);
        assert_eq!(h.app.screen(), Screen::Board, "{rules:?}");
        assert!(h.app.modal().is_none(), "{rules:?}");
        assert!(h.solver.borrow().submitted.is_empty(), "{rules:?}");
        assert_eq!(
            h.app.board().deal(),
            crate::solver::DealCheck::Unchecked,
            "{rules:?}"
        );

        h.app.apply(crate::screens::Effect::Start {
            variant,
            seed: Some(42),
            undo_allowed: true,
        });
        assert!(h.solver.borrow().submitted.is_empty(), "{rules:?}");
        assert_eq!(
            h.app.board().deal(),
            crate::solver::DealCheck::Unchecked,
            "{rules:?}"
        );

        let record = Session::new(variant, 7).record();
        let saved_storage = MemoryStorage {
            game: Some(crate::storage::SavedGame {
                id: crate::storage::GameId(1),
                record,
                elapsed_ms: 1_000,
                undo_allowed: true,
            }),
            history: vec![crate::storage::memory::HistoryRow::open(1, variant, 7)],
            ..MemoryStorage::default()
        };
        let mut h2 = Harness::with(saved_storage, TRUE_COLOR, 120, 40);
        h2.app.apply(crate::screens::Effect::Resume);
        assert_eq!(h2.app.screen(), Screen::Board, "{rules:?}");
        assert!(h2.solver.borrow().submitted.is_empty(), "{rules:?}");
        assert_eq!(
            h2.app.board().deal(),
            crate::solver::DealCheck::Unchecked,
            "{rules:?}"
        );
    }
}
