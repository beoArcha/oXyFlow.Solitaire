//! Row-family invariants (P7-61): no silent Language label or description fallback, exhaustive
//! sub-enum coverage in canonical tabs, and single-source action/interface checks.

use std::collections::HashSet;

use oxysol_core::Variant;

use super::super::options::{Field, FontField, SoundField, Step};
use super::super::tab_fields::canonical_fields;
use super::changed;
use crate::i18n::{Locale, set_locale, t};
use crate::settings::{Aid, Settings};

const fn family_tag(field: Field) -> &'static str {
    match field {
        Field::Aid(_) => "aid",
        Field::Sound(_) => "sound",
        Field::GameOption(_) => "game_option",
        Field::Font(_) => "font",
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
        | Field::ReducedMotion
        | Field::AuraColour
        | Field::AuraStyle
        | Field::AuraSize
        | Field::Priority
        | Field::WinnableOnly
        | Field::ExportView
        | Field::ExportFormat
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
    assert_eq!(seen_ids.len(), 10, "the ten options: {seen_ids:?}");
    for font in FontField::ALL {
        assert!(canonical.contains(&Field::Font(font)), "missing {font:?}");
    }
}

#[test]
fn only_clear_history_and_player_are_actions_and_interface_change_tracks_with_interface_of() {
    for field in canonical_fields() {
        let opens = matches!(
            field,
            Field::ClearHistory | Field::Sound(SoundField::Player)
        );
        assert_eq!(field.is_action(), opens, "{field:?}");
    }
    let base = Settings::default();
    assert!(!base.is_interface_change(&base));
    assert!(changed(Field::Theme, &base, Step::Next).is_interface_change(&base));
    assert!(!changed(Field::Language, &base, Step::Next).is_interface_change(&base));
    assert!(
        !changed(Field::Sound(SoundField::MASTER), &base, Step::Previous)
            .is_interface_change(&base)
    );
}
