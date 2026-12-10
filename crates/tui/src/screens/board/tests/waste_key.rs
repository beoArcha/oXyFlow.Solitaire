//! The Waste key (`e`) setting: Off, Semi-automatic (to the focused pile), and Automatic across
//! Klondike draw 1 and draw 3, Pyramid and Australian Patience, Quick move off overrides, and
//! unified labels across all five hint and help places (O-117).

use oxysol_core::{DrawCount, Move, PileRef, PyramidRules, Variant, YukonRules};
use ratatui::crossterm::event::KeyCode;

use super::footer::board_game;
use super::*;
use crate::action::{Action, BoardCommand, BoardInput};
use crate::app::Modal;
use crate::audio::SoundCue;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::primary_key;
use crate::screens::board::status;
use crate::settings::{Settings, WasteKey};

const KLONDIKE_ONE: Variant = Variant::Klondike(DrawCount::One);
const KLONDIKE_THREE: Variant = Variant::Klondike(DrawCount::Three);
const PYRAMID_RELAXED: Variant = Variant::Pyramid(PyramidRules::Relaxed);
const AUSTRALIAN: Variant = Variant::Yukon(YukonRules::Australian);
const WASTE_VARIANTS: [Variant; 4] = [KLONDIKE_ONE, KLONDIKE_THREE, PYRAMID_RELAXED, AUSTRALIAN];

fn apply_mode(h: &mut Harness, quick_move: bool, waste_key: WasteKey) {
    h.app.apply(Effect::Apply(Settings {
        quick_move,
        waste_key,
        ..h.app.settings().clone()
    }));
    h.lines();
}

fn find_waste_to(variant: Variant, is_target: impl Fn(PileRef) -> bool) -> (Harness, PileRef) {
    for seed in 1..120_u64 {
        let mut h = start(variant, seed);
        for _ in 0..24 {
            if let Some(target) = legal(&h).into_iter().find_map(|mv| match mv {
                Move::Transfer {
                    from: PileRef::Waste,
                    to,
                    count: 1,
                } if is_target(to) => Some(to),
                Move::Remove {
                    first: PileRef::Waste,
                    second: Some(to),
                }
                | Move::Remove {
                    first: to,
                    second: Some(PileRef::Waste),
                } if is_target(to) => Some(to),
                _ => None,
            }) {
                return (h, target);
            }
            if !legal(&h).contains(&Move::Stock) {
                break;
            }
            h.type_char('s');
        }
    }
    unreachable!("{variant:?} has a deal with a matching waste target")
}

fn find_rejected_pile(h: &Harness) -> PileRef {
    let moves = legal(h);
    session(h)
        .game()
        .piles()
        .into_iter()
        .map(|s| s.pile)
        .find(|pile| {
            !matches!(pile, PileRef::Stock | PileRef::Waste)
                && !moves.iter().any(|mv| match *mv {
                    Move::Transfer {
                        from: PileRef::Waste,
                        to,
                        ..
                    } => to == *pile,
                    Move::Remove {
                        first: PileRef::Waste,
                        second: Some(to),
                    }
                    | Move::Remove {
                        first: to,
                        second: Some(PileRef::Waste),
                    } => to == *pile,
                    _ => false,
                })
        })
        .expect("every deal has at least one pile rejecting the waste card")
}

fn find_waste_king_pyramid() -> Harness {
    for seed in 1..150_u64 {
        let mut h = start(PYRAMID_RELAXED, seed);
        for _ in 0..24 {
            if legal(&h).contains(&Move::Remove {
                first: PileRef::Waste,
                second: None,
            }) {
                return h;
            }
            if !legal(&h).contains(&Move::Stock) {
                break;
            }
            h.type_char('s');
        }
    }
    unreachable!("pyramid has a deal with a king on the waste")
}

fn do_texts(h: &Harness) -> Vec<String> {
    board(h)
        .guidance()
        .expect("guidance")
        .do_segments(200)
        .into_iter()
        .map(|seg| seg.text)
        .collect()
}

#[test]
fn quick_move_off_removes_the_waste_row_from_the_possible_moves() {
    for variant in WASTE_VARIANTS {
        let mut h = start(variant, 5);
        apply_mode(&mut h, false, WasteKey::Automatic);
        assert!(
            !board(&h)
                .move_entries()
                .iter()
                .any(|entry| entry.action == BoardInput::Command(BoardCommand::WasteQuickMove)),
            "{variant:?}: quick move off leaves no waste row"
        );
    }
}

#[test]
fn off_refuses_in_every_waste_variant_and_hides_all_e_hints() {
    for variant in WASTE_VARIANTS {
        let mut h = start(variant, 5);
        apply_mode(&mut h, true, WasteKey::Off);
        put_cursor(&mut h, PileRef::Tableau(0));
        let before = (moves_made(&h), pile_len(&h, PileRef::Waste));

        h.type_char('e');

        assert_eq!(
            (moves_made(&h), pile_len(&h, PileRef::Waste)),
            before,
            "{variant:?}"
        );
        assert_eq!(cursor(&h).0, PileRef::Tableau(0), "{variant:?}");
        assert_eq!(status(&h), Some(status::WASTE_QUICK_OFF), "{variant:?}");
        assert_eq!(cues(&h).last(), Some(&SoundCue::Illegal), "{variant:?}");

        let guidance = board(&h).guidance().expect("guidance");
        assert!(
            !guidance
                .usable
                .contains(&BoardInput::Command(BoardCommand::WasteQuickMove))
        );
        let key = primary_key(BoardCommand::WasteQuickMove).unwrap_or_default();
        assert!(
            !guidance
                .do_segments(200)
                .iter()
                .any(|seg| seg.action == Some(Action::Board(BoardCommand::WasteQuickMove))),
            "{variant:?}"
        );
        assert!(
            !board(&h)
                .move_entries()
                .iter()
                .any(|e| e.action == BoardInput::Command(BoardCommand::WasteQuickMove)),
            "{variant:?}"
        );
        h.resize(140, 40);
        let guide_text = h.text();
        assert!(
            !guide_text.contains(&*t("board.guide.quick_waste")),
            "{guide_text}"
        );
        assert!(
            !guide_text.contains(&*t("board.guide.waste_to_here")),
            "{guide_text}"
        );
        assert!(!guide_text.contains(&format!("/{key}")), "{guide_text}");
    }
}

#[test]
fn semi_automatic_plays_to_legal_column_and_foundation_and_refuses_without_moving_cursor() {
    for variant in [KLONDIKE_ONE, KLONDIKE_THREE, AUSTRALIAN] {
        let (mut h_col, col) = find_waste_to(variant, |p| matches!(p, PileRef::Tableau(_)));
        apply_mode(&mut h_col, true, WasteKey::SemiAutomatic);
        put_cursor(&mut h_col, col);
        let before_moves = moves_made(&h_col);
        let waste_before = pile_len(&h_col, PileRef::Waste);
        let col_before = pile_len(&h_col, col);
        h_col.type_char('e');
        assert_eq!(moves_made(&h_col), before_moves + 1, "{variant:?} column");
        assert_eq!(pile_len(&h_col, PileRef::Waste), waste_before - 1);
        assert_eq!(pile_len(&h_col, col), col_before + 1);
        assert_eq!(cursor(&h_col).0, col, "{variant:?} cursor kept on column");

        let (mut h_found, found) = find_waste_to(variant, |p| matches!(p, PileRef::Foundation(_)));
        apply_mode(&mut h_found, true, WasteKey::SemiAutomatic);
        put_cursor(&mut h_found, found);
        let before_moves = moves_made(&h_found);
        let found_before = pile_len(&h_found, found);
        h_found.type_char('e');
        assert_eq!(
            moves_made(&h_found),
            before_moves + 1,
            "{variant:?} foundation"
        );
        assert_eq!(pile_len(&h_found, found), found_before + 1);
        assert_eq!(
            cursor(&h_found).0,
            found,
            "{variant:?} cursor kept on foundation"
        );

        let (mut h_rej, _) = find_waste_to(variant, |_| true);
        apply_mode(&mut h_rej, true, WasteKey::SemiAutomatic);
        let rejected = find_rejected_pile(&h_rej);
        put_cursor(&mut h_rej, rejected);
        let before_moves = moves_made(&h_rej);
        let waste_before = pile_len(&h_rej, PileRef::Waste);
        h_rej.type_char('e');
        assert_eq!(moves_made(&h_rej), before_moves, "{variant:?} refused");
        assert_eq!(pile_len(&h_rej, PileRef::Waste), waste_before);
        assert_eq!(cursor(&h_rej).0, rejected, "{variant:?} cursor unchanged");
        assert_eq!(status(&h_rej), Some(status::WASTE_TARGET_REJECTS));
        assert_eq!(cues(&h_rej).last(), Some(&SoundCue::Illegal));

        let mut empty = start(variant, 5);
        apply_mode(&mut empty, true, WasteKey::SemiAutomatic);
        put_cursor(&mut empty, PileRef::Tableau(0));
        empty.type_char('e');
        assert_eq!(moves_made(&empty), 0, "{variant:?} empty waste");
        assert_eq!(cursor(&empty).0, PileRef::Tableau(0));
        assert_eq!(status(&empty), Some(status::NO_WASTE_CARD));
        assert_eq!(cues(&empty).last(), Some(&SoundCue::Illegal));
    }
}

#[test]
fn semi_automatic_in_pyramid_removes_pair_under_cursor_and_leaves_lone_king_for_automatic() {
    let (mut h, pair_target) =
        find_waste_to(PYRAMID_RELAXED, |p| matches!(p, PileRef::Pyramid { .. }));
    apply_mode(&mut h, true, WasteKey::SemiAutomatic);
    put_cursor(&mut h, pair_target);
    let before_moves = moves_made(&h);
    let waste_before = pile_len(&h, PileRef::Waste);
    h.type_char('e');
    assert_eq!(moves_made(&h), before_moves + 1);
    assert_eq!(pile_len(&h, PileRef::Waste), waste_before - 1);
    assert_eq!(pile_len(&h, pair_target), 0);

    let mut king_semi = find_waste_king_pyramid();
    apply_mode(&mut king_semi, true, WasteKey::SemiAutomatic);
    put_cursor(&mut king_semi, PileRef::Waste);
    let before = moves_made(&king_semi);
    king_semi.type_char('e');
    assert_eq!(moves_made(&king_semi), before);
    assert_eq!(status(&king_semi), Some(status::WASTE_TARGET_REJECTS));
    assert_eq!(cues(&king_semi).last(), Some(&SoundCue::Illegal));

    let mut king_auto = find_waste_king_pyramid();
    apply_mode(&mut king_auto, true, WasteKey::Automatic);
    put_cursor(&mut king_auto, PileRef::Tableau(0));
    let before = moves_made(&king_auto);
    king_auto.type_char('e');
    assert_eq!(moves_made(&king_auto), before + 1);
}

#[test]
fn automatic_gives_the_same_move_as_before_and_carrying_refuses_in_every_mode() {
    for variant in WASTE_VARIANTS {
        let (mut h_auto, _) = find_waste_to(variant, |_| true);
        let rejected = find_rejected_pile(&h_auto);
        apply_mode(&mut h_auto, true, WasteKey::Automatic);
        put_cursor(&mut h_auto, rejected);
        let mut expected =
            oxysol_core::Session::restore(session(&h_auto).record()).expect("restore session");
        let choice =
            super::super::choices::waste_quick(&expected.game().legal_moves()).expect("choice");
        expected.apply(choice.mv).expect("apply waste_quick");
        let expected_piles = expected.game().piles();
        let before = moves_made(&h_auto);
        h_auto.type_char('e');
        assert_eq!(
            moves_made(&h_auto),
            before + 1,
            "{variant:?} automatic plays anyway"
        );
        assert_eq!(
            session(&h_auto).game().piles(),
            expected_piles,
            "{variant:?} automatic matches choices::waste_quick"
        );
        assert_eq!(cursor(&h_auto).0, rejected);
    }

    let (mut h_carry, target) = find_waste_to(KLONDIKE_ONE, |p| matches!(p, PileRef::Tableau(_)));
    let (from, _, _) = first_transfer(&h_carry).expect("transfer");
    apply_mode(&mut h_carry, true, WasteKey::SemiAutomatic);
    put_cursor(&mut h_carry, from);
    h_carry.press(KeyCode::Enter);
    assert!(board(&h_carry).carrying());
    put_cursor(&mut h_carry, target);
    let before = moves_made(&h_carry);
    h_carry.type_char('e');
    assert_eq!(moves_made(&h_carry), before);
    assert!(board(&h_carry).carrying());
    assert_eq!(status(&h_carry), Some(status::NOT_POSSIBLE));
    assert_eq!(status::tone_of(status::NOT_POSSIBLE), status::Tone::Error);
    assert_eq!(cues(&h_carry).last(), Some(&SoundCue::Illegal));
}

#[test]
fn quick_move_off_beats_every_waste_key_value() {
    for mode in WasteKey::ALL {
        let (mut h, target) = find_waste_to(KLONDIKE_ONE, |_| true);
        apply_mode(&mut h, false, mode);
        put_cursor(&mut h, target);
        let before = moves_made(&h);
        h.type_char('e');
        assert_eq!(moves_made(&h), before, "{mode:?}");
        assert_eq!(status(&h), Some(status::QUICK_OFF), "{mode:?}");
        assert_eq!(cues(&h).last(), Some(&SoundCue::Illegal), "{mode:?}");
        assert!(
            !board(&h)
                .guidance()
                .expect("guidance")
                .usable
                .contains(&BoardInput::Command(BoardCommand::WasteQuickMove)),
            "{mode:?}"
        );
    }
}

fn normalized_modal_text(h: &mut Harness) -> String {
    h.text()
        .lines()
        .filter_map(|line| {
            let (_, inside) = line.split_once('║')?;
            let (inside, _) = inside.rsplit_once('║')?;
            Some(inside.trim_end_matches([' ', '░', '█']).trim().to_owned())
        })
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn labels_in_do_guide_moves_help_and_how_to_play_follow_the_mode() {
    let (mut h, target) = find_waste_to(KLONDIKE_ONE, |p| matches!(p, PileRef::Tableau(_)));
    let rejected = find_rejected_pile(&h);
    let key = primary_key(BoardCommand::WasteQuickMove).unwrap_or_default();
    let here_do = tf("board.action.waste_to_here", &[("key", &key)]);
    let here_moves = t("board.moves.label.waste_to_here").into_owned();
    let here_help = t("help.action.waste_to_here").into_owned();
    let here_rules = t("rules.control.waste_to_here").into_owned();
    let here_guide = t("board.guide.waste_to_here").into_owned();

    h.resize(140, 40);
    apply_mode(&mut h, true, WasteKey::SemiAutomatic);
    put_cursor(&mut h, target);
    assert!(do_texts(&h).contains(&here_do));
    let guide_text = h.text();
    assert!(guide_text.contains(&here_guide), "{guide_text}");
    let entry_ok = board(&h)
        .move_entries()
        .into_iter()
        .find(|e| e.action == BoardInput::Command(BoardCommand::WasteQuickMove))
        .expect("entry in semi-automatic");
    assert!(entry_ok.active);
    assert_eq!(entry_ok.label, here_moves);

    put_cursor(&mut h, rejected);
    assert!(!do_texts(&h).contains(&here_do));
    let entry_rej = board(&h)
        .move_entries()
        .into_iter()
        .find(|e| e.action == BoardInput::Command(BoardCommand::WasteQuickMove))
        .expect("entry in semi-automatic");
    assert!(!entry_rej.active);
    assert_eq!(
        entry_rej.reason.as_deref(),
        Some(t("board.moves.reason.target_rejects").as_ref())
    );

    h.type_char('?');
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    assert!(h.text().contains(&here_help));
    h.press(KeyCode::Tab);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Help(state)) if state.tab == crate::widgets::overlay::HelpTab::Rules
    ));
    h.press(KeyCode::End);
    let rules_semi = normalized_modal_text(&mut h);
    assert!(rules_semi.contains(&here_rules), "{rules_semi}");
    h.press(KeyCode::Esc);

    apply_mode(&mut h, true, WasteKey::Off);
    h.type_char('?');
    assert!(
        !h.text()
            .contains(&t("help.action.waste_quick_move").into_owned())
    );
    assert!(!h.text().contains(&here_help));
    h.press(KeyCode::Tab);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Help(state)) if state.tab == crate::widgets::overlay::HelpTab::Rules
    ));
    h.press(KeyCode::End);
    let rules_off = normalized_modal_text(&mut h);
    assert!(!rules_off.contains(&here_rules));
    assert!(!rules_off.contains(&t("rules.control.waste_quick_move").into_owned()));
}

#[test]
fn guide_and_help_boxes_fit_semi_automatic_in_every_offered_locale() {
    for locale in Locale::offered() {
        let mut h = board_game(locale, KLONDIKE_ONE, 5, 130, 40);
        apply_mode(&mut h, true, WasteKey::SemiAutomatic);
        set_locale(locale);
        let guide_label = t("board.guide.waste_to_here");
        assert!(
            guide_label.chars().count() <= 14,
            "{locale:?}: guide label {:?} exceeds 14 chars",
            guide_label
        );
        if h.text().contains(&*t("board.guide.quick")) {
            assert!(
                h.text().contains(&*guide_label),
                "{locale:?}: truncated guide label in 130x40:\n{}",
                h.text()
            );
        }

        h.resize(100, 30);
        h.type_char('?');
        assert!(
            h.text().contains(&*t("help.action.waste_to_here")),
            "{locale:?}: Help box truncated semi-automatic label"
        );
        h.press(KeyCode::Tab);
        h.press(KeyCode::End);
        assert!(
            normalized_modal_text(&mut h).contains(&*t("rules.control.waste_to_here")),
            "{locale:?}: How to play missing semi-automatic control"
        );
        h.press(KeyCode::Esc);

        for key in [
            "board.status.waste_quick_off",
            "board.status.no_waste_card",
            "board.status.waste_target_rejects",
        ] {
            set_locale(locale);
            assert!(
                t(key).chars().count() <= 40,
                "{locale:?} {key} exceeds 40 chars: {}",
                t(key)
            );
        }
    }
    set_locale(Locale::EnUs);
}
