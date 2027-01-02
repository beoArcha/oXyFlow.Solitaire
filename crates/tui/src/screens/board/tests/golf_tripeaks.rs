//! One-key and one-click play to the waste in Golf and TriPeaks, double-click safety, refusals,
//! undo/redo, hints, drag-to-waste, labels, and arrow reachability of every pile.

use std::collections::{HashSet, VecDeque};
use std::time::Duration;

use oxysol_core::{Move, PileRef, Variant};
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use super::mouse::pile_cell;
use super::*;
use crate::action::{BoardInput, Nav};
use crate::input::Input;
use crate::screens::board::cursor::focusable;

const ONE_KEY_VARIANTS: [Variant; 2] = [Variant::Golf, Variant::TriPeaks];
const SEED: u64 = 5;

fn first_play(h: &mut Harness) -> PileRef {
    loop {
        if let Some(pile) = legal(h).into_iter().find_map(|mv| match mv {
            Move::Transfer {
                from,
                to: PileRef::Waste,
                count: 1,
            } => Some(from),
            _ => None,
        }) {
            return pile;
        }
        h.type_char('s');
    }
}

fn unplayable_pile(h: &Harness) -> PileRef {
    let legal_moves = legal(h);
    let variant = session(h).variant();
    session(h)
        .game()
        .piles()
        .into_iter()
        .find(|snapshot| {
            snapshot.pile != PileRef::Stock
                && snapshot.pile != PileRef::Waste
                && snapshot.cards.last().is_some_and(|card| card.face_up)
                && !legal_moves
                    .iter()
                    .any(|mv| matches!(mv, Move::Transfer { from, .. } if *from == snapshot.pile))
                && focusable(variant, snapshot)
        })
        .expect("deal has an unplayable face-up card")
        .pile
}

fn top_card_cell(h: &Harness, pile: PileRef) -> (u16, u16) {
    let geometry = placed(h);
    let len = pile_len(h, pile);
    if len == 0 {
        return pile_cell(h, pile).expect("empty pile is drawn");
    }
    let rect = *geometry
        .pile(pile)
        .and_then(|p| p.cards.get(len - 1))
        .expect("top card is drawn");
    let wanted = crate::layout::Hit {
        pile,
        card: Some(len - 1),
    };
    (rect.y..rect.bottom())
        .flat_map(move |row| (rect.x..rect.right()).map(move |col| (col, row)))
        .find(|&(col, row)| geometry.hit(col, row) == Some(wanted))
        .expect("top card has a hit cell")
}

fn click_pile(h: &mut Harness, pile: PileRef) -> (u16, u16) {
    let cell = top_card_cell(h, pile);
    h.click(cell.0, cell.1);
    cell
}

fn mouse_at(h: &mut Harness, kind: MouseEventKind, (column, row): (u16, u16)) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

fn drag_mouse(h: &mut Harness, from: PileRef, to: PileRef) {
    let start = top_card_cell(h, from);
    let end = top_card_cell(h, to);
    mouse_at(h, MouseEventKind::Down(MouseButton::Left), start);
    mouse_at(h, MouseEventKind::Drag(MouseButton::Left), end);
    mouse_at(h, MouseEventKind::Up(MouseButton::Left), end);
}

fn wait(h: &mut Harness, ms: u64) {
    h.now += Duration::from_millis(ms);
}

/// Finds a Golf deal and column where playing the top card immediately exposes another playable
/// card in the same column, so a careless double click would play two cards.
fn golf_with_stacked_plays() -> (Harness, PileRef) {
    for seed in 0..200 {
        let h = start(Variant::Golf, seed);
        for mv in legal(&h) {
            let Move::Transfer {
                from,
                to: PileRef::Waste,
                count: 1,
            } = mv
            else {
                continue;
            };
            let mut next = Session::new(Variant::Golf, seed);
            if next.apply(mv).is_ok()
                && next.legal_moves().iter().any(|follow| {
                    matches!(
                        follow,
                        Move::Transfer {
                            from: other,
                            to: PileRef::Waste,
                            count: 1,
                        } if *other == from
                    )
                })
            {
                return (h, from);
            }
        }
    }
    unreachable!("a Golf deal within seeds 0..200 has two consecutive playable cards in a column")
}

#[test]
fn one_enter_plays_a_playable_card_to_the_waste_in_golf_and_tripeaks() {
    for variant in ONE_KEY_VARIANTS {
        let mut h = start(variant, SEED);
        let from = first_play(&mut h);
        let waste_before = pile_len(&h, PileRef::Waste);
        let from_before = pile_len(&h, from);
        let moves_before = moves_made(&h);
        put_cursor(&mut h, from);
        h.audio.borrow_mut().cues.clear();

        h.press(KeyCode::Enter);

        assert_eq!(moves_made(&h), moves_before + 1, "{variant:?}");
        assert_eq!(
            pile_len(&h, PileRef::Waste),
            waste_before + 1,
            "{variant:?}"
        );
        assert_eq!(pile_len(&h, from), from_before - 1, "{variant:?}");
        assert!(!board(&h).carrying(), "{variant:?}");
        assert_eq!(cues(&h).first(), Some(&SoundCue::CardPlace), "{variant:?}");
        assert!(!cues(&h).contains(&SoundCue::CardPick), "{variant:?}");
    }
}

#[test]
fn one_click_plays_a_playable_card_to_the_waste_in_golf_and_tripeaks() {
    for variant in ONE_KEY_VARIANTS {
        let mut h = start(variant, SEED);
        let from = first_play(&mut h);
        let waste_before = pile_len(&h, PileRef::Waste);
        let from_before = pile_len(&h, from);
        let moves_before = moves_made(&h);
        h.lines();
        h.audio.borrow_mut().cues.clear();

        click_pile(&mut h, from);

        assert_eq!(moves_made(&h), moves_before + 1, "{variant:?}");
        assert_eq!(
            pile_len(&h, PileRef::Waste),
            waste_before + 1,
            "{variant:?}"
        );
        assert_eq!(pile_len(&h, from), from_before - 1, "{variant:?}");
        assert!(!board(&h).carrying(), "{variant:?}");
        assert_eq!(cues(&h).first(), Some(&SoundCue::CardPlace), "{variant:?}");
    }
}

#[test]
fn a_double_click_plays_only_one_card_in_golf_and_tripeaks() {
    let (mut golf, column) = golf_with_stacked_plays();
    golf.lines();
    let waste_before = pile_len(&golf, PileRef::Waste);
    let column_before = pile_len(&golf, column);
    let cell = top_card_cell(&golf, column);
    golf.click(cell.0, cell.1);
    golf.lines();
    let exposed = top_card_cell(&golf, column);
    wait(&mut golf, 150);
    golf.click(exposed.0, exposed.1);
    assert_eq!(moves_made(&golf), 1);
    assert_eq!(pile_len(&golf, PileRef::Waste), waste_before + 1);
    assert_eq!(pile_len(&golf, column), column_before - 1);
    assert!(!board(&golf).carrying());

    wait(&mut golf, 401);
    golf.click(exposed.0, exposed.1);
    assert_eq!(moves_made(&golf), 2);
    assert_eq!(pile_len(&golf, PileRef::Waste), waste_before + 2);
    assert_eq!(pile_len(&golf, column), column_before - 2);

    golf.type_char('u');
    golf.type_char('u');
    golf.lines();
    golf.click(cell.0, cell.1);
    golf.lines();
    golf.type_char('u');
    golf.lines();
    golf.click(cell.0, cell.1);
    golf.lines();
    golf.click(exposed.0, exposed.1);
    assert_eq!(moves_made(&golf), 1);
    assert_eq!(pile_len(&golf, column), column_before - 1);

    let mut tripeaks = start(Variant::TriPeaks, SEED);
    let peak = first_play(&mut tripeaks);
    let moves_before = moves_made(&tripeaks);
    let waste_before = pile_len(&tripeaks, PileRef::Waste);
    tripeaks.lines();
    let cell = top_card_cell(&tripeaks, peak);
    tripeaks.click(cell.0, cell.1);
    tripeaks.lines();
    wait(&mut tripeaks, 150);
    tripeaks.click(cell.0, cell.1);
    assert_eq!(moves_made(&tripeaks), moves_before + 1);
    assert_eq!(pile_len(&tripeaks, PileRef::Waste), waste_before + 1);
    assert!(!board(&tripeaks).carrying());
}

#[test]
fn an_unplayable_card_is_refused_and_never_stays_selected() {
    for variant in ONE_KEY_VARIANTS {
        let mut h = start(variant, SEED);
        let blocked = unplayable_pile(&h);
        put_cursor(&mut h, blocked);
        h.audio.borrow_mut().cues.clear();

        h.press(KeyCode::Enter);
        assert_eq!(status(&h), Some("board.status.no_targets"), "{variant:?}");
        assert_eq!(moves_made(&h), 0, "{variant:?}");
        assert!(!board(&h).carrying(), "{variant:?}");
        assert_eq!(cues(&h), vec![SoundCue::Illegal], "{variant:?}");

        h.lines();
        h.audio.borrow_mut().cues.clear();
        let cell = click_pile(&mut h, blocked);
        assert_eq!(status(&h), Some("board.status.no_targets"), "{variant:?}");
        assert_eq!(moves_made(&h), 0, "{variant:?}");
        assert!(!board(&h).carrying(), "{variant:?}");
        assert_eq!(cues(&h), vec![SoundCue::Illegal], "{variant:?}");

        wait(&mut h, 150);
        h.click(cell.0, cell.1);
        assert_eq!(status(&h), Some("board.status.no_targets"), "{variant:?}");
        assert_eq!(moves_made(&h), 0, "{variant:?}");
        assert!(!board(&h).carrying(), "{variant:?}");
    }
}

#[test]
fn undo_redo_hint_and_drag_still_work_in_golf_and_tripeaks() {
    for variant in ONE_KEY_VARIANTS {
        let mut h = start(variant, SEED);
        let from = first_play(&mut h);
        let waste_before = pile_len(&h, PileRef::Waste);
        let moves_before = moves_made(&h);

        put_cursor(&mut h, from);
        h.type_char('h');
        let hint_marks = board(&h).marks().hints;
        assert!(
            hint_marks.iter().any(|pos| pos.pile == PileRef::Waste)
                || hint_marks.iter().any(|pos| pos.pile == PileRef::Stock),
            "{variant:?} hint marks: {hint_marks:?}"
        );

        h.press(KeyCode::Enter);
        assert_eq!(moves_made(&h), moves_before + 1, "{variant:?}");
        assert_eq!(
            pile_len(&h, PileRef::Waste),
            waste_before + 1,
            "{variant:?}"
        );

        h.type_char('u');
        assert_eq!(moves_made(&h), moves_before, "{variant:?}");
        assert_eq!(pile_len(&h, PileRef::Waste), waste_before, "{variant:?}");

        h.type_char('r');
        assert_eq!(moves_made(&h), moves_before + 1, "{variant:?}");
        assert_eq!(
            pile_len(&h, PileRef::Waste),
            waste_before + 1,
            "{variant:?}"
        );

        h.type_char('u');
        h.lines();
        drag_mouse(&mut h, from, PileRef::Waste);
        assert_eq!(moves_made(&h), moves_before + 1, "{variant:?}");
        assert_eq!(
            pile_len(&h, PileRef::Waste),
            waste_before + 1,
            "{variant:?}"
        );
        assert!(!board(&h).carrying(), "{variant:?}");
    }
}

#[test]
fn golf_and_tripeaks_label_a_playable_card_as_to_waste() {
    for variant in ONE_KEY_VARIANTS {
        let mut h = start(variant, SEED);
        let from = first_play(&mut h);
        put_cursor(&mut h, from);
        h.resize(200, 40);
        let text = h.text();
        assert!(text.contains("Enter: to waste"), "{variant:?}: {text}");
        assert!(!text.contains("Enter: pick up"), "{variant:?}: {text}");
        let select_entry = board(&h)
            .move_entries()
            .into_iter()
            .find(|entry| entry.action == BoardInput::Nav(Nav::Select))
            .expect("select entry exists");
        assert_eq!(select_entry.label, "To waste", "{variant:?}");
        assert!(select_entry.active, "{variant:?}");
    }
}

#[test]
fn every_pile_is_reachable_by_arrow_keys_in_golf_and_tripeaks() {
    for variant in ONE_KEY_VARIANTS {
        let mut h = start(variant, SEED);
        h.lines();
        let piles = session(&h).game().piles();
        let expected: HashSet<PileRef> = piles
            .iter()
            .filter(|snapshot| focusable(variant, snapshot))
            .map(|snapshot| snapshot.pile)
            .collect();
        let start_state = cursor(&h);
        let mut seen_states = HashSet::from([start_state]);
        let mut queue = VecDeque::from([start_state]);
        while let Some((pile, depth)) = queue.pop_front() {
            for key in [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right] {
                h.app.board_mut().cursor = crate::screens::board::cursor::Cursor { pile, depth };
                h.press(key);
                let next = cursor(&h);
                if seen_states.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        let seen: HashSet<PileRef> = seen_states.into_iter().map(|(pile, _)| pile).collect();
        assert_eq!(seen, expected, "{variant:?}");
    }
}

#[test]
fn guide_and_rules_pages_describe_waste_play_only_for_golf_and_tripeaks() {
    use oxysol_core::GameFamily;

    for family in GameFamily::ALL {
        let page = crate::game_ui::family_ui(family).page;
        let has_control = |key: &str| page.controls.iter().any(|c| c.text == key);
        if matches!(family, GameFamily::Golf | GameFamily::TriPeaks) {
            assert!(has_control("rules.control.select_waste"), "{family:?}");
            assert!(!has_control("rules.control.select"), "{family:?}");
            assert_eq!(
                page.controls_note, "rules.control.mouse_waste",
                "{family:?}"
            );
        } else {
            assert!(!has_control("rules.control.select_waste"), "{family:?}");
            assert_ne!(
                page.controls_note, "rules.control.mouse_waste",
                "{family:?}"
            );
            if !matches!(family, GameFamily::Pyramid | GameFamily::MonteCarlo) {
                assert!(has_control("rules.control.select"), "{family:?}");
            }
        }
    }

    for variant in ONE_KEY_VARIANTS {
        let mut h = start(variant, SEED);
        h.resize(130, 40);
        let text = h.text();
        assert!(text.contains("play to waste"), "{variant:?}: {text}");
        assert!(text.contains("Click: play to waste"), "{variant:?}: {text}");
        assert!(!text.contains("pick up / drop"), "{variant:?}: {text}");
        assert!(
            !text.contains("Click: pick up, drop"),
            "{variant:?}: {text}"
        );
    }
    let mut klondike = start(Variant::Klondike(oxysol_core::DrawCount::One), SEED);
    klondike.resize(130, 40);
    let text = klondike.text();
    assert!(text.contains("pick up / drop"), "{text}");
    assert!(text.contains("Click: pick up, drop"), "{text}");
    assert!(!text.contains("play to waste"), "{text}");
    assert!(!text.contains("Click: play to waste"), "{text}");
}
