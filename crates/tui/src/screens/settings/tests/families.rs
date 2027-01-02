//! Row-family invariants: no silent Language label or description fallback, exhaustive
//! sub-enum coverage in canonical tabs, and single-source action/interface checks.

use std::collections::HashSet;

use oxysol_core::Variant;

use super::super::options::{Field, FontField, SoundField};
use super::super::tab_fields::canonical_fields;
use crate::i18n::{Locale, set_locale, t};
use crate::settings::Aid;

const fn family_tag(field: Field) -> &'static str {
    match field {
        Field::Aid(_) => "aid",
        Field::Sound(_) => "sound",
        Field::GameOption(_) => "game_option",
        Field::Font(_) => "font",
        Field::Season(_) => "season",
        Field::Language
        | Field::Colors
        | Field::FullScreen
        | Field::WindowSize
        | Field::LowVision
        | Field::Theme
        | Field::ColorVision
        | Field::CardBack
        | Field::CardFace
        | Field::FourColorDeck
        | Field::TableColour
        | Field::TableFeel
        | Field::FrontStyle
        | Field::BackStyle
        | Field::Glyphs
        | Field::ConsoleFont
        | Field::CardSize
        | Field::InterfaceSize
        | Field::MousePointer
        | Field::ReducedMotion
        | Field::AuraColour
        | Field::AuraStyle
        | Field::AuraSize
        | Field::Priority
        | Field::WinnableOnly
        | Field::WrongDrop
        | Field::CarryNavigation
        | Field::ExportView
        | Field::ExportFormat
        | Field::ResetAll
        | Field::ClearHistory => "standalone",
    }
}

#[test]
fn every_row_has_its_own_label_and_non_language_description() {
    let mut labels = HashSet::new();
    for field in canonical_fields() {
        assert!(!family_tag(field).is_empty());
        let label = field.label_key();
        let desc = field.description_key();
        assert!(
            labels.insert(label),
            "duplicate label_key for {field:?}: {label}"
        );
        if field != Field::Language {
            assert_ne!(
                label, "settings.row.language",
                "{field:?} fell back to Language label"
            );
            assert_ne!(
                desc, "settings.desc.language",
                "{field:?} fell back to Language description"
            );
        }
    }

    for locale in Locale::offered() {
        set_locale(locale);
        for field in canonical_fields() {
            let label = field.label_key();
            let desc = field.description_key();
            assert_ne!(t(label), label, "{locale:?} {field:?}");
            assert_ne!(t(desc), desc, "{locale:?} {field:?}");
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn every_sub_enum_member_appears_in_canonical_tabs() {
    let canonical: HashSet<Field> = canonical_fields().collect();
    for aid in Aid::ALL {
        assert!(canonical.contains(&Field::Aid(aid)), "missing {aid:?}");
    }
    for sound in SoundField::ALL {
        assert!(
            canonical.contains(&Field::Sound(sound)),
            "missing {sound:?}"
        );
    }
    let mut seen_ids = Vec::new();
    for variant in Variant::ALL {
        for def in variant.rules().options() {
            if !seen_ids.contains(&def.id) {
                seen_ids.push(def.id);
                assert!(
                    canonical.contains(&Field::GameOption(def.id)),
                    "missing {:?}",
                    def.id
                );
            }
        }
    }
    assert_eq!(seen_ids.len(), 12, "the twelve options: {seen_ids:?}");
    for font in FontField::ALL {
        assert!(canonical.contains(&Field::Font(font)), "missing {font:?}");
    }
}

#[test]
fn only_reset_clear_history_and_player_are_actions() {
    for field in canonical_fields() {
        let opens = matches!(
            field,
            Field::ResetAll | Field::ClearHistory | Field::Sound(SoundField::Player)
        );
        assert_eq!(field.is_action(), opens, "{field:?}");
    }
}
