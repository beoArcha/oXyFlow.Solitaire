//! The seed pages keep the title in the first row and the key line in the last on every page,
//! and their content stands in the middle of the rows between them at every desktop size.

use oxysol_core::Variant;
use ratatui::crossterm::event::KeyCode;

use crate::game_ui::variant_label_key;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::settings::Settings;
use crate::storage::Outcome;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::test_support::{Harness, PLAIN};

const GAME: Variant = Variant::ALL[0];
const SIZES: [(u16, u16); 3] = [(100, 30), (130, 40), (200, 60)];
const HELP_KEY: &str = "help.action.help";

fn harness(locale: Locale, width: u16, height: u16) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            ..Settings::for_caps(&PLAIN)
        }),
        history: vec![HistoryRow::finished(1, GAME, 10, Outcome::Won, 60_000)],
        ..MemoryStorage::new()
    };
    Harness::with(storage, PLAIN, width, height)
}

fn game_title() -> String {
    let key = variant_label_key(GAME);
    let game = t(&key);
    tf("menu.seed.title_game", &[("game", game.as_ref())])
}

fn open_game_choice(h: &mut Harness) {
    h.open_menu_entry("new_game_from_seed");
}

fn open_options(h: &mut Harness) {
    open_game_choice(h);
    h.press(KeyCode::Enter);
}

fn open_typing(h: &mut Harness) {
    open_options(h);
    h.press(KeyCode::Enter);
}

fn open_played(h: &mut Harness) {
    open_options(h);
    h.press(KeyCode::Down);
    h.press(KeyCode::Enter);
}

fn open_levels(h: &mut Harness) {
    open_options(h);
    h.press(KeyCode::Up);
    h.press(KeyCode::Enter);
}

fn assert_title_on_first_row(lines: &[String], width: u16, title: &str) {
    let first = lines.first().map(String::as_str).unwrap_or_default();
    assert_eq!(first.trim(), title, "{}", lines.join("\n"));
    let byte = first.find(title).unwrap_or(0);
    let left = crate::text::width(&first[..byte]);
    let right = usize::from(width).saturating_sub(left + crate::text::width(title));
    assert!(
        left.abs_diff(right) <= 1,
        "{title:?} is not centred: {left} columns left, {right} right"
    );
}

fn assert_key_line_on_last_row(lines: &[String], height: u16) {
    let last = usize::from(height) - 1;
    let line = lines.get(last).map(String::as_str).unwrap_or_default();
    let help = t(HELP_KEY);
    assert!(line.contains(help.as_ref()), "{line:?}");
}

fn assert_frame(lines: &[String], width: u16, height: u16, title: &str, marker: &str) {
    assert_title_on_first_row(lines, width, title);
    assert_key_line_on_last_row(lines, height);
    assert!(
        lines.iter().any(|line| line.contains(marker)),
        "{marker:?} missing:\n{}",
        lines.join("\n")
    );
}

fn row_with(lines: &[String], needle: &str) -> usize {
    lines
        .iter()
        .position(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("{needle:?} missing:\n{}", lines.join("\n")))
}

fn assert_centred(lines: &[String], height: u16, prompt_row: usize, block_height: usize) {
    let above = prompt_row - 1;
    let bottom = prompt_row + block_height - 1;
    let below = usize::from(height) - bottom - 2;
    assert!(
        above.abs_diff(below) <= 1,
        "{above} rows above and {below} below:\n{}",
        lines.join("\n")
    );
}

#[test]
fn the_seed_pages_keep_their_title_on_the_first_row_and_the_key_line_on_the_last() {
    for (width, height) in SIZES {
        let mut h = harness(Locale::EnUs, width, height);
        open_game_choice(&mut h);
        let choose = t("menu.seed.choose_game").into_owned();
        assert_frame(&h.lines(), width, height, &choose, &choose);

        h.press(KeyCode::Enter);
        let title = game_title();
        let options = t("menu.seed.options_prompt").into_owned();
        assert_frame(&h.lines(), width, height, &title, &options);

        h.press(KeyCode::Enter);
        let typing = t("menu.seed.prompt").into_owned();
        assert_frame(&h.lines(), width, height, &title, &typing);

        h.press(KeyCode::Esc);
        h.press(KeyCode::Down);
        h.press(KeyCode::Enter);
        let played = t("menu.seed.played_prompt").into_owned();
        assert_frame(&h.lines(), width, height, &title, &played);

        h.press(KeyCode::Esc);
        h.press(KeyCode::Up);
        h.press(KeyCode::Enter);
        let levels = t("menu.seed.levels_prompt").into_owned();
        assert_frame(&h.lines(), width, height, &title, &levels);
    }
}

#[test]
fn every_seed_page_keeps_the_title_in_place_at_100_by_30_in_every_locale() {
    for locale in Locale::offered() {
        let mut h = harness(locale, 100, 30);
        open_game_choice(&mut h);
        let choose = t("menu.seed.choose_game").into_owned();
        assert_frame(&h.lines(), 100, 30, &choose, &choose);

        h.press(KeyCode::Enter);
        let title = game_title();
        let options = t("menu.seed.options_prompt").into_owned();
        assert_frame(&h.lines(), 100, 30, &title, &options);

        h.press(KeyCode::Enter);
        let typing = t("menu.seed.prompt").into_owned();
        assert_frame(&h.lines(), 100, 30, &title, &typing);

        h.press(KeyCode::Esc);
        h.press(KeyCode::Down);
        h.press(KeyCode::Enter);
        let played = t("menu.seed.played_prompt").into_owned();
        assert_frame(&h.lines(), 100, 30, &title, &played);

        h.press(KeyCode::Esc);
        h.press(KeyCode::Up);
        h.press(KeyCode::Enter);
        let levels = t("menu.seed.levels_prompt").into_owned();
        assert_frame(&h.lines(), 100, 30, &title, &levels);
        set_locale(Locale::EnUs);
    }
}

#[test]
fn the_seed_pages_centre_their_content_at_every_size() {
    let levels = super::seed_levels::entries(GAME, oxysol_core::curated::seeds).len();
    for (width, height) in SIZES {
        let title = game_title();

        let mut h = harness(Locale::EnUs, width, height);
        open_options(&mut h);
        let lines = h.lines();
        let marker = t("menu.seed.options_prompt").into_owned();
        assert_frame(&lines, width, height, &title, &marker);
        let row = row_with(&lines, &marker);
        assert_centred(&lines, height, row, 4 + 4);

        let mut h = harness(Locale::EnUs, width, height);
        open_typing(&mut h);
        let lines = h.lines();
        let marker = t("menu.seed.prompt").into_owned();
        assert_frame(&lines, width, height, &title, &marker);
        let row = row_with(&lines, &marker);
        assert_centred(&lines, height, row, 5);

        let mut h = harness(Locale::EnUs, width, height);
        open_played(&mut h);
        let lines = h.lines();
        let marker = t("menu.seed.played_prompt").into_owned();
        assert_frame(&lines, width, height, &title, &marker);
        let row = row_with(&lines, &marker);
        assert_centred(&lines, height, row, 1 + 4);

        let mut h = harness(Locale::EnUs, width, height);
        open_levels(&mut h);
        let lines = h.lines();
        let marker = t("menu.seed.levels_prompt").into_owned();
        assert_frame(&lines, width, height, &title, &marker);
        let row = row_with(&lines, &marker);
        assert_centred(&lines, height, row, levels + 4);
    }
}
