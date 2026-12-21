//! Bottom bar (`Do:` row) preference `a -> e -> s`, availability filtering, drop order,
//! moves panel and window entry for `e`, and 100x30 locale fit (O-116).

use oxysol_core::{DrawCount, Move, PileRef, PyramidRules, Variant, YukonRules};
use ratatui::crossterm::event::KeyCode;

use super::footer::board_game;
use super::waste_quick::find_playable_waste;
use super::*;
use crate::action::{Action, BoardCommand, BoardInput};
use crate::app::Modal;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::primary_key;
use crate::screens::board::cursor::Cursor;
use crate::settings::Settings;
use crate::widgets::moves::MoveEntry;

const KLONDIKE_ONE: Variant = Variant::Klondike(DrawCount::One);
const KLONDIKE_THREE: Variant = Variant::Klondike(DrawCount::Three);
const PYRAMID_CLASSIC: Variant = Variant::Pyramid(PyramidRules::Classic);
const PYRAMID_RELAXED: Variant = Variant::Pyramid(PyramidRules::Relaxed);
const AUSTRALIAN: Variant = Variant::Yukon(YukonRules::Australian);
const WASTE_VARIANTS: [Variant; 4] = [KLONDIKE_ONE, KLONDIKE_THREE, PYRAMID_RELAXED, AUSTRALIAN];

fn game_in(locale: Locale, variant: Variant, seed: u64, (w, h): (u16, u16)) -> Harness {
    let mut harness = board_game(locale, variant, seed, w, h);
    let settings = Settings {
        moves_panel: false,
        ..harness.app.settings().clone()
    };
    harness.app.apply(Effect::Apply(settings));
    set_locale(locale);
    harness.lines();
    harness
}

fn set_quick_move(h: &mut Harness, quick_move: bool) {
    let settings = Settings {
        quick_move,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(settings));
    h.lines();
}

fn movable_away_from_waste(h: &Harness) -> Option<(PileRef, usize)> {
    legal(h).into_iter().find_map(|mv| match mv {
        Move::Transfer { from, count, .. } if !matches!(from, PileRef::Stock | PileRef::Waste) => {
            Some((from, usize::from(count)))
        }
        Move::Remove { first, .. } if !matches!(first, PileRef::Stock | PileRef::Waste) => {
            Some((first, 1))
        }
        _ => None,
    })
}

fn unmovable_pile(h: &Harness) -> Option<PileRef> {
    let moves = legal(h);
    session(h).game().piles().into_iter().find_map(|s| {
        let board_pile = !matches!(s.pile, PileRef::Stock | PileRef::Waste);
        let used = moves.iter().any(|mv| match *mv {
            Move::Transfer { from, .. } | Move::Extract { from, .. } => from == s.pile,
            Move::Remove { first, second } => first == s.pile || second == Some(s.pile),
            Move::Stock | Move::Redeal => false,
        });
        (board_pile && !used).then_some(s.pile)
    })
}

fn find_all_three_ready(variant: Variant) -> Harness {
    for seed in 1..120_u64 {
        let mut h = game_in(Locale::EnUs, variant, seed, (200, 60));
        for _ in 0..24 {
            let moves = legal(&h);
            let stock_ok = moves.contains(&Move::Stock);
            let waste_ok = moves.iter().any(|mv| mv.source() == Some(PileRef::Waste));
            if stock_ok
                && waste_ok
                && let Some((pile, depth)) = movable_away_from_waste(&h)
            {
                h.app.board_mut().cursor = Cursor { pile, depth };
                let wide = do_actions(&h, 200);
                if pos(&wide, BoardCommand::QuickMove).is_some()
                    && pos(&wide, BoardCommand::WasteQuickMove).is_some()
                    && pos(&wide, BoardCommand::Stock).is_some()
                {
                    return h;
                }
            }
            if !stock_ok {
                break;
            }
            h.type_char('s');
        }
    }
    unreachable!("{variant:?} has a position with a, e, and s available")
}

fn do_actions(h: &Harness, width: usize) -> Vec<Action> {
    let guidance = board(h).guidance().expect("board has guidance");
    guidance
        .do_segments(width)
        .into_iter()
        .filter_map(|s| s.action)
        .collect()
}

fn pos(actions: &[Action], action: impl Into<Action>) -> Option<usize> {
    let action = action.into();
    actions.iter().position(|&a| a == action)
}

fn drop_width(h: &Harness, action: impl Into<Action>) -> usize {
    let action = action.into();
    (1..=200)
        .rev()
        .find(|&width| pos(&do_actions(h, width), action).is_none())
        .expect("action drops when row narrows")
}

fn waste_entry(h: &Harness) -> MoveEntry {
    board(h)
        .move_entries()
        .into_iter()
        .find(|e| e.action == BoardInput::Command(BoardCommand::WasteQuickMove))
        .expect("moves list includes WasteQuickMove")
}

#[test]
fn when_all_three_are_available_they_appear_in_a_e_s_order_and_drop_s_then_e_then_a() {
    for variant in WASTE_VARIANTS {
        let h = find_all_three_ready(variant);
        let wide = do_actions(&h, 200);
        let a = pos(&wide, BoardCommand::QuickMove).expect("a at 200");
        let e = pos(&wide, BoardCommand::WasteQuickMove).expect("e at 200");
        let s = pos(&wide, BoardCommand::Stock).expect("s at 200");
        assert!(a < e && e < s, "{variant:?}: {wide:?}");
        let (sa, ea, aa) = (
            drop_width(&h, BoardCommand::Stock),
            drop_width(&h, BoardCommand::WasteQuickMove),
            drop_width(&h, BoardCommand::QuickMove),
        );
        assert!(sa > ea && ea > aa, "{variant:?}: s@{sa} e@{ea} a@{aa}");
        let at_100 = do_actions(&h, 100);
        assert!(
            pos(&at_100, BoardCommand::Stock).is_none()
                && pos(&at_100, BoardCommand::WasteQuickMove).is_none()
        );
    }
}

#[test]
fn unavailable_a_gives_its_room_to_e_and_s() {
    for variant in WASTE_VARIANTS {
        let mut h = find_all_three_ready(variant);
        let Some(blocked) = unmovable_pile(&h) else {
            continue;
        };
        put_cursor(&mut h, blocked);
        let wide = do_actions(&h, 130);
        assert!(pos(&wide, BoardCommand::QuickMove).is_none());
        let e = pos(&wide, BoardCommand::WasteQuickMove).expect("e takes room at 130");
        let s = pos(&wide, BoardCommand::Stock).expect("s takes room at 130");
        assert!(e < s, "{variant:?}: {wide:?}");
        let at_100 = do_actions(&h, 100);
        assert!(pos(&at_100, BoardCommand::QuickMove).is_none());
        assert!(
            pos(&at_100, BoardCommand::WasteQuickMove).is_some(),
            "{variant:?} at 100"
        );
    }
}

#[test]
fn cursor_on_waste_hides_e_and_shows_a() {
    for variant in WASTE_VARIANTS {
        let mut h = find_all_three_ready(variant);
        put_cursor(&mut h, PileRef::Waste);
        let segs = do_actions(&h, 200);
        assert!(pos(&segs, BoardCommand::QuickMove).is_some(), "{variant:?}");
        assert!(
            pos(&segs, BoardCommand::WasteQuickMove).is_none(),
            "{variant:?}"
        );
        assert!(waste_entry(&h).active, "{variant:?}");
    }
}

#[test]
fn exhausted_stock_hides_s_while_keeping_a_and_e() {
    for (variant, seed) in [(PYRAMID_CLASSIC, 1), (AUSTRALIAN, 5)] {
        let mut h = game_in(Locale::EnUs, variant, seed, (200, 60));
        while legal(&h).contains(&Move::Stock) {
            h.type_char('s');
        }
        assert!(!legal(&h).contains(&Move::Stock));
        assert!(pos(&do_actions(&h, 200), BoardCommand::Stock).is_none());
    }
}

#[test]
fn quick_move_off_hides_a_and_e_and_lets_s_stand_alone() {
    for variant in WASTE_VARIANTS {
        let mut h = find_all_three_ready(variant);
        set_quick_move(&mut h, false);
        let segs = do_actions(&h, 100);
        assert!(pos(&segs, BoardCommand::QuickMove).is_none());
        assert!(pos(&segs, BoardCommand::WasteQuickMove).is_none());
        assert!(
            pos(&segs, BoardCommand::Stock).is_some(),
            "{variant:?}: s stands alone"
        );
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
fn moves_panel_and_window_list_e_when_available_and_explain_when_unavailable() {
    let empty = game_in(Locale::EnUs, KLONDIKE_ONE, 5, (130, 40));
    let entry = waste_entry(&empty);
    assert!(!entry.active);
    assert_eq!(
        entry.key,
        primary_key(BoardCommand::WasteQuickMove).unwrap_or_default()
    );
    assert_eq!(
        entry.reason.as_deref(),
        Some(t("board.moves.reason.blocked").as_ref())
    );

    let (mut h, _) = find_playable_waste(KLONDIKE_ONE);
    h.resize(130, 40);
    h.app.apply(Effect::Apply(Settings {
        moves_panel: h.app.settings().moves_panel,
        ..Settings::default()
    }));
    let active_entry = waste_entry(&h);
    assert!(active_entry.active && active_entry.reason.is_none());
    let label = active_entry.label;
    assert!(h.text().contains(&label));

    let before = moves_made(&h);
    h.resize(100, 30);
    h.lines();
    h.type_char('v');
    assert!(matches!(h.app.modal(), Some(Modal::Moves(_))));
    let (col, row) = h.find(&label).expect("label in moves window");
    h.click(col + 1, row);
    assert_eq!(moves_made(&h), before + 1);

    for variant in [Variant::Golf, Variant::TriPeaks] {
        let mut h = game_in(Locale::EnUs, variant, 5, (130, 40));
        assert!(
            !board(&h)
                .move_entries()
                .iter()
                .any(|entry| entry.action == BoardInput::Command(BoardCommand::WasteQuickMove)),
            "{variant:?} must not list WasteQuickMove"
        );
        h.resize(100, 30);
        h.type_char('v');
        assert!(!h.text().contains("Waste quick move"), "{variant:?}");
        h.press(KeyCode::Esc);
    }
}

#[test]
fn every_offered_locale_fits_at_100x30_in_every_waste_variant() {
    for locale in Locale::offered() {
        for variant in WASTE_VARIANTS {
            let mut h = game_in(locale, variant, 5, (100, 30));
            set_locale(locale);
            let do_prefix = tf("board.action.possible", &[("text", "")])
                .trim_end()
                .to_owned();
            for _ in 0..3 {
                let lines = h.lines();
                assert_eq!(lines.len(), 30);
                assert!(
                    lines.iter().all(|l| l.chars().count() <= 100),
                    "{locale:?} {variant:?}"
                );
                assert!(lines[29].starts_with(&do_prefix), "{locale:?} {variant:?}");
                if !legal(&h).contains(&Move::Stock) {
                    break;
                }
                h.type_char('s');
            }
            h.type_char('v');
            assert!(
                h.lines().iter().all(|l| l.chars().count() <= 100),
                "{locale:?} {variant:?}"
            );
            h.press(KeyCode::Esc);
        }
    }
    set_locale(Locale::EnUs);
}
