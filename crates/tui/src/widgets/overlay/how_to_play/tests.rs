//! Unit tests of the window's state, text and key handling. Drawing, the entry points and the
//! mouse are tested through the application in `render_tests.rs`.

use oxysol_core::{DrawCount, GameFamily, GameOptions, PyramidRules, SuitCount, Variant};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;

use super::content::{self, Kind, TEXT_WIDTH, VIEW_ROWS};
use super::*;
use crate::action::Screen;
use crate::game_ui::{family_ui, rules_name_key, variant_label_key, variant_ui::variant_ui};
use crate::i18n::{self, Locale};
use crate::input::{action_for_overlay_key, primary_key};
use crate::settings::WasteKey;

fn press(state: &mut HowToPlay, code: KeyCode) -> Option<Effect> {
    let key = KeyEvent::new(code, KeyModifiers::NONE);
    handle(
        state,
        &key,
        action_for_overlay_key(&key, Screen::Board).and_then(crate::action::Action::nav),
        Rect::new(0, 0, 100, 30),
    )
}

#[test]
fn every_variant_maps_to_the_page_of_its_game() {
    let cases = [
        (Variant::Klondike(DrawCount::Three), GameFamily::Klondike),
        (Variant::Spider(SuitCount::Two), GameFamily::Spider),
        (
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            GameFamily::FreeCell,
        ),
        (Variant::Pyramid(PyramidRules::Classic), GameFamily::Pyramid),
    ];
    for (variant, rules) in cases {
        assert_eq!(
            HowToPlay::for_variant(variant, GameOptions::DEFAULT),
            HowToPlay::new(rules)
        );
    }
    for variant in Variant::ALL {
        assert!(GameFamily::ALL.contains(&variant.family()), "{variant:?}");
    }
}

#[test]
fn switching_wraps_around_and_returns_to_the_top() {
    let mut state = HowToPlay::new(GameFamily::Klondike);
    state.scroll_by(5);
    state.switch(true);
    assert_eq!(state, HowToPlay::new(GameFamily::Spider));
    state.switch(false);
    state.switch(false);
    assert_eq!(state, HowToPlay::new(GameFamily::MonteCarlo));
    state.switch(true);
    assert_eq!(state.rules, GameFamily::Klondike);
}

#[test]
fn scrolling_stays_inside_the_text() {
    for rules in GameFamily::ALL {
        let mut state = HowToPlay::new(rules);
        assert!(state.max_scroll() > 0, "{rules:?} fits without scrolling");
        state.scroll_by(-3);
        assert_eq!(state.scroll, 0);
        state.scroll_by(10_000);
        assert_eq!(state.scroll, state.max_scroll());
        let rows = content::rows(rules).len();
        assert_eq!(usize::from(state.scroll) + VIEW_ROWS, rows);
        state.scroll_to(false);
        assert_eq!(state.scroll, 0);
        state.scroll_to(true);
        assert_eq!(state.scroll, state.max_scroll());
    }
}

#[test]
fn keys_scroll_switch_and_close() {
    let mut state = HowToPlay::new(GameFamily::Klondike);
    assert_eq!(press(&mut state, KeyCode::Down), None);
    assert_eq!(state.scroll, 1);
    assert_eq!(press(&mut state, KeyCode::Char('j')), None);
    assert_eq!(state.scroll, 2);
    assert_eq!(press(&mut state, KeyCode::Up), None);
    assert_eq!(press(&mut state, KeyCode::Char('k')), None);
    assert_eq!(state.scroll, 0);
    assert_eq!(press(&mut state, KeyCode::PageDown), None);
    assert_eq!(state.scroll, 19);
    assert_eq!(press(&mut state, KeyCode::PageUp), None);
    assert_eq!(state.scroll, 0);
    assert_eq!(press(&mut state, KeyCode::End), None);
    assert_eq!(state.scroll, state.max_scroll());
    assert_eq!(press(&mut state, KeyCode::Home), None);
    assert_eq!(state.scroll, 0);

    assert_eq!(press(&mut state, KeyCode::Right), None);
    assert_eq!(state.rules, GameFamily::Spider);
    assert_eq!(press(&mut state, KeyCode::Left), None);
    assert_eq!(press(&mut state, KeyCode::Left), None);
    assert_eq!(state.rules, GameFamily::MonteCarlo);
    assert_eq!(press(&mut state, KeyCode::Right), None);
    assert_eq!(state.rules, GameFamily::Klondike);

    for code in [KeyCode::Esc, KeyCode::Enter, KeyCode::Char(' ')] {
        assert_eq!(press(&mut state, code), Some(Effect::None), "{code:?}");
    }
    for code in [KeyCode::Char('h'), KeyCode::Char('?'), KeyCode::Char('i')] {
        assert_eq!(press(&mut state, code), None, "{code:?}");
    }
}

#[test]
fn every_row_fits_the_text_width_in_both_locales() {
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        for rules in GameFamily::ALL {
            for row in content::rows(rules) {
                let width = row.lead.chars().count() + row.text.chars().count();
                assert!(width <= TEXT_WIDTH, "{rules:?} {}: {width}", row.text);
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn every_page_is_written_in_both_locales_without_loose_placeholders() {
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        for rules in GameFamily::ALL {
            let rows = content::rows(rules);
            let headings = rows.iter().filter(|row| row.kind == Kind::Heading).count();
            assert_eq!(headings, 5, "{rules:?}");
            for row in &rows {
                let text = format!("{}{}", row.lead, row.text);
                assert!(!text.contains("rules."), "{locale:?} missing text: {text}");
                assert!(!text.contains('{'), "{locale:?} placeholder: {text}");
            }
            let key = rules_name_key(rules);
            assert_ne!(i18n::t(&key), key);
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn controls_list_the_keys_of_the_key_table() {
    for rules in GameFamily::ALL {
        let rows = content::rows(rules);
        let leads: Vec<&str> = rows
            .iter()
            .filter(|row| row.kind == Kind::Key)
            .map(|row| row.lead.trim_end())
            .collect();
        assert_eq!(
            leads.len(),
            family_ui(rules).page.controls.len(),
            "{rules:?}"
        );
        for control in family_ui(rules).page.controls {
            let keys = content::keys_of(control.actions);
            assert!(!keys.is_empty());
            assert!(leads.contains(&keys.as_str()), "{rules:?}: {keys}");
        }
    }
}

#[test]
fn control_keys_are_the_documented_defaults() {
    let rows = content::rows(GameFamily::Klondike);
    let leads: Vec<&str> = rows
        .iter()
        .filter(|row| row.kind == Kind::Key)
        .map(|row| row.lead.trim_end())
        .collect();
    for expected in [
        "Left/Right/Up/Down",
        "Enter / Space",
        "Esc",
        "s",
        "+/-",
        "a",
        "u / Ctrl+Z",
        "h",
    ] {
        assert!(leads.contains(&expected), "{expected} in {leads:?}");
    }
}

#[test]
fn only_games_with_a_stock_list_the_stock_key() {
    let has_stock_row = |rules: GameFamily| {
        content::rows(rules)
            .iter()
            .any(|row| row.kind == Kind::Key && row.lead.trim_end() == "s")
    };
    assert!(has_stock_row(GameFamily::Klondike));
    assert!(has_stock_row(GameFamily::Spider));
    assert!(has_stock_row(GameFamily::Pyramid));
    assert!(has_stock_row(GameFamily::MonteCarlo));
    assert!(!has_stock_row(GameFamily::FreeCell));
}

#[test]
fn the_scorpion_page_names_the_game_in_every_line_about_the_stock() {
    i18n::set_locale(Locale::EnUs);
    let page = *family_ui(GameFamily::Scorpion).page;
    let controls = page.controls.iter().map(|control| control.text);
    let lines: Vec<String> = [page.goal, page.layout, page.moves, page.tips]
        .concat()
        .into_iter()
        .chain(controls)
        .chain([page.controls_note])
        .map(|key| i18n::t(key).into_owned())
        .filter(|text| text.contains("stock"))
        .collect();
    assert!(!lines.is_empty());
    for line in lines {
        let named = line.contains("Scorpion and Wasp") || line.contains("Three Blind Mice");
        assert!(named, "{line}");
    }
}

#[test]
fn tips_name_the_current_keys_instead_of_hard_coded_ones() {
    let text: String = content::rows(GameFamily::Klondike)
        .iter()
        .map(|row| row.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let hint = primary_key(crate::action::BoardCommand::Hint).unwrap_or_default();
    assert!(text.contains(&format!("Press {hint} for a hint")), "{text}");
}

#[test]
fn the_winnable_check_is_listed_exactly_for_families_the_solver_models() {
    for family in GameFamily::ALL {
        let listed = family_ui(family).page.controls.iter().any(|control| {
            control.actions
                == [crate::action::Action::Board(
                    crate::action::BoardCommand::Winnable,
                )]
        });
        let variants: Vec<Variant> = Variant::ALL
            .into_iter()
            .filter(|variant| variant.family() == family)
            .collect();
        let modelled = !variants.is_empty()
            && variants
                .iter()
                .all(|variant| oxysol_core::solver::has_model(*variant));
        assert_eq!(listed, modelled, "{family:?}");
    }
}

#[test]
fn the_yukon_and_belle_lucie_pages_name_the_click_on_their_stock_or_redeal_slot() {
    i18n::set_locale(Locale::EnUs);
    let yukon = i18n::t(family_ui(GameFamily::Yukon).page.controls_note);
    assert!(yukon.contains("Australian Patience"), "{yukon}");
    assert!(yukon.contains("click the stock to draw"), "{yukon}");
    let belle = i18n::t(family_ui(GameFamily::BelleLucie).page.controls_note);
    assert!(
        belle.contains("Click the redeal slot to deal the fans again"),
        "{belle}"
    );
}

#[test]
fn wrapping_packs_words_and_splits_long_tokens() {
    assert_eq!(content::wrap("one two three", 7), vec!["one two", "three"]);
    assert_eq!(content::wrap("", 7), Vec::<String>::new());
    assert_eq!(
        content::wrap("a verylongword b", 4),
        vec!["a", "very", "long", "word", "b"]
    );
}

fn stock_texts(variant: Variant) -> Vec<String> {
    let mut texts = vec![i18n::t(variant_ui(variant).hint_key).into_owned()];
    for block in
        content::blocks_for_mode(variant.family(), GameOptions::DEFAULT, WasteKey::Automatic)
    {
        match block {
            content::Block::Heading(text)
            | content::Block::Paragraph(text)
            | content::Block::Bullet(text) => texts.push(text),
            content::Block::Controls { entries, note } => {
                texts.extend(entries.into_iter().map(|(_, text)| text));
                texts.push(note);
            }
        }
    }
    texts
}

fn stock_text_applies(text: &str, variant: Variant) -> bool {
    let names: Vec<(Variant, String)> = Variant::ALL
        .into_iter()
        .filter(|candidate| candidate.family() == variant.family())
        .map(|candidate| {
            (
                candidate,
                i18n::t(&variant_label_key(candidate)).into_owned(),
            )
        })
        .collect();
    let first_named = names
        .iter()
        .filter_map(|(candidate, label)| text.find(label).map(|at| (at, *candidate)))
        .min_by_key(|(at, _)| *at)
        .map(|(_, candidate)| candidate);
    first_named.is_none_or(|first| first == variant)
}

#[test]
fn rules_and_hints_never_ask_for_or_deny_a_stock() {
    i18n::set_locale(Locale::EnUs);
    for variant in Variant::ALL {
        for text in stock_texts(variant) {
            if !stock_text_applies(&text, variant) {
                continue;
            }
            let lower = text.to_lowercase();
            if variant.has_stock() {
                assert!(
                    !lower.contains("no stock"),
                    "{variant:?} denies its stock: {text}"
                );
            } else if lower.contains("stock") {
                assert!(
                    lower.contains("no stock"),
                    "{variant:?} asks for a stock it lacks: {text}"
                );
            }
        }
    }
}
