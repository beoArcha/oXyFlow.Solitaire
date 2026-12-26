//! The Gameplay tab: the board aids, the game options and clearing the history, with the two look
//! aids (aura and target marks) on Cards.

use ratatui::crossterm::event::KeyCode;

use oxysol_core::OptionId;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::{
    bare, canonical_tab, fitting_size, focus_in_tab, line_of, open_settings, switch_to_tab,
};
use crate::i18n::{Locale, set_locale, t};
use crate::screens::Effect;
use crate::settings::{Aid, Settings};

fn aid_of(field: Field) -> Option<Aid> {
    match field {
        Field::Aid(aid) => Some(aid),
        _ => None,
    }
}

#[test]
fn the_aid_rows_and_then_the_game_options_sit_in_their_tabs_in_this_order() {
    let cards_aids: Vec<Aid> = Tab::Cards
        .fields()
        .iter()
        .copied()
        .filter_map(aid_of)
        .collect();
    let gameplay = Tab::Gameplay.fields();
    let gameplay_aids: Vec<Aid> = gameplay.iter().copied().filter_map(aid_of).collect();
    let all: Vec<Aid> = cards_aids.into_iter().chain(gameplay_aids).collect();
    assert_eq!(all, Aid::ALL);
    assert_eq!(gameplay.first(), Some(&Field::Aid(Aid::GuidePanel)));
    let game_options = [
        Field::Aid(Aid::QuickMove),
        Field::Aid(Aid::WasteKey),
        Field::Aid(Aid::NoMovesDialog),
        Field::Aid(Aid::HintKnowledge),
        Field::Aid(Aid::StockMemory),
        Field::Aid(Aid::BestMove),
        Field::WinnableOnly,
        Field::ExportView,
        Field::ExportFormat,
        Field::GameOption(OptionId::KlondikePasses),
        Field::GameOption(OptionId::KlondikeAnyEmpty),
        Field::GameOption(OptionId::SpiderDealEmpty),
        Field::GameOption(OptionId::FreeCellCells),
        Field::GameOption(OptionId::GolfWrap),
        Field::GameOption(OptionId::GolfKingStops),
        Field::GameOption(OptionId::TriPeaksNoWrap),
        Field::GameOption(OptionId::CanfieldDrawOne),
        Field::GameOption(OptionId::CanfieldPartialMove),
        Field::GameOption(OptionId::BelleLucieMerci),
        Field::ClearHistory,
    ];
    assert!(gameplay.ends_with(&game_options));
    assert!(
        Tab::Screen
            .fields()
            .iter()
            .copied()
            .all(|field| aid_of(field).is_none())
    );
}

#[test]
fn the_gameplay_tab_is_named_in_both_locales_and_the_old_board_heading_is_gone() {
    let mut h = open_settings();
    let (width, height) = fitting_size();
    h.resize(width, height);
    switch_to_tab(&mut h, Tab::Gameplay);
    let text = h.text();
    assert!(text.contains("[Gameplay]"), "{text}");
    assert!(!text.contains("Board"), "{text}");
    h.app.apply(Effect::Apply(Settings {
        locale: Locale::PlPl,
        ..Settings::default()
    }));
    assert!(h.text().contains("[Rozgrywka]"), "{}", h.text());
    set_locale(Locale::EnUs);
}

#[test]
fn every_aid_row_switches_by_key_and_by_click_and_is_saved() {
    for aid in Aid::ALL {
        let expected = aid.toggled(&Settings::default().aids());
        let mut h = open_settings();
        h.resize(140, 40);
        let field = Field::Aid(aid);
        let tab = canonical_tab(field);
        focus_in_tab(&mut h, tab, field);
        h.press(KeyCode::Enter);
        assert_eq!(h.app.settings().aids(), expected, "{aid:?} by key");
        let saved = h.storage.borrow().settings.clone();
        assert!(saved.is_some_and(|s| s.aids() == expected), "{aid:?} saved");
        h.press(KeyCode::Left);
        assert_eq!(
            h.app.settings().aids(),
            Settings::default().aids(),
            "{aid:?}"
        );

        let label = t(aid.label_key()).into_owned();
        let Some((column, row)) = h.find(&format!("{label} .")) else {
            panic!("{label} is not drawn");
        };
        h.click(column + 1, row);
        assert_eq!(h.app.settings().aids(), expected, "{aid:?} by click");
    }
}

#[test]
fn the_focused_aid_row_is_explained_in_every_locale() {
    let mut h = open_settings();
    for locale in Locale::offered() {
        h.app.apply(Effect::Apply(Settings {
            locale,
            ..Settings::default()
        }));
        for aid in Aid::ALL {
            let field = Field::Aid(aid);
            focus_in_tab(&mut h, canonical_tab(field), field);
            let text = h.text();
            assert!(
                crate::test_support::contains_wrapped(&text, t(aid.description_key()).as_ref()),
                "{locale:?} {aid:?}"
            );
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_gameplay_tab_has_the_no_moves_dialog_row_and_it_steps() {
    let mut h = open_settings();
    h.resize(140, 46);
    switch_to_tab(&mut h, Tab::Gameplay);
    assert!(bare(&line_of(&mut h, "No moves dialog")).ends_with("On"));
    focus_in_tab(&mut h, Tab::Gameplay, Field::Aid(Aid::NoMovesDialog));
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().no_moves_dialog);
    assert!(bare(&line_of(&mut h, "No moves dialog")).ends_with("Off"));
    let saved = h.storage.borrow().settings.clone();
    assert!(saved.is_some_and(|s| !s.no_moves_dialog));
}

#[test]
fn target_marks_and_the_moves_panel_have_their_own_rows() {
    let mut h = open_settings();
    h.resize(140, 46);
    switch_to_tab(&mut h, Tab::Cards);
    assert!(bare(&line_of(&mut h, "Target marks")).ends_with("On"));
    switch_to_tab(&mut h, Tab::Gameplay);
    assert!(bare(&line_of(&mut h, "Possible moves panel")).ends_with("Off"));
    focus_in_tab(&mut h, Tab::Cards, Field::Aid(Aid::TargetMarks));
    h.press(KeyCode::Enter);
    assert!(!h.app.settings().target_marks);
    assert!(bare(&line_of(&mut h, "Target marks")).ends_with("Off"));
}
