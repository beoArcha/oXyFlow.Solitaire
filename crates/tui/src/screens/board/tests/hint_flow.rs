//! Tests for hint wording, focus placement, cycling through ranked hints, resets, and carrying.

use oxysol_core::{DrawCount, FreeCellRules, Move, PileRef, PyramidRules, Session, Variant};
use ratatui::crossterm::event::KeyCode;

use super::{board, cues, cursor, hint_moves, moves_made, resumed, session, start, status};
use crate::Modal;
use crate::audio::SoundCue;
use crate::effect::Effect;
use crate::screens::board::status as board_status;
use crate::settings::{HintMode, Settings};
use crate::test_support::Harness;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const FREECELL: Variant = Variant::FreeCell(FreeCellRules::Classic);
const PYRAMID: Variant = Variant::Pyramid(PyramidRules::Relaxed);

fn pick_of(h: &Harness) -> Option<(PileRef, u8, Option<u8>)> {
    board(h)
        .pick
        .as_ref()
        .map(|p| (p.source, p.count, p.extract_index))
}

fn find_position_matching<F: Fn(&Session, &[Move]) -> bool>(
    variant: Variant,
    pred: F,
) -> (u64, Vec<Move>) {
    for seed in 0..100 {
        let mut s = Session::new(variant, seed);
        let mut played = Vec::new();
        for _ in 0..50 {
            let hints = s.hints();
            if pred(&s, &hints) {
                return (seed, played);
            }
            let Some(&first) = hints.first() else {
                break;
            };
            if s.apply(first).is_err() {
                break;
            }
            played.push(first);
        }
    }
    panic!("no matching position found for {variant:?}");
}

fn assert_enter_picks_hint(h: &mut Harness, mv: Move) {
    let before_moves = moves_made(h);
    let piles = session(h).game().piles();
    match mv {
        Move::Stock => {
            assert_eq!(cursor(h), (PileRef::Stock, 1));
            h.press(KeyCode::Enter);
            assert_eq!(moves_made(h), before_moves + 1);
        }
        Move::Redeal => {
            h.press(KeyCode::Enter);
            assert_eq!(moves_made(h), before_moves);
        }
        Move::Transfer { from, count, .. } => {
            assert_eq!(cursor(h), (from, usize::from(count).max(1)));
            h.press(KeyCode::Enter);
            if moves_made(h) == before_moves {
                assert_eq!(pick_of(h), Some((from, count, None)));
            } else {
                assert_eq!(moves_made(h), before_moves + 1);
            }
        }
        Move::Extract { from, index, .. } => {
            let len = piles
                .iter()
                .find(|s| s.pile == from)
                .map_or(0, |s| s.cards.len());
            let depth = len.saturating_sub(usize::from(index)).max(1);
            assert_eq!(cursor(h), (from, depth));
            h.press(KeyCode::Enter);
            assert_eq!(pick_of(h), Some((from, depth as u8, Some(index))));
        }
        Move::Remove { first, second } => {
            let start_pile = match (first, second) {
                (PileRef::Stock, Some(partner)) => partner,
                _ => first,
            };
            assert_eq!(cursor(h), (start_pile, 1));
            h.press(KeyCode::Enter);
            match second {
                Some(_) => assert_eq!(pick_of(h), Some((start_pile, 1, None))),
                None => assert_eq!(moves_made(h), before_moves + 1),
            }
        }
    }
}

#[test]
fn every_game_hint_then_enter_picks_the_hinted_card() {
    for variant in Variant::DEFINED {
        let mut tested = 0usize;
        for seed in 0..8 {
            let mut h = start(variant, seed);
            let Some(mv) = session(&h).hint() else {
                continue;
            };
            h.type_char('h');
            assert_eq!(board(&h).shown_hint(), Some(mv), "{variant:?} seed {seed}");
            assert_enter_picks_hint(&mut h, mv);
            tested += 1;
        }
        assert!(tested > 0, "{variant:?} never gave a hint in seeds 0..8");
    }
}

#[test]
fn further_h_cycles_through_distinct_good_moves_and_wraps() {
    let (seed, prefix) = find_position_matching(KLONDIKE, |s, hints| {
        hints.len() >= 3 && s.hint() == hints.first().copied()
    });
    let mut h = resumed(KLONDIKE, seed, &prefix);
    let expected = session(&h).hints();
    assert!(expected.len() >= 3);
    assert_eq!(expected.first().copied(), session(&h).hint());

    for (index, &mv) in expected.iter().enumerate() {
        h.type_char('h');
        assert_eq!(board(&h).shown_hint(), Some(mv), "step {index}");
        assert!(session(&h).legal_moves().contains(&mv), "step {index}");
        assert_eq!(status(&h), None, "step {index}");
        assert!(h.text().contains("Hint: "), "step {index}");
    }

    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(expected[0]));
    assert_eq!(status(&h), Some(board_status::HINT_WRAPPED));
    assert_eq!(board(&h).assist().hints, expected.len() as u32 + 1);
}

#[test]
fn single_hint_wraps_with_message_without_double_counting() {
    let (seed, prefix) = find_position_matching(KLONDIKE, |_, hints| hints.len() == 1);
    let mut h = resumed(KLONDIKE, seed, &prefix);
    let only = session(&h).hints()[0];

    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(only));
    assert_eq!(status(&h), None);
    assert_eq!(board(&h).assist().hints, 1);
    let marks = board(&h).marks();

    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(only));
    assert_eq!(board(&h).marks(), marks);
    assert_eq!(status(&h), Some(board_status::HINT_WRAPPED));
    assert_eq!(board(&h).assist().hints, 1);
    assert_eq!(cues(&h).iter().filter(|c| **c == SoundCue::Hint).count(), 1);
}

#[test]
fn hint_cycle_resets_after_move_undo_redo_restart_and_new_deal() {
    let (seed, prefix) = find_position_matching(KLONDIKE, |_, hints| hints.len() >= 2);
    let mut h = resumed(KLONDIKE, seed, &prefix);
    let first = session(&h).hints()[0];
    let second = session(&h).hints()[1];

    h.type_char('h');
    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(second));

    h.press(KeyCode::Enter);
    if board(&h).pick.is_some() {
        h.press(KeyCode::Esc);
    }
    let Some(mv) = session(&h)
        .legal_moves()
        .iter()
        .copied()
        .find(|m| *m != Move::Redeal)
    else {
        panic!("expected a legal move");
    };
    assert_eq!(h.app.board_mut().play(mv), Effect::None);
    let after_move_first = session(&h).hint().expect("hint after move");
    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(after_move_first));

    h.type_char('u');
    assert_eq!(board(&h).shown_hint(), None);
    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(first));

    h.type_char('r');
    assert_eq!(board(&h).shown_hint(), None);
    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(after_move_first));

    let _ = h.app.board_mut().restart(h.now);
    let restarted_first = session(&h).hint().expect("hint after restart");
    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(restarted_first));

    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(seed + 1),
        undo_allowed: true,
    });
    h.lines();
    let fresh_first = session(&h).hint().expect("hint on new deal");
    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(fresh_first));
}

#[test]
fn hint_for_a_run_focuses_the_exact_depth_so_enter_picks_it_up() {
    let (seed, prefix) = find_position_matching(
        FREECELL,
        |_, hints| matches!(hints.first(), Some(Move::Transfer { count, .. }) if *count >= 2),
    );
    let mut h = resumed(FREECELL, seed, &prefix);
    let Some(Move::Transfer { from, count, .. }) = session(&h).hint() else {
        panic!("expected multi-card transfer hint");
    };
    assert!(count >= 2);
    h.type_char('h');
    assert_eq!(cursor(&h), (from, usize::from(count)));
    h.press(KeyCode::Enter);
    assert_eq!(pick_of(&h), Some((from, count, None)));
}

#[test]
fn hint_for_pyramid_stock_pair_focuses_the_non_stock_card() {
    let (seed, prefix) = find_position_matching(PYRAMID, |_, hints| {
        hints
            .iter()
            .any(|mv| matches!(mv, Move::Remove { first: PileRef::Stock, second: Some(p) } if *p != PileRef::Stock))
    });
    let mut h = resumed(PYRAMID, seed, &prefix);
    let hints = session(&h).hints();
    let target_idx = hints
        .iter()
        .position(|mv| matches!(mv, Move::Remove { first: PileRef::Stock, second: Some(p) } if *p != PileRef::Stock))
        .expect("stock pair hint exists");
    let Move::Remove {
        second: Some(partner),
        ..
    } = hints[target_idx]
    else {
        panic!("expected pair removal");
    };

    for _ in 0..=target_idx {
        h.type_char('h');
    }
    assert_eq!(cursor(&h), (partner, 1));
    assert_eq!(
        board(&h).marks().hints.first().map(|c| c.pile),
        Some(partner)
    );
    let text = h.text();
    let stock_pos = text.find("(Stock)").expect("Stock named in hint text");
    let hint_pos = text.find("Hint: remove").expect("Hint label shown");
    assert!(hint_pos < stock_pos);

    h.press(KeyCode::Enter);
    assert_eq!(pick_of(&h), Some((partner, 1, None)));
}

#[test]
fn hint_while_carrying_shows_hint_and_keeps_card_focus_and_targets() {
    let mut h = start(KLONDIKE, 5);
    let hints = session(&h).hints();
    assert!(hints.len() >= 2);
    let Some(Move::Transfer { from, count, .. }) = hints.first().copied() else {
        panic!("seed 5 hints a transfer");
    };
    h.app.board_mut().cursor = crate::screens::board::cursor::Cursor {
        pile: from,
        depth: usize::from(count),
    };
    h.press(KeyCode::Enter);
    let picked = pick_of(&h).expect("card picked up");
    h.press(KeyCode::Tab);
    let before_cursor = cursor(&h);
    let before_targets = board(&h).marks().targets;
    let before_cues = cues(&h).len();

    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(hints[0]));
    assert_eq!(pick_of(&h), Some(picked));
    assert_eq!(cursor(&h), before_cursor);
    assert_eq!(board(&h).marks().targets, before_targets);
    assert_eq!(status(&h), None);
    assert_eq!(&cues(&h)[before_cues..], &[SoundCue::Hint]);
    assert_eq!(board(&h).assist().hints, 1);

    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(hints[1]));
    assert_eq!(pick_of(&h), Some(picked));
    assert_eq!(cursor(&h), before_cursor);
    assert_eq!(board(&h).marks().targets, before_targets);
    assert_eq!(board(&h).assist().hints, 2);
}

#[test]
fn stock_hint_focuses_stock_and_enter_draws() {
    let mut s = Session::new(KLONDIKE, 5);
    let mut prefix = Vec::new();
    while let Some(mv) = s.hint().filter(|mv| *mv != Move::Stock) {
        assert_eq!(s.apply(mv), Ok(()));
        prefix.push(mv);
    }
    assert_eq!(s.hint(), Some(Move::Stock));
    let mut h = resumed(KLONDIKE, 5, &prefix);
    h.type_char('h');
    assert_eq!(cursor(&h), (PileRef::Stock, 1));
    assert_eq!(board(&h).shown_hint(), Some(Move::Stock));
    let before = moves_made(&h);
    h.press(KeyCode::Enter);
    assert_eq!(moves_made(&h), before + 1);
}

#[test]
fn full_hint_second_press_cycles_without_reasking_the_solver() {
    let (seed, prefix) = find_position_matching(KLONDIKE, |_, hints| hints.len() >= 2);
    let mut h = resumed(KLONDIKE, seed, &prefix);
    h.app.apply(Effect::Apply(Settings {
        hint_mode: HintMode::Full,
        ..Settings::default()
    }));
    h.lines();
    let hints = session(&h).hints();
    assert!(hints.len() >= 2);

    h.app.board_mut().show_best_move(hints[0]);
    assert_eq!(board(&h).shown_hint(), Some(hints[0]));

    h.type_char('h');
    assert_eq!(status(&h), None);
    assert_eq!(board(&h).shown_hint(), Some(hints[1]));
}

fn press_hint(h: &mut Harness) -> Effect {
    use crate::action::{BoardCommand, BoardInput};
    use crate::audio::AudioStatus;
    use crate::glyphs::{GlyphMode, Glyphs};
    use crate::test_support::TRUE_COLOR;
    use crate::theme::{Theme, ThemeId};
    use crate::view::ViewCtx;
    use ratatui::crossterm::event::KeyEvent;

    let settings = h.app.settings().clone();
    let ctx = ViewCtx {
        theme: &Theme::new(ThemeId::Dark, TRUE_COLOR.color),
        glyphs: &Glyphs::new(GlyphMode::Unicode),
        settings: &settings,
        caps: &TRUE_COLOR,
        audio_status: AudioStatus::Ready,
        sound_styles: &[],
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: h.now,
        font: Default::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let key = KeyEvent::from(KeyCode::Char('h'));
    h.app
        .board_mut()
        .handle(&key, Some(BoardInput::Command(BoardCommand::Hint)), &ctx)
}

#[test]
fn switching_hint_mode_clears_cycle_and_asks_solver_for_full() {
    let (seed, prefix) = find_position_matching(KLONDIKE, |_, hints| hints.len() >= 2);
    let mut h = resumed(KLONDIKE, seed, &prefix);
    let player_hints = session(&h).hints();
    assert!(player_hints.len() >= 2);

    h.type_char('h');
    assert_eq!(board(&h).shown_hint(), Some(player_hints[0]));

    h.app.apply(Effect::Apply(Settings {
        hint_mode: HintMode::Full,
        ..Settings::default()
    }));
    h.lines();
    assert!(board(&h).shown_hint().is_some());
    assert_eq!(press_hint(&mut h), Effect::FullHint);

    h.app.board_mut().show_best_move(player_hints[1]);
    assert_eq!(board(&h).shown_hint(), Some(player_hints[1]));

    h.app.apply(Effect::Apply(Settings {
        hint_mode: HintMode::Player,
        ..Settings::default()
    }));
    h.lines();
    assert_eq!(press_hint(&mut h), Effect::None);
    assert_eq!(board(&h).shown_hint(), Some(player_hints[0]));
}

#[test]
fn hint_when_stuck_has_no_cycle_and_opens_no_moves_dialog() {
    let moves = hint_moves(PYRAMID, 0);
    let mut h = resumed(PYRAMID, 0, &moves);
    assert!(session(&h).legal_moves().is_empty());
    h.type_char('h');
    assert_eq!(h.app.modal(), Some(&Modal::no_moves(true)));
}
