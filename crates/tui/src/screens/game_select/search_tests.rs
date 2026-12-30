use oxysol_core::{GameFamily, Variant};
use ratatui::crossterm::event::KeyCode;

use crate::action::GameSelectCommand;
use crate::action::Screen;
use crate::effect::Effect;
use crate::game_ui::{family_title_key, variant_label_key};
use crate::i18n::t;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::widgets::controls::keys::keyed;

fn label_of(variant: Variant) -> String {
    t(&variant_label_key(variant)).into_owned()
}

fn select() -> Harness {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    h
}

fn type_text(h: &mut Harness, text: &str) {
    for c in text.chars() {
        h.type_char(c);
    }
}

fn shown(h: &mut Harness) -> Vec<Variant> {
    let lines = h.lines();
    Variant::ALL
        .into_iter()
        .filter(|variant| {
            let label = label_of(*variant);
            lines.iter().any(|line| line.trim_end().ends_with(&label))
        })
        .collect()
}

fn focused_label(h: &mut Harness) -> Option<String> {
    h.app.game_select_focused_variant().map(label_of)
}

#[test]
fn turkish_search_matches_the_dotted_capital_but_not_the_dotless_one() {
    use oxysol_core::{Catalog, SuitCount};

    use super::rows::{build, items};

    crate::i18n::set_locale(crate::i18n::Locale::TrTr);
    let spider = Variant::Spider(SuitCount::One);
    let dotted = items(&build(Catalog::STANDARD, &[], &[], "SPİDER"));
    let dotless = items(&build(Catalog::STANDARD, &[], &[], "SPIDER"));
    crate::i18n::set_locale(crate::i18n::Locale::EnUs);
    assert!(dotted.contains(&spider), "{dotted:?}");
    assert!(!dotless.contains(&spider), "{dotless:?}");
}

/// The search field while no text can be typed: a button.
pub(super) fn closed_search_field() -> String {
    let word = t("menu.search.label");
    let label = keyed(GameSelectCommand::Search, &word);
    format!("[ {label} ]")
}

fn first_word(variant: Variant) -> String {
    label_of(variant)
        .split([' ', ','])
        .next()
        .unwrap_or_default()
        .to_lowercase()
}

#[test]
fn the_slash_key_opens_the_search_field() {
    let mut h = select();
    assert!(h.text().contains(&closed_search_field()));
    h.type_char('/');
    assert!(h.text().contains(&t("menu.footer.clear").into_owned()));
    assert!(h.app.settings().favourites.is_empty());
}

#[test]
fn typing_filters_the_list_by_game_name_and_variant() {
    let mut h = select();
    h.type_char('/');
    let word = first_word(Variant::ALL[0]);
    type_text(&mut h, &word);
    let expected: Vec<Variant> = Variant::ALL
        .into_iter()
        .filter(|variant| label_of(*variant).to_lowercase().contains(&word))
        .collect();
    assert_eq!(shown(&mut h), expected);
    assert!(!expected.is_empty());
    let narrow = label_of(Variant::ALL[0]).to_lowercase();
    type_text(&mut h, &narrow[word.len()..]);
    assert_eq!(shown(&mut h), vec![Variant::ALL[0]]);
}

#[test]
fn letters_that_are_shortcuts_are_typed_while_the_search_is_open() {
    let mut h = select();
    h.type_char('/');
    type_text(&mut h, "fu");
    assert!(h.app.settings().favourites.is_empty());
    assert!(h.app.settings().undo_allowed);
    assert!(h.text().contains(": fu_"));
}

#[test]
fn the_search_ignores_case_and_headings_without_matches_disappear() {
    let mut h = select();
    h.type_char('/');
    let word = first_word(Variant::ALL[0]).to_uppercase();
    type_text(&mut h, &word);
    assert!(!shown(&mut h).is_empty());
    let text = h.text();
    let family_titles: Vec<String> = GameFamily::ALL
        .into_iter()
        .map(|family| {
            let key = family_title_key(family);
            t(&key).into_owned()
        })
        .collect();
    let drawn = family_titles
        .iter()
        .filter(|title| text.contains(title.as_str()))
        .count();
    assert_eq!(drawn, 1);
}

#[test]
fn a_search_without_a_match_says_so_and_enter_starts_nothing() {
    let mut h = select();
    h.type_char('/');
    type_text(&mut h, "zzzz");
    assert!(shown(&mut h).is_empty());
    assert!(h.text().contains("No game matches: zzzz"));
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
}

#[test]
fn backspace_widens_the_filter_again() {
    let mut h = select();
    let initial = shown(&mut h);
    h.type_char('/');
    type_text(&mut h, "zz");
    assert!(shown(&mut h).is_empty());
    h.press(KeyCode::Backspace);
    h.press(KeyCode::Backspace);
    assert_eq!(shown(&mut h), initial);
}

#[test]
fn the_first_escape_clears_the_search_and_the_second_leaves() {
    let mut h = select();
    let initial = shown(&mut h);
    h.type_char('/');
    type_text(&mut h, "zzzz");
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert_eq!(shown(&mut h), initial);
    assert!(h.text().contains(&closed_search_field()));
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn an_empty_open_search_also_closes_with_the_first_escape() {
    let mut h = select();
    h.type_char('/');
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn enter_starts_the_first_match() {
    let mut h = select();
    let target = Variant::ALL[Variant::ALL.len() - 1];
    h.type_char('/');
    type_text(&mut h, &label_of(target));
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(|s| s.variant()), Some(target));
}

#[test]
fn the_arrow_keys_move_inside_the_filtered_list() {
    let mut h = select();
    h.type_char('/');
    let word = first_word(Variant::ALL[0]);
    type_text(&mut h, &word);
    let matches: Vec<Variant> = Variant::ALL
        .into_iter()
        .filter(|variant| label_of(*variant).to_lowercase().contains(&word))
        .collect();
    h.press(KeyCode::Down);
    let second = matches.get(1).copied().unwrap_or(matches[0]);
    assert_eq!(focused_label(&mut h), Some(label_of(second)));
}

#[test]
fn a_click_on_the_field_opens_the_search_and_a_click_on_a_match_starts_it() {
    let mut h = select();
    let field = closed_search_field();
    let (column, row) = h.find(&field).unwrap_or_default();
    h.click(column + 2, row);
    assert!(h.text().contains(&t("menu.footer.clear").into_owned()));
    let target = Variant::ALL[Variant::ALL.len() - 1];
    type_text(&mut h, &label_of(target));
    let needle = format!(" {} ", label_of(target));
    let (column, row) = h.find(&needle).unwrap_or_default();
    h.click(column + 1, row);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(|s| s.variant()), Some(target));
}

#[test]
fn a_favourite_set_by_click_inside_a_search_keeps_the_filter_and_the_focus() {
    let mut h = select();
    h.type_char('/');
    let target = Variant::ALL[Variant::ALL.len() - 1];
    type_text(&mut h, &label_of(target));
    let needle = format!(" {} ", label_of(target));
    let (column, row) = h.find(&needle).unwrap_or_default();
    h.click(column.saturating_sub(3), row);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert_eq!(h.app.settings().favourites, vec![target]);
    assert_eq!(shown(&mut h), vec![target]);
    assert_eq!(focused_label(&mut h), Some(label_of(target)));
}

#[test]
fn escape_keeps_the_focused_game_so_that_f_can_mark_it() {
    let mut h = select();
    h.type_char('/');
    let target = Variant::ALL[Variant::ALL.len() - 1];
    type_text(&mut h, &label_of(target));
    h.press(KeyCode::Esc);
    assert_eq!(focused_label(&mut h), Some(label_of(target)));
    h.type_char('f');
    assert_eq!(h.app.settings().favourites, vec![target]);
}

#[test]
fn the_shortcuts_work_again_when_the_focus_leaves_the_field() {
    let mut h = select();
    h.type_char('/');
    h.press(KeyCode::Tab);
    h.type_char('u');
    assert!(!h.app.settings().undo_allowed);
}

fn row_of(h: &mut Harness, needle: &str) -> usize {
    let lines = h.lines();
    lines
        .iter()
        .position(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("{needle:?} is not drawn in {lines:?}"))
}

#[test]
fn typing_in_the_search_keeps_the_title_and_the_field_in_place() {
    for (width, height) in [(100, 30), (130, 40)] {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, width, height);
        h.app.apply(Effect::Goto(Screen::GameSelect));
        let title = t("common.select.title").into_owned();
        let field = t("menu.search.label").into_owned();
        let title_row = row_of(&mut h, &title);
        let field_row = row_of(&mut h, &field);
        let before = h.lines();
        h.type_char('/');
        assert_eq!(row_of(&mut h, &title), title_row, "{width}x{height}");
        assert_eq!(row_of(&mut h, &field), field_row, "{width}x{height}");
        for letter in "klondike".chars() {
            h.type_char(letter);
            assert_eq!(
                row_of(&mut h, &title),
                title_row,
                "{width}x{height}: {letter}"
            );
            assert_eq!(
                row_of(&mut h, &field),
                field_row,
                "{width}x{height}: {letter}"
            );
        }
        for _ in 0.."klondike".len() {
            h.press(KeyCode::Backspace);
            assert_eq!(row_of(&mut h, &title), title_row, "{width}x{height}");
            assert_eq!(row_of(&mut h, &field), field_row, "{width}x{height}");
        }
        h.press(KeyCode::Esc);
        assert_eq!(
            h.lines(),
            before,
            "{width}x{height}: clearing the search does not restore the layout"
        );
    }
}

#[test]
fn the_search_works_in_the_games_of_a_seed() {
    let mut h = Harness::starting_at_seed(7);
    let initial = shown(&mut h);
    h.type_char('/');
    type_text(&mut h, "zzzz");
    assert!(shown(&mut h).is_empty());
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert_eq!(shown(&mut h), initial);
    h.press(KeyCode::Esc);
    assert!(!h.text().contains(&t("menu.search.label").into_owned()));
}

#[test]
fn ctrl_f_toggles_favourite_while_typing_and_shows_in_hints() {
    use ratatui::crossterm::event::{KeyEvent, KeyModifiers};

    let mut h = select();
    let target = Variant::ALL[Variant::ALL.len() - 1];
    let name = label_of(target);
    h.type_char('/');
    type_text(&mut h, &name);
    let hint = crate::widgets::controls::keys::labelled("Ctrl+F", &t("menu.footer.favorite"));
    assert!(h.text().contains(&hint), "{}", h.text());
    let ctrl_f = KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL);
    h.send(crate::input::Input::Key(ctrl_f));
    assert_eq!(h.app.settings().favourites, vec![target]);
    assert_eq!(shown(&mut h), vec![target]);
    assert_eq!(focused_label(&mut h), Some(name.clone()));
    h.send(crate::input::Input::Key(ctrl_f));
    assert!(h.app.settings().favourites.is_empty());
    assert_eq!(shown(&mut h), vec![target]);
    assert_eq!(focused_label(&mut h), Some(name.clone()));
    h.press(KeyCode::Esc);
    let outside_hint = crate::widgets::controls::keys::labelled("f", &t("menu.footer.favorite"));
    assert!(h.text().contains(&outside_hint), "{}", h.text());
    h.type_char('f');
    assert_eq!(h.app.settings().favourites, vec![target]);
}

#[test]
fn starting_a_game_from_search_empties_and_closes_search_keeping_menu_state() {
    use crate::settings::{GameGroup, Settings};

    let favourite = Variant::ALL[0];
    let target = Variant::ALL[Variant::ALL.len() - 1];
    let folded = GameGroup::Family(target.family());
    let storage = MemoryStorage {
        settings: Some(Settings {
            favourites: vec![favourite],
            folded_families: vec![folded],
            undo_allowed: false,
            winnable_only: false,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Goto(Screen::GameSelect));
    h.type_char('/');
    type_text(&mut h, &label_of(target));
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    h.app.apply(Effect::Goto(Screen::GameSelect));
    assert!(h.text().contains(&closed_search_field()), "{}", h.text());
    assert_eq!(h.app.settings().favourites, vec![favourite]);
    assert_eq!(h.app.settings().folded_families, vec![folded]);
    assert!(!h.app.settings().undo_allowed);
    assert!(!h.app.settings().winnable_only);
}

#[test]
fn starting_a_game_by_mouse_from_search_empties_and_closes_search() {
    let mut h = select();
    let target = Variant::ALL[Variant::ALL.len() - 1];
    h.type_char('/');
    type_text(&mut h, &label_of(target));
    let needle = format!(" {} ", label_of(target));
    let (column, row) = h.find(&needle).unwrap_or_default();
    h.click(column + 1, row);
    assert_eq!(h.app.screen(), Screen::Board);
    h.app.apply(Effect::Goto(Screen::GameSelect));
    assert!(h.text().contains(&closed_search_field()), "{}", h.text());
}

#[test]
fn cancelling_start_over_saved_game_keeps_the_search_open() {
    use oxysol_core::{DrawCount, Move, Session};

    use crate::storage::memory::SavedDeals;
    use crate::storage::{GameId, SavedGame};

    let target = Variant::Klondike(DrawCount::One);
    let mut session = Session::new(target, 7);
    assert_eq!(session.apply(Move::Stock), Ok(()));
    let storage = MemoryStorage {
        saved: SavedDeals::with_game(SavedGame {
            id: GameId(1),
            record: session.record(),
            elapsed_ms: 4_000,
            undo_allowed: true,
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::starting_with(storage, None, Some(99), None);
    let name = label_of(target);
    h.type_char('/');
    type_text(&mut h, &name);
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_some());
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(h.text().contains(&format!("{name}_")), "{}", h.text());
}

#[test]
fn cancelling_winnable_search_keeps_the_search_open() {
    use crate::settings::Settings;

    let storage = MemoryStorage {
        settings: Some(Settings {
            winnable_only: true,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Goto(Screen::GameSelect));
    let target = Variant::Klondike(oxysol_core::DrawCount::One);
    let name = label_of(target);
    h.type_char('/');
    type_text(&mut h, &name);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert!(h.text().contains(&format!("{name}_")), "{}", h.text());
}
