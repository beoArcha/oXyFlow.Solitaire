//! The state of the seed screen: which page each key opens, what each page starts, and how Esc steps
//! back. The levels read a fake table, so the outcome of a curated seed is known.

use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::seed_levels::{level_key as level_title_key, mark_sign};
use super::seed_played::{DealMark, Played};
use super::seed_screen::{Outcome, SeedScreen};
use crate::action::Nav;
use crate::app::{FontFacts, Zone};
use crate::audio::AudioStatus;
use crate::glyphs::{GlyphMode, Glyphs};
use crate::i18n::{t, tf};
use crate::settings::{GlyphMode as SettingGlyphMode, Settings};
use crate::storage::{GameCounters, GameId, GameRecord, Outcome as GameOutcome};
use crate::test_support::{PLAIN, TRUE_COLOR};
use crate::theme::{Theme, ThemeId};
use crate::view::ViewCtx;
use crate::widgets::controls::keys::keyed;
use oxysol_core::curated::Difficulty;
use oxysol_core::{DrawCount, GameOptions, StockPasses, Variant};

const DEFAULT: GameOptions = GameOptions::DEFAULT;

/// Golf with the wrap rule, which changes the rules of Golf only.
const GOLF_WRAP: GameOptions = GameOptions {
    golf_wrap: true,
    ..GameOptions::DEFAULT
};

/// Klondike with one stock pass, which leaves Golf at the standard rules.
const KLONDIKE_ONE_PASS: GameOptions = GameOptions {
    klondike_passes: StockPasses::One,
    ..GameOptions::DEFAULT
};

fn fake(variant: Variant, level: Difficulty) -> &'static [u64] {
    match (variant, level) {
        (Variant::Golf, Difficulty::VeryEasy) => &[1, 2, 3],
        (Variant::Golf, Difficulty::Hard) => &[11, 12, 13],
        _ => &[],
    }
}

fn press_with(screen: &mut SeedScreen, action: Nav, options: GameOptions) -> Outcome {
    screen.handle(
        &KeyEvent::from(KeyCode::Null),
        Some(action),
        options,
        Instant::now(),
    )
}

fn press(screen: &mut SeedScreen, action: Nav) -> Outcome {
    press_with(screen, action, DEFAULT)
}

fn type_digits(screen: &mut SeedScreen, digits: &str) {
    for c in digits.chars() {
        screen.handle(
            &KeyEvent::from(KeyCode::Char(c)),
            None,
            DEFAULT,
            Instant::now(),
        );
    }
}

fn enter_with(screen: &mut SeedScreen, options: GameOptions) -> Outcome {
    let key = KeyEvent::from(KeyCode::Enter);
    screen.handle(&key, Some(Nav::Select), options, Instant::now())
}

fn enter(screen: &mut SeedScreen) -> Outcome {
    enter_with(screen, DEFAULT)
}

fn choose_levels_with(screen: &mut SeedScreen, options: GameOptions) {
    for _ in 0..3 {
        press_with(screen, Nav::Down, options);
    }
    enter_with(screen, options);
}

fn choose_levels(screen: &mut SeedScreen) {
    choose_levels_with(screen, DEFAULT);
}

#[test]
fn the_levels_do_not_open_under_options_changed_for_the_variant() {
    let mut screen = SeedScreen::with_lookup(Variant::Golf, fake, Played::default());
    choose_levels_with(&mut screen, GOLF_WRAP);
    assert_eq!(enter_with(&mut screen, GOLF_WRAP), Outcome::Stay);
    assert_eq!(screen.back(), Outcome::Leave);
}

#[test]
fn the_levels_stay_offered_under_options_of_another_game() {
    let mut screen = SeedScreen::with_lookup(Variant::Golf, fake, Played::default());
    choose_levels_with(&mut screen, KLONDIKE_ONE_PASS);
    assert_eq!(
        enter_with(&mut screen, KLONDIKE_ONE_PASS),
        Outcome::Start {
            variant: Variant::Golf,
            seed: 1,
        }
    );
}

#[test]
fn the_first_option_types_a_seed_and_submitting_it_starts_that_game() {
    let variant = Variant::Klondike(DrawCount::Three);
    let mut screen = SeedScreen::with_lookup(variant, fake, Played::default());
    assert_eq!(enter(&mut screen), Outcome::Stay);
    type_digits(&mut screen, "42");
    assert_eq!(enter(&mut screen), Outcome::Start { variant, seed: 42 });
}

#[test]
fn the_typing_page_captures_text_and_the_options_do_not() {
    let mut screen = SeedScreen::with_lookup(Variant::Golf, fake, Played::default());
    assert!(!screen.captures_text());
    enter(&mut screen);
    assert!(screen.captures_text());
}

#[test]
fn the_levels_start_the_chosen_seed_of_the_variant() {
    let mut screen = SeedScreen::with_lookup(Variant::Golf, fake, Played::default());
    choose_levels(&mut screen);
    assert_eq!(
        enter(&mut screen),
        Outcome::Start {
            variant: Variant::Golf,
            seed: 1,
        }
    );
}

#[test]
fn the_levels_list_every_curated_seed_in_order() {
    let mut screen = SeedScreen::with_lookup(Variant::Golf, fake, Played::default());
    choose_levels(&mut screen);
    press(&mut screen, Nav::Down);
    press(&mut screen, Nav::Down);
    press(&mut screen, Nav::Down);
    assert_eq!(
        enter(&mut screen),
        Outcome::Start {
            variant: Variant::Golf,
            seed: 11,
        }
    );
}

#[test]
fn a_variant_without_curated_seeds_starts_nothing_from_its_levels() {
    let mut screen = SeedScreen::with_lookup(
        Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        fake,
        Played::default(),
    );
    choose_levels(&mut screen);
    assert_eq!(enter(&mut screen), Outcome::Stay);
    assert_eq!(press(&mut screen, Nav::Down), Outcome::Stay);
    assert_eq!(enter(&mut screen), Outcome::Stay);
}

#[test]
fn back_steps_out_one_page_then_leaves_from_the_options() {
    let mut screen = SeedScreen::with_lookup(Variant::Golf, fake, Played::default());
    choose_levels(&mut screen);
    assert_eq!(screen.back(), Outcome::Stay);
    assert_eq!(screen.back(), Outcome::Leave);
}

#[test]
fn back_from_the_typing_page_returns_to_the_options() {
    let mut screen = SeedScreen::with_lookup(Variant::Golf, fake, Played::default());
    enter(&mut screen);
    assert_eq!(screen.back(), Outcome::Stay);
    assert!(!screen.captures_text());
    assert_eq!(screen.back(), Outcome::Leave);
}

#[test]
fn a_refused_seed_stays_on_the_typing_page() {
    let mut screen = SeedScreen::with_lookup(Variant::Golf, fake, Played::default());
    enter(&mut screen);
    assert_eq!(enter(&mut screen), Outcome::Stay);
    assert!(screen.captures_text());
}

/// The page of `screen` as text, drawn at 100 x 30.
fn drawn(screen: &mut SeedScreen, options: GameOptions) -> String {
    drawn_with(screen, options, TRUE_COLOR, GlyphMode::Unicode)
}

fn drawn_with(
    screen: &mut SeedScreen,
    options: GameOptions,
    caps: crate::caps::TerminalCaps,
    mode: GlyphMode,
) -> String {
    let mut settings = Settings {
        game_options: options,
        ..Settings::default()
    };
    settings.glyph_mode = match mode {
        GlyphMode::Unicode => SettingGlyphMode::Unicode,
        GlyphMode::Ascii => SettingGlyphMode::Ascii,
        GlyphMode::Font => SettingGlyphMode::Font,
    };
    let theme = Theme::new(ThemeId::Dark, caps.color);
    let glyphs = Glyphs::new(mode);
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &caps,
        audio_status: AudioStatus::NoDevice,
        sound_styles: &[],
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: Instant::now(),
        font: FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("a test terminal");
    terminal
        .draw(|frame| screen.draw(frame, frame.area(), &ctx))
        .expect("the page is drawn");
    terminal.backend().to_string()
}

fn played_golf() -> Played {
    let record = |id, seed, outcome| GameRecord {
        id: GameId(id),
        variant: Variant::Golf,
        seed,
        options: DEFAULT,
        started_at_ms: id * 60_000,
        finished_at_ms: None,
        outcome: Some(outcome),
        elapsed_ms: Some(1_000),
        moves: Some(10),
        undo_allowed: true,
        proof: None,
        counters: GameCounters::default(),
    };
    Played::read(
        Ok(vec![
            record(1, 1, GameOutcome::Won),
            record(2, 2, GameOutcome::Abandoned),
            record(3, 12, GameOutcome::Won),
        ]),
        Zone::Utc,
        7,
    )
    .of_variant(Variant::Golf)
}

fn level_row(level: Difficulty, seed: u64, mark: DealMark, glyphs: &Glyphs) -> String {
    let level = t(level_title_key(level));
    let seed = seed.to_string();
    let label = tf(
        "menu.seed.level_seed",
        &[("level", level.as_ref()), ("seed", seed.as_str())],
    );
    format!("{} {label}", mark_sign(mark, glyphs))
}

#[test]
fn the_levels_mark_won_and_played_deals_with_a_legend_in_unicode_and_ascii() {
    for (caps, mode) in [(TRUE_COLOR, GlyphMode::Unicode), (PLAIN, GlyphMode::Ascii)] {
        let mut screen = SeedScreen::with_lookup(Variant::Golf, fake, played_golf());
        choose_levels(&mut screen);
        let page = drawn_with(&mut screen, DEFAULT, caps, mode);
        let glyphs = Glyphs::new(mode);
        let legend = tf(
            "menu.seed.levels_legend",
            &[("won", glyphs.proof_winnable), ("played", glyphs.entry_on)],
        );
        assert!(page.contains(&legend), "{mode:?}\n{page}");
        for (level, seed, mark) in [
            (Difficulty::VeryEasy, 1, DealMark::Won),
            (Difficulty::VeryEasy, 2, DealMark::Played),
            (Difficulty::Hard, 12, DealMark::Won),
        ] {
            let row = level_row(level, seed, mark, &glyphs);
            assert!(page.contains(&row), "{mode:?}: {row}\n{page}");
        }
        let unplayed = level_row(Difficulty::VeryEasy, 3, DealMark::Unplayed, &glyphs);
        assert!(page.contains(&unplayed), "{mode:?}: {unplayed}\n{page}");
    }
}

#[test]
fn an_empty_seed_list_does_not_name_enter() {
    let play = keyed(Nav::Select, &t("menu.footer.play"));
    let mut full = SeedScreen::with_lookup(Variant::Golf, fake, Played::default());
    choose_levels(&mut full);
    assert!(drawn(&mut full, DEFAULT).contains(&play));
    let mut empty = SeedScreen::with_lookup(Variant::Golf, |_, _| &[], Played::default());
    choose_levels(&mut empty);
    let page = drawn(&mut empty, DEFAULT);
    assert!(page.contains(t("menu.seed.levels_none").as_ref()), "{page}");
    assert!(!page.contains("Enter"), "{page}");
}

#[test]
fn refused_levels_do_not_name_enter() {
    let open = keyed(Nav::Select, &t("menu.footer.open"));
    let mut screen = SeedScreen::with_lookup(Variant::Golf, fake, Played::default());
    for _ in 0..3 {
        assert!(drawn(&mut screen, GOLF_WRAP).contains("Enter"));
        press_with(&mut screen, Nav::Down, GOLF_WRAP);
    }
    let refused = drawn(&mut screen, GOLF_WRAP);
    assert!(!refused.contains("Enter"), "{refused}");
    assert!(drawn(&mut screen, DEFAULT).contains(&open));
}
