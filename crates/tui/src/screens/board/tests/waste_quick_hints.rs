//! Hints, guide, help and quick-move setting coverage for `e` (`Action::WasteQuickMove`, O-110).

use oxysol_core::{DrawCount, PileRef, PyramidRules, SuitCount, Variant, YukonRules};

use super::footer::board_game;
use super::waste_quick::{KLONDIKE_ONE, find_playable_waste};
use super::*;
use crate::Modal;
use crate::action::BoardCommand;
use crate::audio::SoundCue;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::primary_key;
use crate::layout::InterfaceSize;
use crate::screens::board::status;
use crate::settings::{CardSizeSetting, Settings};
use crate::test_support::both_panels;

fn game_in(locale: Locale, variant: Variant, seed: u64, size: (u16, u16)) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            moves_panel: false,
            ..Settings::default()
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, size.0, size.1);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(seed),
        undo_allowed: true,
    });
    set_locale(locale);
    h.lines();
    h
}

fn set_quick_move(h: &mut Harness, quick_move: bool) {
    h.app.apply(Effect::Apply(Settings {
        quick_move,
        ..h.app.settings().clone()
    }));
    h.lines();
}

fn waste_do_texts() -> [String; 2] {
    let key = primary_key(BoardCommand::WasteQuickMove).unwrap_or_default();
    [
        tf("board.action.waste_quick", &[("key", &key)]),
        tf("board.action.waste_quick_foundation", &[("key", &key)]),
    ]
}

#[test]
fn golf_has_no_waste_quick_move_because_cards_never_leave_the_waste() {
    let mut h = game_in(Locale::EnUs, Variant::Golf, 5, (140, 40));
    let before = (moves_made(&h), pile_len(&h, PileRef::Waste));
    assert!(pile_len(&h, PileRef::Waste) > 0);
    h.type_char('e');
    assert_eq!((moves_made(&h), pile_len(&h, PileRef::Waste)), before);
    assert_eq!(status(&h), Some(status::NO_TARGETS));
    assert_eq!(cues(&h).last(), Some(&SoundCue::Illegal));

    let text = h.text();
    let guide_label = t("board.guide.quick_waste").into_owned();
    assert!(!text.contains(&guide_label), "{text}");
    for do_text in waste_do_texts() {
        assert!(!text.contains(&do_text), "{text}");
    }
}

#[test]
fn e_is_refused_and_its_hints_are_hidden_when_quick_move_is_off() {
    let (mut h, seed) = find_playable_waste(KLONDIKE_ONE);
    h.resize(200, 60);
    set_quick_move(&mut h, true);
    put_cursor(&mut h, PileRef::Tableau(0));
    let text_on = h.text();
    let do_texts = waste_do_texts();
    let guide_label = t("board.guide.quick_waste").into_owned();
    assert!(do_texts.iter().any(|s| text_on.contains(s)), "{text_on}");
    assert!(text_on.contains(&guide_label), "{text_on}");

    set_quick_move(&mut h, false);
    let text_off = h.text();
    assert!(!do_texts.iter().any(|s| text_off.contains(s)), "{text_off}");
    assert!(!text_off.contains(&guide_label), "{text_off}");

    let before = moves_made(&h);
    h.type_char('e');
    assert_eq!(moves_made(&h), before, "seed {seed}");
    assert_eq!(status(&h), Some(status::QUICK_OFF));
    assert_eq!(cues(&h).last(), Some(&SoundCue::Illegal));
    assert!(h.text().contains(&t("board.status.quick_off").into_owned()));

    set_quick_move(&mut h, true);
    h.type_char('e');
    assert_eq!(moves_made(&h), before + 1);
}

#[test]
fn do_row_guide_and_help_show_waste_quick_move_in_every_offered_locale() {
    let (_, seed) = find_playable_waste(KLONDIKE_ONE);
    for locale in Locale::offered() {
        let mut h = game_in(locale, KLONDIKE_ONE, seed, (200, 60));
        while !legal(&h)
            .iter()
            .any(|mv| mv.source() == Some(PileRef::Waste))
        {
            h.type_char('s');
        }
        put_cursor(&mut h, PileRef::Tableau(0));
        set_locale(locale);
        let key = primary_key(BoardCommand::WasteQuickMove).unwrap_or_default();
        let quick_key = primary_key(BoardCommand::QuickMove).unwrap_or_default();
        let do_variants = waste_do_texts();
        let guide_label = t("board.guide.quick_waste").into_owned();
        let help_label = t("help.action.waste_quick_move").into_owned();

        let lines = h.lines();
        let do_row = lines.last().cloned().unwrap_or_default();
        assert!(
            do_variants.iter().any(|part| do_row.contains(part)),
            "{locale:?}: missing waste quick move in Do row: {do_row}"
        );
        let panel_text = lines.join("\n");
        let guide_keys = format!("• {quick_key}/{key}");
        assert!(
            panel_text.contains(&guide_keys) && panel_text.contains(&guide_label),
            "{locale:?}: missing guide entry `{guide_keys} {guide_label}`"
        );

        h.type_char('?');
        assert!(matches!(h.app.modal(), Some(Modal::Help(_))), "{locale:?}");
        let help_text = h.text();
        assert!(
            help_text.contains(&help_label) && help_text.contains(&format!("{key}  ")),
            "{locale:?}: missing help row `{key}  {help_label}` in:\n{help_text}"
        );

        let mut compact = game_in(locale, KLONDIKE_ONE, seed, (100, 30));
        while !legal(&compact)
            .iter()
            .any(|mv| mv.source() == Some(PileRef::Waste))
        {
            compact.type_char('s');
        }
        for line in compact.lines() {
            assert!(line.chars().count() <= 100, "{locale:?}: {line}");
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn do_row_hides_waste_quick_move_when_waste_cannot_move_in_every_offered_locale() {
    for locale in Locale::offered() {
        let mut h = game_in(locale, KLONDIKE_ONE, 5, (200, 60));
        put_cursor(&mut h, PileRef::Tableau(0));
        set_locale(locale);
        let do_variants = waste_do_texts();
        let lines = h.lines();
        let do_row = lines.last().cloned().unwrap_or_default();
        assert!(
            !do_variants.iter().any(|part| do_row.contains(part)),
            "{locale:?}: Do row must not show waste quick move on empty waste: {do_row}"
        );
    }
    set_locale(Locale::EnUs);
}

/// The side panel of a wide screen asks for one row per move and action; the guide above it keeps
/// its keys at 130 × 40 in every language.
#[test]
fn every_panel_entry_and_the_guide_fit_at_130x40_with_both_panels_open() {
    let variants = [
        KLONDIKE_ONE,
        Variant::Klondike(DrawCount::Three),
        Variant::Pyramid(PyramidRules::Relaxed),
        Variant::Yukon(YukonRules::Australian),
    ];
    for locale in Locale::offered() {
        for variant in variants {
            let mut h = board_game(locale, variant, 5, 130, 40);
            set_locale(locale);
            let lines = h.lines();
            let chrome = board(&h).chrome();
            let guide = chrome.guide.expect("guide panel at 130x40");
            let moves = chrome.moves.expect("moves panel at 130x40");
            let panel: Vec<String> = lines
                .iter()
                .map(|l| crate::test_support::slice_cells(l, usize::from(guide.x), usize::MAX))
                .collect();
            let guide_text = panel[..usize::from(guide.height)].join("\n");
            let moves_text = panel[usize::from(moves.y)..].join("\n");
            assert!(
                guide_text.contains(" ?  "),
                "{locale:?} {variant:?}: the keys are cut
{guide_text}"
            );
            for key in ["board.guide.game_title", "board.guide.keys_title"] {
                let title = t(key).into_owned();
                assert!(
                    guide_text.contains(&title),
                    "{locale:?} {variant:?}: {title}
{guide_text}"
                );
            }
            for entry in board(&h).move_entries() {
                let prefix: String = entry.label.chars().take(16).collect();
                assert!(
                    moves_text.contains(&prefix),
                    "{locale:?} {variant:?}: {:?}",
                    entry.label
                );
            }
        }
    }
    set_locale(Locale::EnUs);
}

fn panel_game(
    locale: Locale,
    variant: Variant,
    seed: u64,
    size: (u16, u16),
    interface: InterfaceSize,
    card_size: CardSizeSetting,
) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            interface_size: interface,
            card_size,
            ..both_panels()
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, size.0, size.1);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(seed),
        undo_allowed: true,
    });
    set_locale(locale);
    h.lines();
    h
}

fn assert_guide_keys_and_headings(h: &mut Harness, locale: Locale, context: &str) {
    let lines = h.lines();
    let chrome = board(h).chrome();
    let guide = chrome.guide.expect("guide panel");
    let moves = chrome.moves.expect("moves panel");
    let panel: Vec<String> = lines
        .iter()
        .map(|l| crate::test_support::slice_cells(l, usize::from(guide.x), usize::MAX))
        .collect();
    let guide_text = panel[..usize::from(guide.height)].join("\n");
    let moves_text = panel[usize::from(moves.y)..].join("\n");
    assert!(
        guide_text.contains(" ?  "),
        "{locale:?} {context}: the keys are cut\n{guide_text}"
    );
    let arrows = t("board.guide.arrows").into_owned();
    assert!(
        guide_text.contains(&arrows),
        "{locale:?} {context}: the guide lost its keys\n{guide_text}"
    );
    for key in ["board.guide.game_title", "board.guide.keys_title"] {
        let title = t(key).into_owned();
        assert!(
            guide_text.contains(&title),
            "{locale:?} {context}: {title}\n{guide_text}"
        );
    }
    for entry in board(h).move_entries() {
        let prefix: String = entry.label.chars().take(8).collect();
        assert!(
            moves_text.contains(&prefix),
            "{locale:?} {context}: {:?}",
            entry.label
        );
    }
}

#[test]
fn every_panel_entry_and_the_guide_fit_at_s_126x40_with_both_panels_open() {
    let variants = [
        KLONDIKE_ONE,
        Variant::Klondike(DrawCount::Three),
        Variant::Pyramid(PyramidRules::Relaxed),
        Variant::Yukon(YukonRules::Australian),
    ];
    for locale in Locale::offered() {
        for variant in variants {
            let mut h = panel_game(
                locale,
                variant,
                5,
                (126, 40),
                InterfaceSize::S,
                CardSizeSetting::Auto,
            );
            assert_guide_keys_and_headings(&mut h, locale, &format!("{variant:?} S 126x40"));
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn spider_one_suit_with_huge_cards_keeps_the_guide_keys_at_xl_138x40() {
    let variant = Variant::Spider(SuitCount::One);
    for locale in Locale::offered() {
        let mut h = panel_game(
            locale,
            variant,
            5,
            (138, 40),
            InterfaceSize::XL,
            CardSizeSetting::Huge,
        );
        assert_guide_keys_and_headings(&mut h, locale, "Spider one suit XL 138x40 Huge");
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_winnable_scenario_keeps_the_guide_keys_at_130x40() {
    let mut h = board_game(Locale::EnUs, KLONDIKE_ONE, 12345, 130, 40);
    set_locale(Locale::EnUs);
    h.type_char('s');
    h.type_char('w');
    assert_guide_keys_and_headings(&mut h, Locale::EnUs, "winnable scenario 130x40");
}
