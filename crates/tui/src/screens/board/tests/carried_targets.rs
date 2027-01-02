//! Stepping between legal targets while a card or pair is carried: `Left`, `Right`, `Tab` and
//! `Shift+Tab` visit targets in screen order (`slot.y`, then `slot.x`), wrapping round.

use oxysol_core::{DrawCount, FreeCellRules, MonteCarloRules, Move, PileRef, Variant};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::mouse::pile_cell;
use super::*;
use crate::input::Input;
use crate::screens::board::Pick;
use crate::screens::board::cursor::{slot_of, target_piles};
use crate::screens::board::status;
use crate::settings::Settings;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const FREECELL: Variant = Variant::FreeCell(FreeCellRules::Classic);
const MONTE_CARLO: Variant = Variant::MonteCarlo(MonteCarloRules::Classic);
const NESTOR: Variant = Variant::Nestor;

fn shift_tab(h: &mut Harness) {
    h.send(Input::Key(KeyEvent::new(
        KeyCode::BackTab,
        KeyModifiers::SHIFT,
    )));
}

fn wide(variant: Variant, seed: u64) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            moves_panel: true,
            ..Settings::for_caps(&TRUE_COLOR)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 160, 50);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(seed),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn ordered_targets(h: &Harness) -> Vec<PileRef> {
    let Some(pick) = board(h).pick.as_ref() else {
        return Vec::new();
    };
    target_piles(&pick.choices, pick.source, board(h).placed())
}

fn pick_with_min_targets(
    variant: Variant,
    min_targets: usize,
    predicate: impl Fn(&Harness, PileRef, &[PileRef]) -> bool,
) -> (Harness, PileRef, Vec<PileRef>) {
    for seed in 0..200 {
        let mut h = start(variant, seed);
        let piles: Vec<PileRef> = session(&h).game().piles().iter().map(|s| s.pile).collect();
        for pile in piles {
            if pile == PileRef::Stock {
                continue;
            }
            put_cursor(&mut h, pile);
            h.press(KeyCode::Enter);
            if board(&h).carrying() {
                let targets = ordered_targets(&h);
                if targets.len() >= min_targets && predicate(&h, pile, &targets) {
                    return (h, pile, targets);
                }
                h.press(KeyCode::Esc);
            }
        }
    }
    panic!("no deal found for {variant:?} with >= {min_targets} matching targets");
}

fn screen_pos(h: &Harness, pile: PileRef) -> (u16, u16) {
    let slot = slot_of(&placed(h), pile).expect("pile has a slot on screen");
    (slot.y, slot.x)
}

#[test]
fn targets_are_ordered_row_by_row_then_left_to_right_and_wrap() {
    let (mut h, source, targets) = pick_with_min_targets(FREECELL, 2, |h, _, targets| {
        targets
            .iter()
            .any(|p| matches!(p, PileRef::Cell(_)) || p.is_foundation())
            && targets.iter().any(|p| p.is_tableau())
            && h.app.board().placed().is_some()
    });
    assert!(
        targets
            .windows(2)
            .all(|pair| screen_pos(&h, pair[0]) < screen_pos(&h, pair[1])),
        "targets not sorted by (y, x): {targets:?}"
    );
    assert!(!targets.contains(&source), "source must not be a target");

    put_cursor(&mut h, targets[0]);
    for step in 1..=targets.len() {
        h.press(KeyCode::Right);
        assert_eq!(cursor(&h).0, targets[step % targets.len()]);
    }
    for step in 1..=targets.len() {
        let expected = targets[(targets.len() - step % targets.len()) % targets.len()];
        h.press(KeyCode::Left);
        assert_eq!(cursor(&h).0, expected);
    }
    for step in 1..=targets.len() {
        h.press(KeyCode::Tab);
        assert_eq!(cursor(&h).0, targets[step % targets.len()]);
    }
    for step in 1..=targets.len() {
        let expected = targets[(targets.len() - step % targets.len()) % targets.len()];
        shift_tab(&mut h);
        assert_eq!(cursor(&h).0, expected);
    }
}

#[test]
fn stepping_from_a_non_target_follows_the_key_direction() {
    let (mut h, _source, targets) = pick_with_min_targets(KLONDIKE, 2, |h, src, targets| {
        let src_pos = screen_pos(h, src);
        let first_pos = screen_pos(h, targets[0]);
        let last_pos = screen_pos(h, targets[targets.len() - 1]);
        let has_before_all = session(h).game().piles().iter().any(|s| {
            slot_of(&placed(h), s.pile).is_some()
                && !targets.contains(&s.pile)
                && screen_pos(h, s.pile) < first_pos
        });
        has_before_all && first_pos < src_pos && src_pos < last_pos
    });
    let src_pos = screen_pos(&h, board(&h).pick.as_ref().expect("carrying").source);
    let expected_forward = targets
        .iter()
        .copied()
        .find(|&pile| screen_pos(&h, pile) > src_pos)
        .unwrap_or(targets[0]);
    let expected_backward = targets
        .iter()
        .rev()
        .copied()
        .find(|&pile| screen_pos(&h, pile) < src_pos)
        .unwrap_or(targets[targets.len() - 1]);

    for (key, expected) in [
        (KeyCode::Right, expected_forward),
        (KeyCode::Tab, expected_forward),
    ] {
        let source = board(&h).pick.as_ref().expect("carrying").source;
        put_cursor(&mut h, source);
        h.press(key);
        assert_eq!(cursor(&h).0, expected, "{key:?} from source");
    }
    for (key, mods) in [
        (KeyCode::Left, KeyModifiers::NONE),
        (KeyCode::BackTab, KeyModifiers::SHIFT),
    ] {
        let source = board(&h).pick.as_ref().expect("carrying").source;
        put_cursor(&mut h, source);
        h.send(Input::Key(KeyEvent::new(key, mods)));
        assert_eq!(cursor(&h).0, expected_backward, "{key:?} from source");
    }

    let pile = session(&h)
        .game()
        .piles()
        .into_iter()
        .map(|s| s.pile)
        .find(|&pile| {
            slot_of(&placed(&h), pile).is_some()
                && !targets.contains(&pile)
                && screen_pos(&h, pile) < screen_pos(&h, targets[0])
        })
        .expect("a non-target pile stands before the first target");
    put_cursor(&mut h, pile);
    h.press(KeyCode::Right);
    assert_eq!(cursor(&h).0, targets[0]);
    put_cursor(&mut h, pile);
    h.press(KeyCode::Left);
    assert_eq!(cursor(&h).0, targets[targets.len() - 1]);
}

#[test]
fn a_single_target_is_reached_in_one_key_and_stays_put() {
    let (mut h, source, targets) =
        pick_with_min_targets(KLONDIKE, 1, |_, _, targets| targets.len() == 1);
    let only = targets[0];
    for key in [KeyCode::Left, KeyCode::Right, KeyCode::Tab] {
        put_cursor(&mut h, source);
        h.press(key);
        assert_eq!(cursor(&h).0, only, "{key:?} from source");
        h.press(key);
        assert_eq!(cursor(&h).0, only, "{key:?} stays on single target");
    }
    put_cursor(&mut h, source);
    shift_tab(&mut h);
    assert_eq!(cursor(&h).0, only);
    shift_tab(&mut h);
    assert_eq!(cursor(&h).0, only);
}

#[test]
fn zero_targets_report_no_targets_instead_of_a_dead_key() {
    let mut h = start(KLONDIKE, 5);
    h.app.board_mut().pick = Some(Pick {
        source: PileRef::Tableau(0),
        count: 1,
        extract_index: None,
        choices: Vec::new(),
    });
    for key in [KeyCode::Left, KeyCode::Right, KeyCode::Tab] {
        let before = cues(&h).len();
        h.press(key);
        assert_eq!(status(&h), Some(status::NO_TARGETS));
        assert_eq!(&cues(&h)[before..], &[SoundCue::Illegal]);
        assert!(board(&h).carrying());
    }
    let before = cues(&h).len();
    shift_tab(&mut h);
    assert_eq!(status(&h), Some(status::NO_TARGETS));
    assert_eq!(&cues(&h)[before..], &[SoundCue::Illegal]);
    assert!(board(&h).carrying());
}

fn freecell_with_empty_column_target() -> (Harness, PileRef, PileRef) {
    for seed in 0..20u64 {
        let mut session = Session::new(FREECELL, seed);
        let mut moves = Vec::new();
        for _ in 0..80 {
            let piles = session.game().piles();
            let empty_target = piles.iter().find_map(|s| {
                if !s.pile.is_tableau() || s.cards.is_empty() {
                    return None;
                }
                let empty = session.legal_moves().iter().find_map(|mv| match *mv {
                    Move::Transfer { from, to, count: 1 } if from == s.pile && to.is_tableau() => {
                        piles
                            .iter()
                            .any(|t| t.pile == to && t.cards.is_empty())
                            .then_some(to)
                    }
                    _ => None,
                })?;
                Some((s.pile, empty))
            });
            if let Some((source, empty)) = empty_target {
                let h = resumed(FREECELL, seed, &moves);
                return (h, source, empty);
            }
            let Some(&mv) = session.legal_moves().first() else {
                break;
            };
            if session.apply(mv).is_err() {
                break;
            }
            moves.push(mv);
        }
    }
    panic!("no FreeCell deal reached an empty column target");
}

#[test]
fn empty_column_target_is_visited_in_screen_order() {
    let (mut h, source, empty) = freecell_with_empty_column_target();
    put_cursor(&mut h, source);
    h.press(KeyCode::Enter);
    let targets = ordered_targets(&h);
    assert!(
        targets.contains(&empty),
        "{empty:?} missing from {targets:?}"
    );
    put_cursor(&mut h, targets[0]);
    for expected in targets.iter().skip(1) {
        h.press(KeyCode::Right);
        assert_eq!(cursor(&h).0, *expected);
    }
}

#[test]
fn multiple_foundations_are_visited_in_screen_order() {
    let mut multi = start(Variant::Spider(oxysol_core::SuitCount::One), 5);
    let source = PileRef::Tableau(0);
    let foundations: Vec<PileRef> = (0..3).map(PileRef::Foundation).collect();
    let choices: Vec<crate::screens::board::choices::Choice> = foundations
        .iter()
        .rev()
        .map(|&to| crate::screens::board::choices::Choice {
            mv: Move::Transfer {
                from: source,
                to,
                count: 1,
            },
            target: Some(to),
        })
        .collect();
    multi.app.board_mut().pick = Some(Pick {
        source,
        count: 1,
        extract_index: None,
        choices,
    });
    let ordered = ordered_targets(&multi);
    assert_eq!(ordered, foundations);
    put_cursor(&mut multi, source);
    for expected in &foundations {
        multi.press(KeyCode::Right);
        assert_eq!(cursor(&multi).0, *expected);
    }
    multi.press(KeyCode::Right);
    assert_eq!(cursor(&multi).0, foundations[0]);
}

#[test]
fn with_moves_panel_open_tab_visits_targets_then_panel_and_arrows_stay_on_targets() {
    let mut h = wide(KLONDIKE, 5);
    let (from, _, _) = first_transfer(&h).expect("seed 5 has a transfer");
    put_cursor(&mut h, from);
    h.press(KeyCode::Enter);
    let targets = ordered_targets(&h);
    assert!(!targets.is_empty());
    assert!(board(&h).moves_shown());

    put_cursor(&mut h, from);
    for _ in 0..targets.len() {
        h.press(KeyCode::Tab);
        assert!(board(&h).panel_focus.is_none(), "visit all targets first");
        assert!(targets.contains(&cursor(&h).0));
    }
    h.press(KeyCode::Tab);
    assert_eq!(board(&h).panel_focus, Some(0));

    let entry_count = board(&h).move_entries().len();
    for index in 1..entry_count {
        h.press(KeyCode::Tab);
        assert_eq!(board(&h).panel_focus, Some(index));
    }
    h.press(KeyCode::Tab);
    assert_eq!(board(&h).panel_focus, None);
    assert_eq!(cursor(&h).0, targets[0]);

    shift_tab(&mut h);
    assert_eq!(board(&h).panel_focus, Some(entry_count - 1));
    h.press(KeyCode::Tab);
    assert_eq!(cursor(&h).0, targets[0]);

    for _ in 0..=targets.len() {
        h.press(KeyCode::Right);
        assert_eq!(board(&h).panel_focus, None);
        assert!(targets.contains(&cursor(&h).0));
    }
    for _ in 0..=targets.len() {
        h.press(KeyCode::Left);
        assert_eq!(board(&h).panel_focus, None);
        assert!(targets.contains(&cursor(&h).0));
    }
}

#[test]
fn every_game_reaches_every_legal_target_with_one_key_per_target() {
    let mut carried_variants = Vec::new();
    for variant in Variant::DEFINED {
        let found = (0..100).find_map(|seed| {
            let mut h = start(variant, seed);
            let piles: Vec<PileRef> = session(&h).game().piles().iter().map(|s| s.pile).collect();
            for pile in piles {
                if pile == PileRef::Stock {
                    continue;
                }
                put_cursor(&mut h, pile);
                h.press(KeyCode::Enter);
                if board(&h).carrying() {
                    return Some((h, pile));
                }
            }
            None
        });
        let Some((mut h, source)) = found else {
            continue;
        };
        carried_variants.push(variant);
        let targets = ordered_targets(&h);
        assert!(
            !targets.is_empty(),
            "{variant:?} carried card has legal targets"
        );
        assert!(
            !targets.contains(&source),
            "{variant:?} source excluded from targets"
        );

        for forward in [true, false] {
            for use_tab in [false, true] {
                put_cursor(&mut h, source);
                let mut seen = Vec::new();
                for _ in 0..targets.len() {
                    match (use_tab, forward) {
                        (false, true) => h.press(KeyCode::Right),
                        (false, false) => h.press(KeyCode::Left),
                        (true, true) => h.press(KeyCode::Tab),
                        (true, false) => shift_tab(&mut h),
                    }
                    let pile = cursor(&h).0;
                    assert!(
                        targets.contains(&pile),
                        "{variant:?} forward={forward} tab={use_tab}: landed on non-target {pile:?}"
                    );
                    assert!(
                        !seen.contains(&pile),
                        "{variant:?} forward={forward} tab={use_tab}: repeated {pile:?}"
                    );
                    seen.push(pile);
                }
                assert_eq!(seen.len(), targets.len(), "{variant:?}");
            }
        }
    }
    let never: Vec<Variant> = Variant::DEFINED
        .into_iter()
        .filter(|variant| !carried_variants.contains(variant))
        .collect();
    assert_eq!(
        never,
        [Variant::Golf, Variant::TriPeaks],
        "only Golf and TriPeaks play straight to the waste without carrying"
    );
}

#[test]
fn pair_games_step_between_partners_and_still_allow_changing_choice() {
    for variant in [MONTE_CARLO, NESTOR] {
        let (mut h, source, targets) = pick_with_min_targets(variant, 2, |_, _, _| true);
        put_cursor(&mut h, source);
        h.press(KeyCode::Right);
        assert!(targets.contains(&cursor(&h).0));
        let first_target = cursor(&h).0;
        h.press(KeyCode::Right);
        assert!(targets.contains(&cursor(&h).0));
        assert_ne!(cursor(&h).0, first_target);

        put_cursor(&mut h, source);
        h.press(KeyCode::Down);
        assert!(board(&h).carrying());
        h.press(KeyCode::Esc);
        assert!(!board(&h).carrying());
        assert_eq!(moves_made(&h), 0);

        let src_cell = pile_cell(&h, source).expect("source is drawn");
        let target_cell = pile_cell(&h, first_target).expect("target is drawn");
        h.click(src_cell.0, src_cell.1);
        assert!(board(&h).carrying());
        h.click(target_cell.0, target_cell.1);
        assert_eq!(moves_made(&h), 1);
    }
}

#[test]
fn changing_carry_navigation_applies_at_once_in_a_running_game() {
    let (mut h, source, targets) =
        pick_with_min_targets(KLONDIKE, 1, |_, _, targets| targets.len() == 1);
    let only = targets[0];
    put_cursor(&mut h, source);
    h.press(KeyCode::Right);
    assert_eq!(cursor(&h).0, only, "default is legal targets only");
    h.press(KeyCode::Right);
    assert_eq!(cursor(&h).0, only);

    h.app.apply(Effect::Apply(crate::settings::Settings {
        carry_navigation: crate::settings::CarryNavigation::EveryPile,
        ..h.app.settings().clone()
    }));
    put_cursor(&mut h, PileRef::Tableau(0));
    h.press(KeyCode::Right);
    assert_eq!(cursor(&h).0, PileRef::Tableau(1), "Right walks every pile");
    h.press(KeyCode::Left);
    assert_eq!(cursor(&h).0, PileRef::Tableau(0));
    h.press(KeyCode::Tab);
    assert_eq!(cursor(&h).0, PileRef::Tableau(1), "Tab walks every pile");
    shift_tab(&mut h);
    assert_eq!(cursor(&h).0, PileRef::Tableau(0));

    h.app.apply(Effect::Apply(crate::settings::Settings {
        carry_navigation: crate::settings::CarryNavigation::TargetsOnly,
        ..h.app.settings().clone()
    }));
    h.press(KeyCode::Right);
    assert_eq!(cursor(&h).0, only, "switching back applies at once");
}

#[test]
fn row_keys_and_home_end_keep_their_behaviour_under_targets_only() {
    let (mut h, source, _) = pick_with_min_targets(FREECELL, 1, |_, _, _| true);
    let rows_y = |h: &Harness, pile: PileRef| screen_pos(h, pile).0;
    put_cursor(&mut h, source);
    let start_y = rows_y(&h, source);
    h.press(KeyCode::Home);
    assert_eq!(rows_y(&h, cursor(&h).0), start_y);
    assert!(board(&h).carrying());
    h.press(KeyCode::End);
    assert_eq!(rows_y(&h, cursor(&h).0), start_y);
    assert!(board(&h).carrying());
    h.press(KeyCode::PageUp);
    assert!(rows_y(&h, cursor(&h).0) <= start_y);
    assert!(board(&h).carrying());
    h.press(KeyCode::PageDown);
    assert_eq!(rows_y(&h, cursor(&h).0), start_y);
    assert!(board(&h).carrying());
}
