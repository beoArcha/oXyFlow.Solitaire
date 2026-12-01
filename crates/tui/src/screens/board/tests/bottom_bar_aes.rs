//! Bottom bar (`Do:` row) preference `a -> e -> s`, availability filtering, drop order,
//! moves panel and window entry for `e`, and 100x30 locale fit (O-116).

use oxysol_core::{DrawCount, Move, PileRef, PyramidRules, Variant, YukonRules};
use ratatui::crossterm::event::KeyCode;

use super::waste_quick::find_playable_waste;
use super::*;
use crate::action::Action;
use crate::app::Modal;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::primary_key;
use crate::screens::board::cursor::Cursor;
use crate::settings::{Aids, Settings};
use crate::widgets::moves::MoveEntry;

const KLONDIKE_ONE: Variant = Variant::Klondike(DrawCount::One);
const KLONDIKE_THREE: Variant = Variant::Klondike(DrawCount::Three);
const PYRAMID_CLASSIC: Variant = Variant::Pyramid(PyramidRules::Classic);
const PYRAMID_RELAXED: Variant = Variant::Pyramid(PyramidRules::Relaxed);
const AUSTRALIAN: Variant = Variant::Yukon(YukonRules::Australian);

const WASTE_VARIANTS: [Variant; 4] = [KLONDIKE_ONE, KLONDIKE_THREE, PYRAMID_RELAXED, AUSTRALIAN];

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
    h.app.apply(Effect::Quick(Aids {
        quick_move,
        ..Settings::default().aids()
    }));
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
    session(h).game().piles().into_iter().find_map(|snapshot| {
        let pile = snapshot.pile;
        let is_board = !matches!(pile, PileRef::Stock | PileRef::Waste);
        let has_move = moves.iter().any(|mv| match *mv {
            Move::Transfer { from, .. } => from == pile,
            Move::Remove { first, second } => first == pile || second == Some(pile),
            Move::Stock => false,
        });
        (is_board && !has_move).then_some(pile)
    })
}

fn find_all_three_ready(variant: Variant) -> (Harness, PileRef) {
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
                let wide = do_segments_for(&h, 200);
                if action_pos(&wide, Action::QuickMove).is_some()
                    && action_pos(&wide, Action::WasteQuickMove).is_some()
                    && action_pos(&wide, Action::Stock).is_some()
                {
                    return (h, pile);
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

fn do_segments_for(h: &Harness, width: usize) -> Vec<(Option<Action>, String)> {
    let guidance = board(h).guidance().expect("board has guidance");
    guidance
        .do_segments(width)
        .into_iter()
        .filter(|segment| segment.action.is_some())
        .map(|segment| (segment.action, segment.text))
        .collect()
}

fn action_pos(segments: &[(Option<Action>, String)], action: Action) -> Option<usize> {
    segments.iter().position(|(a, _)| *a == Some(action))
}

fn drop_width(h: &Harness, action: Action) -> Option<usize> {
    (1..=200).rev().find(|&width| {
        let segs = do_segments_for(h, width);
        action_pos(&segs, action).is_none()
    })
}

fn waste_entry(h: &Harness) -> MoveEntry {
    board(h)
        .move_entries()
        .into_iter()
        .find(|entry| entry.action == Action::WasteQuickMove)
        .expect("moves list includes WasteQuickMove")
}

#[test]
fn when_all_three_are_available_they_appear_in_a_e_s_order_and_drop_s_then_e_then_a() {
    for variant in WASTE_VARIANTS {
        let (h, _) = find_all_three_ready(variant);
        let wide = do_segments_for(&h, 200);
        let pos_a = action_pos(&wide, Action::QuickMove).expect("a present at 200");
        let pos_e = action_pos(&wide, Action::WasteQuickMove).expect("e present at 200");
        let pos_s = action_pos(&wide, Action::Stock).expect("s present at 200");
        assert!(pos_a < pos_e && pos_e < pos_s, "{variant:?}: {wide:?}");

        let s_dropped_at = drop_width(&h, Action::Stock).expect("s drops when narrow");
        let e_dropped_at = drop_width(&h, Action::WasteQuickMove).expect("e drops when narrow");
        let a_dropped_at = drop_width(&h, Action::QuickMove).expect("a drops when narrow");
        assert!(
            s_dropped_at > e_dropped_at && e_dropped_at > a_dropped_at,
            "{variant:?}: s@{s_dropped_at} e@{e_dropped_at} a@{a_dropped_at}"
        );

        let at_100 = do_segments_for(&h, 100);
        assert!(
            action_pos(&at_100, Action::Stock).is_none()
                && action_pos(&at_100, Action::WasteQuickMove).is_none(),
            "{variant:?} at 100: {at_100:?}"
        );
    }
}

#[test]
fn unavailable_a_gives_its_room_to_e_and_s() {
    for variant in WASTE_VARIANTS {
        let (mut h, _) = find_all_three_ready(variant);
        let Some(blocked) = unmovable_pile(&h) else {
            continue;
        };
        put_cursor(&mut h, blocked);
        let segs_wide = do_segments_for(&h, 130);
        assert!(action_pos(&segs_wide, Action::QuickMove).is_none());
        let pos_e = action_pos(&segs_wide, Action::WasteQuickMove).expect("e takes room at 130");
        let pos_s = action_pos(&segs_wide, Action::Stock).expect("s takes room at 130");
        assert!(pos_e < pos_s, "{variant:?}: {segs_wide:?}");

        let segs_100 = do_segments_for(&h, 100);
        assert!(action_pos(&segs_100, Action::QuickMove).is_none());
        assert!(
            action_pos(&segs_100, Action::WasteQuickMove).is_some(),
            "{variant:?} at 100 without a: {segs_100:?}"
        );
    }
}

#[test]
fn cursor_on_waste_hides_e_and_shows_a() {
    for variant in WASTE_VARIANTS {
        let (mut h, _) = find_all_three_ready(variant);
        put_cursor(&mut h, PileRef::Waste);
        let segs = do_segments_for(&h, 200);
        assert!(
            action_pos(&segs, Action::QuickMove).is_some(),
            "{variant:?}: a plays waste"
        );
        assert!(
            action_pos(&segs, Action::WasteQuickMove).is_none(),
            "{variant:?}: e hidden on waste"
        );
        assert!(waste_entry(&h).active, "{variant:?}");
    }
}

#[test]
fn exhausted_stock_hides_s_while_keeping_a_and_e() {
    let mut h = game_in(Locale::EnUs, PYRAMID_CLASSIC, 1, (200, 60));
    while legal(&h).contains(&Move::Stock) {
        h.type_char('s');
    }
    assert!(!legal(&h).contains(&Move::Stock));
    let segs = do_segments_for(&h, 200);
    assert!(action_pos(&segs, Action::Stock).is_none());
    assert!(!waste_entry(&h).active || action_pos(&segs, Action::WasteQuickMove).is_some());

    let mut aus = game_in(Locale::EnUs, AUSTRALIAN, 5, (200, 60));
    while legal(&aus).contains(&Move::Stock) {
        aus.type_char('s');
    }
    assert!(!legal(&aus).contains(&Move::Stock));
    let segs_aus = do_segments_for(&aus, 200);
    assert!(action_pos(&segs_aus, Action::Stock).is_none());
}

#[test]
fn quick_move_off_hides_a_and_e_and_lets_s_stand_alone() {
    for variant in WASTE_VARIANTS {
        let (mut h, _) = find_all_three_ready(variant);
        set_quick_move(&mut h, false);
        let segs = do_segments_for(&h, 100);
        assert!(action_pos(&segs, Action::QuickMove).is_none());
        assert!(action_pos(&segs, Action::WasteQuickMove).is_none());
        assert!(
            action_pos(&segs, Action::Stock).is_some(),
            "{variant:?}: s stands alone at 100"
        );
        let entry = waste_entry(&h);
        assert!(!entry.active);
        assert_eq!(
            entry.reason.as_deref(),
            Some(t("board.moves.reason.quick_off").as_ref())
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
        primary_key(Action::WasteQuickMove).unwrap_or_default()
    );
    assert_eq!(
        entry.reason.as_deref(),
        Some(t("board.moves.reason.blocked").as_ref())
    );

    let (mut h, _) = find_playable_waste(KLONDIKE_ONE);
    h.resize(130, 40);
    h.app.apply(Effect::Quick(Settings::default().aids()));
    let active_entry = waste_entry(&h);
    assert!(active_entry.active);
    assert_eq!(active_entry.reason, None);
    let label = active_entry.label.clone();
    assert!(h.text().contains(&label));

    let before = moves_made(&h);
    h.resize(100, 30);
    h.type_char('v');
    assert!(matches!(h.app.modal(), Some(Modal::Moves(_))));
    let window_text = h.text();
    assert!(window_text.contains(&label), "{window_text}");
    let Some((col, row)) = h.find(&label) else {
        panic!("{label:?} missing in moves window");
    };
    h.click(col + 1, row);
    assert_eq!(moves_made(&h), before + 1);

    let mut golf = game_in(Locale::EnUs, Variant::Golf, 5, (130, 40));
    let golf_entry = waste_entry(&golf);
    assert!(!golf_entry.active);
    assert_eq!(
        golf_entry.reason.as_deref(),
        Some(t("board.moves.reason.no_quick").as_ref())
    );
    golf.resize(100, 30);
    golf.type_char('v');
    assert!(golf.text().contains(&golf_entry.label));
    golf.press(KeyCode::Esc);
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
                for line in &lines {
                    assert!(
                        line.chars().count() <= 100,
                        "{locale:?} {variant:?}: {line}"
                    );
                }
                assert!(lines[29].starts_with(&do_prefix), "{locale:?} {variant:?}");
                if !legal(&h).contains(&Move::Stock) {
                    break;
                }
                h.type_char('s');
            }
            h.type_char('v');
            for line in h.lines() {
                assert!(
                    line.chars().count() <= 100,
                    "{locale:?} {variant:?} moves window: {line}"
                );
            }
            h.press(KeyCode::Esc);
        }
    }
    set_locale(Locale::EnUs);
}
