//! "New game from seed" through the whole app, by keyboard and by mouse: the game first, then the
//! seed screen of that game (typed, or a curated level), and every locale at the minimum sizes.
//! Which variants have curated seeds depends on the shipped table, so a test that expects the empty
//! message picks a variant the table does not have.

use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use super::seed_levels::mark_sign;
use super::seed_played::DealMark;
use crate::action::Screen;
use crate::game_ui::variant_label_key;
use crate::glyphs::{GlyphMode, Glyphs};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::Input;
use crate::settings::Settings;
use crate::storage::Outcome;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::test_support::{Harness, PLAIN};
use crate::widgets::controls::keys::labelled;
use oxysol_core::curated::{self, Difficulty};
use oxysol_core::{GameOptions, StockPasses, Variant, YukonRules};

/// Golf with the wrap rule: options of the variant, so the levels are not offered.
const GOLF_WRAP: GameOptions = GameOptions {
    golf_wrap: true,
    ..GameOptions::DEFAULT
};

/// Klondike with one stock pass: options of another game, so the Golf levels stay offered.
const KLONDIKE_ONE_PASS: GameOptions = GameOptions {
    klondike_passes: StockPasses::One,
    ..GameOptions::DEFAULT
};

fn storage_with_options(locale: Locale, options: GameOptions) -> MemoryStorage {
    MemoryStorage {
        settings: Some(Settings {
            locale,
            game_options: options,
            ..Settings::for_caps(&PLAIN)
        }),
        ..MemoryStorage::new()
    }
}

fn locale_storage(locale: Locale) -> MemoryStorage {
    storage_with_options(locale, GameOptions::DEFAULT)
}

/// The seed options of `variant` under `options`, at 100 × 30 without colour.
fn seed_options_under(variant: Variant, options: GameOptions) -> Harness {
    let mut h = Harness::with(storage_with_options(Locale::EnUs, options), PLAIN, 100, 30);
    open_game_list(&mut h);
    h.focus_game_variant(variant);
    h.press(KeyCode::Enter);
    h
}

fn game_title(variant: Variant) -> String {
    let game = t(&variant_label_key(variant)).into_owned();
    tf("menu.seed.title_game", &[("game", game.as_str())])
}

/// A variant the shipped table has no curated seeds for; `None` once the table has them all.
fn variant_without_curated_deals() -> Option<Variant> {
    Variant::ALL
        .into_iter()
        .find(|variant| curated::seeds(*variant, Difficulty::VeryEasy).is_empty())
}

fn open_game_list(h: &mut Harness) {
    h.open_menu_entry("new_game_from_seed");
}

#[test]
fn new_game_from_seed_asks_for_the_game_first() {
    let mut h = Harness::new();
    open_game_list(&mut h);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    let text = h.text();
    assert!(
        text.contains(&t("menu.seed.choose_game").into_owned()),
        "{text}"
    );
    assert!(
        text.contains(&t("menu.footer.seed_options").into_owned()),
        "{text}"
    );
    assert!(
        !text.contains(&t("menu.seed.type_seed").into_owned()),
        "{text}"
    );
}

#[test]
fn enter_on_a_game_opens_the_seed_options_of_that_game() {
    let mut h = Harness::new();
    open_game_list(&mut h);
    h.press(KeyCode::Enter);
    let text = h.text();
    assert!(text.contains(&game_title(Variant::ALL[0])), "{text}");
    assert!(
        text.contains(&t("menu.seed.type_seed").into_owned()),
        "{text}"
    );
    assert!(text.contains(&t("menu.seed.levels").into_owned()), "{text}");
    assert!(text.contains(&t("menu.footer.open").into_owned()), "{text}");
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn every_variant_is_reached_by_keyboard_and_deals_a_typed_seed() {
    for variant in Variant::ALL {
        let mut h = Harness::new();
        open_game_list(&mut h);
        h.focus_game_variant(variant);
        h.press(KeyCode::Enter);
        assert!(h.text().contains(&game_title(variant)), "{variant:?}");
        h.press(KeyCode::Enter);
        for c in "909".chars() {
            h.type_char(c);
        }
        h.press(KeyCode::Enter);
        assert!(
            h.app
                .board()
                .session()
                .is_some_and(|s| s.variant() == variant && s.seed() == 909),
            "{variant:?}"
        );
    }
}

#[test]
fn a_click_on_the_field_gives_it_the_focus_back_without_starting_the_game() {
    let mut h = Harness::new();
    open_game_list(&mut h);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    for c in "123".chars() {
        h.type_char(c);
    }
    h.press(KeyCode::Tab);
    assert!(h.text().contains("► Continue ◄"));
    let (column, row) = h.find("123").unwrap_or_default();
    h.click(column, row);
    let text = h.text();
    assert!(text.contains("[ _123"), "{text}");
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.board().session().is_none());
}

#[test]
fn the_mouse_chooses_a_game_then_types_a_seed_for_it() {
    let variant = Variant::Yukon(YukonRules::Alaska);
    let mut h = Harness::with(
        MemoryStorage::new(),
        crate::test_support::TRUE_COLOR,
        120,
        40,
    );
    open_game_list(&mut h);
    let (column, row) = h.find(&t(&variant_label_key(variant))).unwrap_or_default();
    h.click(column, row);
    assert!(h.text().contains(&game_title(variant)));
    let (column, row) = h.find(&t("menu.seed.type_seed")).unwrap_or_default();
    h.click(column, row);
    for c in "31".chars() {
        h.type_char(c);
    }
    let (column, row) = h.find("Continue").unwrap_or_default();
    h.click(column, row);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(
        h.app
            .board()
            .session()
            .is_some_and(|s| s.variant() == variant && s.seed() == 31)
    );
}

#[test]
fn a_copied_deal_pasted_into_the_seed_field_starts_the_same_game() {
    let variant = Variant::Yukon(YukonRules::Alaska);
    let mut h = Harness::new();
    h.app.apply(crate::effect::Effect::Start {
        variant,
        seed: Some(77),
        undo_allowed: true,
    });
    h.type_char('c');
    let copied = h.clipboard.borrow().copies.clone();
    assert_eq!(copied, ["yukon_alaska 77"]);
    h.app.apply(crate::effect::Effect::Goto(Screen::MainMenu));
    open_game_list(&mut h);
    h.focus_game_variant(variant);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    h.send(Input::Paste(copied[0].clone()));
    let game = t(&variant_label_key(variant)).into_owned();
    let message = tf("menu.seed.pasted_deal", &[("game", game.as_str())]);
    let text = h.text();
    assert!(text.contains("yukon_alaska 77"), "{text}");
    assert!(text.contains(&message), "{text}");
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert!(
        h.app
            .board()
            .session()
            .is_some_and(|s| s.variant() == variant && s.seed() == 77)
    );
}

#[test]
fn the_typing_page_and_its_pasted_deal_message_fit_at_100_by_30_in_every_locale() {
    for locale in Locale::offered() {
        let storage = MemoryStorage {
            settings: Some(Settings {
                locale,
                low_vision_offered: true,
                ..Settings::for_caps(&PLAIN)
            }),
            ..MemoryStorage::new()
        };
        let mut h = Harness::with(storage, PLAIN, 100, 30);
        open_game_list(&mut h);
        h.press(KeyCode::Enter);
        h.press(KeyCode::Enter);
        h.send(Input::Paste("golf 42".to_owned()));
        let game = t(&variant_label_key(Variant::Golf)).into_owned();
        let message = tf("menu.seed.pasted_deal", &[("game", game.as_str())]);
        let text = h.text();
        assert!(
            text.contains(&t("menu.seed.prompt").into_owned()),
            "{locale:?}\n{text}"
        );
        assert!(text.contains(&message), "{locale:?}\n{text}");
        assert!(text.contains("golf 42"), "{locale:?}\n{text}");
        set_locale(Locale::EnUs);
    }
}

#[test]
fn the_levels_legend_and_marks_fit_at_100_by_30_in_every_locale() {
    let variant = Variant::ALL[0];
    let seeds = curated::seeds(variant, Difficulty::VeryEasy);
    for locale in Locale::offered() {
        let mut storage = locale_storage(locale);
        storage.history = vec![
            HistoryRow::finished(1, variant, seeds[0], Outcome::Won, 60_000),
            HistoryRow::finished(2, variant, seeds[1], Outcome::Abandoned, 60_000),
        ];
        let mut h = Harness::with(storage, PLAIN, 100, 30);
        open_game_list(&mut h);
        h.press(KeyCode::Enter);
        for _ in 0..3 {
            h.press(KeyCode::Down);
        }
        h.press(KeyCode::Enter);
        let glyphs = Glyphs::new(GlyphMode::Ascii);
        let legend = tf(
            "menu.seed.levels_legend",
            &[("won", glyphs.proof_winnable), ("played", glyphs.entry_on)],
        );
        let row = |seed: u64, mark: DealMark| {
            let level = t("menu.seed.level.very_easy");
            let seed = seed.to_string();
            let label = tf(
                "menu.seed.level_seed",
                &[("level", level.as_ref()), ("seed", seed.as_str())],
            );
            format!("{} {label}", mark_sign(mark, &glyphs))
        };
        let text = h.text();
        assert!(text.contains(&legend), "{locale:?}\n{text}");
        assert!(
            text.contains(&row(seeds[0], DealMark::Won)),
            "{locale:?}\n{text}"
        );
        assert!(
            text.contains(&row(seeds[1], DealMark::Played)),
            "{locale:?}\n{text}"
        );
        set_locale(Locale::EnUs);
    }
}

#[test]
fn the_mouse_reaches_the_levels_and_the_footer_back_returns_to_the_options() {
    let mut h = Harness::with(
        MemoryStorage::new(),
        crate::test_support::TRUE_COLOR,
        120,
        40,
    );
    open_game_list(&mut h);
    h.press(KeyCode::Enter);
    let (column, row) = h.find(&t("menu.seed.levels")).unwrap_or_default();
    h.click(column, row);
    assert!(
        h.text()
            .contains(&t("menu.seed.levels_prompt").into_owned())
    );
    let (column, row) = h.find(&t("help.action.back")).unwrap_or_default();
    h.click(column, row);
    let text = h.text();
    assert!(
        text.contains(&t("menu.seed.type_seed").into_owned()),
        "{text}"
    );
    assert!(
        !text.contains(&t("menu.seed.levels_prompt").into_owned()),
        "{text}"
    );
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.board().session().is_none());
}

#[test]
fn levels_of_a_variant_without_curated_seeds_say_so_and_start_nothing() {
    let Some(variant) = variant_without_curated_deals() else {
        return;
    };
    let mut h = Harness::new();
    open_game_list(&mut h);
    h.focus_game_variant(variant);
    h.press(KeyCode::Enter);
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
    assert!(h.text().contains(&t("menu.seed.levels_none").into_owned()));
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.board().session().is_none());
}

#[test]
fn every_seed_page_fits_in_every_locale_at_100_by_30_and_100_by_60() {
    for locale in Locale::offered() {
        for height in [30, 60] {
            let mut h = Harness::with(locale_storage(locale), PLAIN, 100, height);
            open_game_list(&mut h);
            let text = h.text();
            assert!(
                text.contains(&t("menu.seed.choose_game").into_owned()),
                "{locale:?} {height}\n{text}"
            );
            assert!(
                text.contains(&t("menu.footer.seed_options").into_owned()),
                "{locale:?} {height}\n{text}"
            );
            h.press(KeyCode::Enter);
            let text = h.text();
            assert!(
                text.contains(&game_title(Variant::ALL[0])),
                "{locale:?} {height}\n{text}"
            );
            assert!(
                text.contains(&t("menu.seed.type_seed").into_owned()),
                "{locale:?} {height}\n{text}"
            );
            assert!(
                text.contains(&t("menu.seed.levels").into_owned()),
                "{locale:?} {height}\n{text}"
            );
            assert!(
                text.contains(&t("menu.footer.open").into_owned()),
                "{locale:?} {height}\n{text}"
            );
            for _ in 0..3 {
                h.press(KeyCode::Down);
            }
            h.press(KeyCode::Enter);
            let text = h.text();
            assert!(
                text.contains(&t("menu.seed.levels_prompt").into_owned()),
                "{locale:?} {height}\n{text}"
            );
            assert!(
                text.contains(&t("menu.footer.play").into_owned()),
                "{locale:?} {height}\n{text}"
            );
            h.press(KeyCode::Esc);
            h.press(KeyCode::Enter);
            let text = h.text();
            assert!(
                text.contains(&labelled("Enter", &t("menu.seed.continue"))),
                "{locale:?} {height}\n{text}"
            );
            set_locale(Locale::EnUs);
        }
    }
}

#[test]
fn options_changed_for_the_variant_dim_the_levels_and_say_why() {
    let mut h = seed_options_under(Variant::Golf, GOLF_WRAP);
    let text = h.text();
    assert!(text.contains(&t("menu.seed.levels").into_owned()), "{text}");
    assert!(
        text.contains(&t("menu.seed.levels_standard_only").into_owned()),
        "{text}"
    );
}

#[test]
fn default_options_and_options_of_another_game_show_no_reason() {
    let reason = t("menu.seed.levels_standard_only").into_owned();
    let mut h = seed_options_under(Variant::Golf, GameOptions::DEFAULT);
    assert!(!h.text().contains(&reason), "{}", h.text());
    let mut h = seed_options_under(Variant::Golf, KLONDIKE_ONE_PASS);
    assert!(!h.text().contains(&reason), "{}", h.text());
}

#[test]
fn dimmed_levels_open_neither_by_keyboard_nor_by_mouse() {
    let levels_prompt = t("menu.seed.levels_prompt").into_owned();
    let mut h = seed_options_under(Variant::Golf, GOLF_WRAP);
    for _ in 0..3 {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Enter);
    assert!(!h.text().contains(&levels_prompt), "{}", h.text());
    let (column, row) = h.find(&t("menu.seed.levels")).unwrap_or_default();
    h.click(column, row);
    let text = h.text();
    assert!(!text.contains(&levels_prompt), "{text}");
    assert!(
        text.contains(&t("menu.seed.type_seed").into_owned()),
        "{text}"
    );
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.app.board().session().is_none());
}

#[test]
fn the_levels_of_another_game_still_open_under_changed_options() {
    let mut h = seed_options_under(Variant::Golf, KLONDIKE_ONE_PASS);
    for _ in 0..3 {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Enter);
    assert!(
        h.text()
            .contains(&t("menu.seed.levels_prompt").into_owned())
    );
}

fn mouse(h: &mut Harness, kind: MouseEventKind, column: u16, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

fn seed_options_with_no_played_game() -> Harness {
    let mut h = Harness::new();
    open_game_list(&mut h);
    h.press(KeyCode::Enter);
    h
}

fn click_played_seeds(h: &mut Harness) -> (u16, u16) {
    let (column, row) = h.find(&t("menu.seed.played")).unwrap_or_default();
    h.click(column, row);
    (column, row)
}

#[test]
fn the_reason_stays_after_the_click_release_and_a_mouse_move() {
    let mut h = seed_options_with_no_played_game();
    let (column, row) = click_played_seeds(&mut h);
    let reason = t("menu.seed.played_none").into_owned();
    assert!(h.text().contains(&reason), "{}", h.text());
    mouse(&mut h, MouseEventKind::Up(MouseButton::Left), column, row);
    let text = h.text();
    assert!(text.contains(&reason), "{text}");
    mouse(&mut h, MouseEventKind::Moved, column + 1, row);
    let text = h.text();
    assert!(text.contains(&reason), "{text}");
    mouse(&mut h, MouseEventKind::Drag(MouseButton::Left), column, row);
    let text = h.text();
    assert!(text.contains(&reason), "{text}");
}

#[test]
fn the_reason_goes_once_the_next_key_is_pressed_after_a_click() {
    let mut h = seed_options_with_no_played_game();
    let (column, row) = click_played_seeds(&mut h);
    mouse(&mut h, MouseEventKind::Up(MouseButton::Left), column, row);
    h.press(KeyCode::Up);
    let text = h.text();
    assert!(
        !text.contains(&t("menu.seed.played_none").into_owned()),
        "{text}"
    );
}

#[test]
fn the_reason_goes_once_the_wheel_turns_after_a_click() {
    let mut h = seed_options_with_no_played_game();
    let (column, row) = click_played_seeds(&mut h);
    mouse(&mut h, MouseEventKind::Up(MouseButton::Left), column, row);
    mouse(&mut h, MouseEventKind::ScrollDown, column, row);
    let text = h.text();
    assert!(
        !text.contains(&t("menu.seed.played_none").into_owned()),
        "{text}"
    );
}

#[test]
fn the_reason_line_fits_in_every_locale_at_100_by_30() {
    for locale in Locale::offered() {
        let mut h = Harness::with(storage_with_options(locale, GOLF_WRAP), PLAIN, 100, 30);
        open_game_list(&mut h);
        h.focus_game_variant(Variant::Golf);
        h.press(KeyCode::Enter);
        let reason = t("menu.seed.levels_standard_only").into_owned();
        let text = h.text();
        assert!(text.contains(&reason), "{locale:?}\n{text}");
        set_locale(Locale::EnUs);
    }
}
