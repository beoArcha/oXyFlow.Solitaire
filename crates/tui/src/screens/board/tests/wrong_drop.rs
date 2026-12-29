//! A card dragged where it may not lie: it goes back or it stays in hand, in a stacking game and in
//! a pair game, and the stays-in-hand state works like a click pick.

use oxysol_core::{DrawCount, PileRef, PyramidRules, Variant};
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::mouse::pile_cell;
use super::*;
use crate::action::Screen;
use crate::input::Input;
use crate::layout::{BoardGeometry, Hit};
use crate::settings::{Settings, WrongDrop};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const PYRAMID: Variant = Variant::Pyramid(PyramidRules::Relaxed);
const STACK_SEED: u64 = 5;
const PAIR_SEED: u64 = 13;
const HEADER: (u16, u16) = (0, 0);

fn start_with(variant: Variant, seed: u64, wrong_drop: WrongDrop) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            wrong_drop,
            ..Settings::for_caps(&TRUE_COLOR)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(seed),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn send(h: &mut Harness, kind: MouseEventKind, cell: (u16, u16)) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column: cell.0,
        row: cell.1,
        modifiers: KeyModifiers::NONE,
    }));
}

fn press(h: &mut Harness, cell: (u16, u16)) {
    send(h, MouseEventKind::Down(MouseButton::Left), cell);
}

fn release(h: &mut Harness, cell: (u16, u16)) {
    send(h, MouseEventKind::Up(MouseButton::Left), cell);
}

fn drag_to(h: &mut Harness, cell: (u16, u16)) {
    send(h, MouseEventKind::Drag(MouseButton::Left), cell);
}

fn click(h: &mut Harness, cell: (u16, u16)) {
    press(h, cell);
    release(h, cell);
}

fn right_click(h: &mut Harness, cell: (u16, u16)) {
    send(h, MouseEventKind::Down(MouseButton::Right), cell);
}

fn geometry(h: &Harness) -> BoardGeometry {
    match board(h).placed() {
        Some(geometry) => geometry.clone(),
        None => unreachable!("every test starts a game"),
    }
}

fn cells(area: Rect) -> impl Iterator<Item = (u16, u16)> {
    (area.y..area.bottom())
        .flat_map(move |row| (area.x..area.right()).map(move |column| (column, row)))
}

fn card_cell(h: &Harness, pile: PileRef, index: usize) -> (u16, u16) {
    let geometry = geometry(h);
    let rect = geometry
        .pile(pile)
        .and_then(|pile| pile.cards.get(index))
        .copied()
        .expect("the card is visible");
    let wanted = Hit {
        pile,
        card: Some(index),
    };
    cells(rect)
        .find(|&(column, row)| geometry.hit(column, row) == Some(wanted))
        .expect("a cell of the card hits it")
}

fn must_pile_cell(h: &Harness, pile: PileRef) -> (u16, u16) {
    pile_cell(h, pile).expect("the pile is visible")
}

fn stacking_source(h: &Harness) -> (PileRef, usize, PileRef) {
    let (from, to, count) = first_transfer(h).expect("the seed offers a transfer");
    let index = pile_len(h, from) - usize::from(count);
    (from, index, to)
}

fn pair_source() -> (PileRef, PileRef) {
    (
        PileRef::Pyramid { row: 6, index: 4 },
        PileRef::Pyramid { row: 6, index: 5 },
    )
}

fn refusing_cell(h: &Harness, source: PileRef) -> ((u16, u16), &'static str) {
    let accepted = board(h).marks().targets;
    let cell = geometry(h)
        .piles
        .iter()
        .map(|pile| pile.pile)
        .filter(|pile| *pile != source && !accepted.contains(pile) && pile_len(h, *pile) > 0)
        .find_map(|pile| pile_cell(h, pile))
        .expect("a pile refuses the card");
    (cell, "board.error.target_rejects")
}

fn pyramid_refusing_cell(
    h: &Harness,
    source: PileRef,
    target: PileRef,
) -> ((u16, u16), &'static str) {
    let accepted = board(h).marks().targets;
    let pile = (0..7)
        .map(|index| PileRef::Pyramid { row: 6, index })
        .find(|pile| {
            *pile != source && *pile != target && !accepted.contains(pile) && pile_len(h, *pile) > 0
        })
        .expect("another free card refuses the pair");
    (must_pile_cell(h, pile), "board.error.not_a_pair")
}

fn drag_from_to(h: &mut Harness, from: (u16, u16), to: (u16, u16)) {
    press(h, from);
    drag_to(h, to);
    release(h, to);
}

fn assert_goes_back(
    h: &mut Harness,
    source: PileRef,
    depth: usize,
    from: (u16, u16),
    to: (u16, u16),
    status_key: Option<&str>,
) {
    drag_from_to(h, from, to);
    assert_eq!(moves_made(h), 0);
    assert!(!board(h).carrying(), "the card goes back");
    assert!(board(h).marks().targets.is_empty());
    assert_eq!(cursor(h), (source, depth));
    assert_eq!(status(h), status_key);
}

fn assert_stays_in_hand(
    h: &mut Harness,
    source: PileRef,
    depth: usize,
    from: (u16, u16),
    to: (u16, u16),
    status_key: Option<&str>,
) {
    drag_from_to(h, from, to);
    assert_eq!(moves_made(h), 0);
    assert!(board(h).carrying(), "the card stays in hand");
    assert!(!board(h).marks().targets.is_empty());
    assert_eq!(cursor(h), (source, depth));
    assert_eq!(status(h), status_key);
}

#[test]
fn a_wrong_drop_goes_back_by_default_and_says_why_in_klondike() {
    let mut h = start_with(KLONDIKE, STACK_SEED, WrongDrop::Back);
    let (source, index, _) = stacking_source(&h);
    let from = card_cell(&h, source, index);
    let (to, reason) = refusing_cell(&h, source);
    let depth = pile_len(&h, source) - index;
    assert_goes_back(&mut h, source, depth, from, to, Some(reason));
}

#[test]
fn a_wrong_drop_beside_every_pile_goes_back_in_klondike() {
    let mut h = start_with(KLONDIKE, STACK_SEED, WrongDrop::Back);
    let (source, index, _) = stacking_source(&h);
    let from = card_cell(&h, source, index);
    let depth = pile_len(&h, source) - index;
    assert_goes_back(&mut h, source, depth, from, HEADER, None);
}

#[test]
fn a_wrong_drop_stays_in_hand_and_a_click_places_it_in_klondike() {
    let mut h = start_with(KLONDIKE, STACK_SEED, WrongDrop::StayInHand);
    let (source, index, target) = stacking_source(&h);
    let from = card_cell(&h, source, index);
    let (to, reason) = refusing_cell(&h, source);
    let depth = pile_len(&h, source) - index;
    let expected_marks = {
        let mut clean = start_with(KLONDIKE, STACK_SEED, WrongDrop::StayInHand);
        let cell = card_cell(&clean, source, index);
        click(&mut clean, cell);
        board(&clean).marks()
    };
    assert_stays_in_hand(&mut h, source, depth, from, to, Some(reason));
    assert_eq!(board(&h).marks(), expected_marks);
    let target_cell = must_pile_cell(&h, target);
    click(&mut h, target_cell);
    assert_eq!(moves_made(&h), 1);
    assert!(!board(&h).carrying());
}

#[test]
fn a_wrong_drop_beside_every_pile_stays_in_hand_and_esc_puts_it_back() {
    let mut h = start_with(KLONDIKE, STACK_SEED, WrongDrop::StayInHand);
    let (source, index, _) = stacking_source(&h);
    let from = card_cell(&h, source, index);
    let depth = pile_len(&h, source) - index;
    assert_stays_in_hand(&mut h, source, depth, from, HEADER, None);
    h.press(KeyCode::Esc);
    assert!(!board(&h).carrying());
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(moves_made(&h), 0);
    assert!(board(&h).marks().targets.is_empty());
}

#[test]
fn a_wrong_drop_stays_in_hand_and_a_right_click_puts_it_back() {
    let mut h = start_with(KLONDIKE, STACK_SEED, WrongDrop::StayInHand);
    let (source, index, _) = stacking_source(&h);
    let from = card_cell(&h, source, index);
    let (to, _) = refusing_cell(&h, source);
    let depth = pile_len(&h, source) - index;
    drag_from_to(&mut h, from, to);
    assert!(board(&h).carrying());
    assert_eq!(cursor(&h), (source, depth));
    right_click(&mut h, from);
    assert!(!board(&h).carrying());
    assert_eq!(moves_made(&h), 0);
    assert_eq!(h.app.screen(), Screen::Board);
}

#[test]
fn a_wrong_drop_goes_back_in_pyramid() {
    let mut h = start_with(PYRAMID, PAIR_SEED, WrongDrop::Back);
    let (source, target) = pair_source();
    let from = card_cell(&h, source, 0);
    let (to, reason) = pyramid_refusing_cell(&h, source, target);
    assert_goes_back(&mut h, source, 1, from, to, Some(reason));
}

#[test]
fn a_wrong_drop_beside_every_pile_goes_back_in_pyramid() {
    let mut h = start_with(PYRAMID, PAIR_SEED, WrongDrop::Back);
    let (source, _) = pair_source();
    let from = card_cell(&h, source, 0);
    assert_goes_back(&mut h, source, 1, from, HEADER, None);
}

#[test]
fn a_wrong_drop_stays_in_hand_and_a_click_places_the_pair_in_pyramid() {
    let mut h = start_with(PYRAMID, PAIR_SEED, WrongDrop::StayInHand);
    let (source, target) = pair_source();
    let from = card_cell(&h, source, 0);
    let (to, reason) = pyramid_refusing_cell(&h, source, target);
    let expected_marks = {
        let mut clean = start_with(PYRAMID, PAIR_SEED, WrongDrop::StayInHand);
        let cell = card_cell(&clean, source, 0);
        click(&mut clean, cell);
        board(&clean).marks()
    };
    assert_stays_in_hand(&mut h, source, 1, from, to, Some(reason));
    assert_eq!(board(&h).marks(), expected_marks);
    let target_cell = must_pile_cell(&h, target);
    click(&mut h, target_cell);
    assert_eq!(moves_made(&h), 1);
    assert_eq!(pile_len(&h, source), 0);
    assert_eq!(pile_len(&h, target), 0);
    assert!(!board(&h).carrying());
}

#[test]
fn a_wrong_drop_beside_every_pile_stays_in_hand_and_esc_puts_it_back_in_pyramid() {
    let mut h = start_with(PYRAMID, PAIR_SEED, WrongDrop::StayInHand);
    let (source, _) = pair_source();
    let from = card_cell(&h, source, 0);
    assert_stays_in_hand(&mut h, source, 1, from, HEADER, None);
    h.press(KeyCode::Esc);
    assert!(!board(&h).carrying());
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(moves_made(&h), 0);
    assert!(board(&h).marks().targets.is_empty());
}

#[test]
fn keyboard_moves_keep_the_card_in_hand_whatever_the_wrong_drop_setting() {
    for wrong_drop in WrongDrop::ALL {
        let mut h = start_with(KLONDIKE, STACK_SEED, wrong_drop);
        let (source, index, _) = stacking_source(&h);
        let (to, reason) = refusing_cell(&h, source);
        put_cursor(&mut h, source);
        h.app.board_mut().cursor.depth = pile_len(&h, source) - index;
        h.press(KeyCode::Enter);
        assert!(board(&h).carrying());
        let refused_pile = geometry(&h)
            .piles
            .iter()
            .map(|pile| pile.pile)
            .find(|pile| must_pile_cell(&h, *pile) == to)
            .expect("the refusing cell names a pile");
        put_cursor(&mut h, refused_pile);
        h.press(KeyCode::Enter);
        assert_eq!(status(&h), Some(reason));
        assert!(board(&h).carrying());
        assert_eq!(moves_made(&h), 0);
    }
}
