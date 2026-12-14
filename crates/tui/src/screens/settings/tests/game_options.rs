//! The game option rows of the Gameplay tab (P6-06): every row fits at 100 by 30 in every offered
//! locale with its label and value, and a key on the focused row changes the option.

use ratatui::crossterm::event::KeyCode;

use oxysol_core::{GameOptions, OptionDef, OptionId, Variant};

use super::super::options::{Field, Step};
use super::super::tabs::Tab;
use super::{bare, changed, focus_in_tab, line_of, open_settings, value};
use crate::i18n::{Locale, set_locale, t};
use crate::screens::Effect;
use crate::settings::Settings;

fn all_option_defs() -> Vec<&'static OptionDef> {
    let mut defs: Vec<&'static OptionDef> = Vec::new();
    for variant in Variant::ALL {
        for def in variant.rules().options() {
            if !defs.iter().any(|seen| seen.id == def.id) {
                defs.push(def);
            }
        }
    }
    defs
}

const ROWS: [OptionId; 7] = [
    OptionId::KlondikePasses,
    OptionId::KlondikeAnyEmpty,
    OptionId::SpiderDealEmpty,
    OptionId::FreeCellCells,
    OptionId::GolfWrap,
    OptionId::GolfKingStops,
    OptionId::TriPeaksNoWrap,
];

#[test]
fn every_game_option_row_shows_its_label_and_value_at_100_by_30_in_every_locale() {
    let mut h = open_settings();
    h.resize(100, 30);
    for locale in Locale::offered() {
        h.app.apply(Effect::Apply(Settings {
            locale,
            ..Settings::default()
        }));
        for option in ROWS {
            let field = Field::GameOption(option);
            focus_in_tab(&mut h, Tab::Gameplay, field);
            let label = t(field.label_key()).into_owned();
            let line = line_of(&mut h, &label);
            assert!(!line.is_empty(), "{locale:?} {field:?}: row not shown");
            let value =
                crate::screens::option_ui::value_text(option, &Settings::default().game_options);
            assert!(
                bare(&line).ends_with(&value),
                "{locale:?} {field:?}: {line}"
            );
            assert!(line.chars().count() <= 100, "{locale:?} {field:?}");
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn right_on_a_game_option_row_changes_that_option_for_the_next_game() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Gameplay, Field::GameOption(OptionId::GolfWrap));
    h.press(KeyCode::Right);
    assert!(h.app.settings().game_options.golf_wrap);
    let line = line_of(
        &mut h,
        &t(Field::GameOption(OptionId::GolfWrap).label_key()),
    );
    assert!(
        line.contains(t("settings.game_option.adjacent").as_ref()),
        "{line}"
    );
    focus_in_tab(
        &mut h,
        Tab::Gameplay,
        Field::GameOption(OptionId::KlondikePasses),
    );
    h.press(KeyCode::Right);
    assert_eq!(
        h.app.settings().game_options.klondike_passes,
        oxysol_core::StockPasses::Three
    );
    focus_in_tab(
        &mut h,
        Tab::Gameplay,
        Field::GameOption(OptionId::FreeCellCells),
    );
    h.press(KeyCode::Right);
    assert_eq!(
        h.app.settings().game_options.freecell_cells,
        oxysol_core::FreeCellCells::Three
    );
}

#[test]
fn every_game_option_steps_next_and_previous_over_all_values_with_wrap() {
    let defs = all_option_defs();
    assert_eq!(
        defs.iter().map(|def| def.id).collect::<Vec<_>>(),
        ROWS.to_vec(),
        "the seven options in Variant::ALL order"
    );
    for def in defs {
        let field = Field::GameOption(def.id);
        let count = def.values.as_strs().len();
        let mut settings = Settings::default();
        let mut seen_texts = vec![value(field, &settings)];
        for index in 1..count {
            settings = changed(field, &settings, Step::Next);
            assert_eq!(
                def.index(&settings.game_options),
                index,
                "{:?} next to {index}",
                def.id
            );
            for other in all_option_defs() {
                if other.id != def.id {
                    assert_eq!(
                        other.index(&settings.game_options),
                        0,
                        "{:?} changed by {:?}",
                        other.id,
                        def.id
                    );
                }
            }
            seen_texts.push(value(field, &settings));
        }
        assert_eq!(
            seen_texts
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            count,
            "{:?} value texts differ: {seen_texts:?}",
            def.id
        );
        settings = changed(field, &settings, Step::Next);
        assert_eq!(
            settings.game_options,
            GameOptions::DEFAULT,
            "{:?} wraps forward to the default",
            def.id
        );
        let wrapped = changed(field, &Settings::default(), Step::Previous);
        assert_eq!(
            def.index(&wrapped.game_options),
            count - 1,
            "{:?} wraps backward to the last value",
            def.id
        );
        assert_eq!(
            changed(field, &wrapped, Step::Next).game_options,
            GameOptions::DEFAULT,
            "{:?}",
            def.id
        );
        assert_eq!(
            changed(field, &settings, Step::Previous).game_options,
            wrapped.game_options,
            "{:?}",
            def.id
        );
    }
}
