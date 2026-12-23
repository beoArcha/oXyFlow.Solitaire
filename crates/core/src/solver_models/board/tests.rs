use super::*;
use crate::pile::PileSnapshot;
use crate::solver_models::face::rank;
use crate::solver_models::hash::PositionHash;
use crate::solver_models::tests::{foundations, pile};

const ACE_OF_CLUBS: Face = 0;
const TWO_OF_CLUBS: Face = 1;
const ACE_OF_DIAMONDS: Face = 13;

fn home(count_from: PileRef, slot: u8) -> Move {
    transfer(count_from, PileRef::Foundation(slot), 1)
}

fn settled(
    piles: &[PileSnapshot],
    settle_waste: bool,
    is_safe: impl Fn(&Foundations, Face) -> bool,
) -> Vec<Move> {
    let mut moves = Vec::new();
    settle_foundations(
        &mut Foundations::from_piles(piles).unwrap(),
        &mut Columns::<3, 4>::from_piles(piles).unwrap(),
        &mut Talon::<4>::from_piles(piles).unwrap(),
        settle_waste,
        is_safe,
        &mut moves,
    );
    moves
}

#[test]
fn settling_takes_the_waste_first_then_the_first_column_and_only_safe_cards() {
    let piles = [
        pile(PileRef::Waste, "", "2C AD"),
        pile(PileRef::Tableau(1), "", "3C AC"),
        pile(PileRef::Tableau(2), "", "AS"),
    ];
    let (waste, second, third) = (PileRef::Waste, tableau(1), tableau(2));
    assert_eq!(
        settled(&piles, true, |_, _| true),
        [
            home(waste, 0),
            home(second, 1),
            home(waste, 1),
            home(second, 1),
            home(third, 2),
        ]
    );
    assert_eq!(
        settled(&piles, false, |_, _| true),
        [home(second, 0), home(third, 1)]
    );
    assert_eq!(
        settled(&piles, true, |_, card| rank(card) == 0),
        [home(waste, 0), home(second, 1), home(third, 2)]
    );
    assert_eq!(
        settled(&piles, true, |home, _| home.holds(ACE_OF_CLUBS)),
        [],
        "the test sees the foundations as they are"
    );
}

#[test]
fn settling_with_cells_takes_columns_first_then_cells_within_active_columns() {
    let piles = [
        pile(PileRef::Tableau(0), "", "2C AC"),
        pile(PileRef::Tableau(1), "", "AS"),
        pile(PileRef::Tableau(2), "", "AD"),
    ];
    let mut foundations = Foundations::from_piles(&piles).unwrap();
    let mut columns = Columns::<3, 4>::from_piles(&piles).unwrap();
    let mut cells = [TWO_OF_CLUBS + 1, ACE_OF_DIAMONDS + 1, NONE];
    let mut moves = Vec::new();
    settle_with_cells(
        &mut foundations,
        &mut columns,
        2,
        &mut cells[..2],
        |_, _| true,
        &mut moves,
    );
    assert_eq!(
        moves,
        [
            home(tableau(0), 0),
            home(tableau(0), 0),
            home(tableau(1), 1),
            home(cell(0), 0),
        ]
    );
    assert!(!columns.is_empty(2), "inactive columns stay untouched");
}

#[test]
fn an_emptied_foundation_gives_its_place_to_the_next_ace() {
    let mut home = Foundations::from_piles(&[
        pile(PileRef::Foundation(0), "", "AC"),
        pile(PileRef::Foundation(2), "", "AS"),
    ])
    .unwrap();
    assert_eq!(home.pile_for(TWO_OF_CLUBS), PileRef::Foundation(0));
    assert_eq!(home.pile_for(ACE_OF_DIAMONDS), PileRef::Foundation(1));
    home.lift(0);
    assert_eq!(home.top(0), None);
    home.place(ACE_OF_DIAMONDS);
    home.place(ACE_OF_CLUBS);
    assert_eq!(home.pile_for(ACE_OF_DIAMONDS + 1), PileRef::Foundation(0));
    assert_eq!(home.pile_for(TWO_OF_CLUBS), PileRef::Foundation(1));
}

#[test]
fn foundations_are_full_with_the_whole_deck_only() {
    let full =
        |heights| Foundations::from_piles(&foundations(heights)).is_some_and(|f| f.are_full());
    assert!(full([13; 4]));
    assert!(!full([13, 13, 12, 13]));
}

#[test]
fn a_column_keeps_the_order_of_a_group_and_turns_over_what_it_uncovers() {
    let piles = [
        pile(PileRef::Tableau(0), "9C 8C", "AC AD"),
        pile(PileRef::Tableau(1), "", "2C"),
    ];
    let mut columns = Columns::<2, 4>::from_piles(&piles).unwrap();
    columns.move_top(0, 1, 2);
    assert_eq!(
        columns.cards(1),
        [TWO_OF_CLUBS, ACE_OF_CLUBS, ACE_OF_DIAMONDS]
    );
    assert_eq!((columns.hidden(0), columns.face_up(0).len()), (1, 1));
    columns.pop(0);
    columns.pop(0);
    assert!(columns.is_empty(0));
    assert_eq!(columns.hidden(0), 0);
}

#[test]
fn piles_with_more_cards_than_the_parts_hold_are_refused() {
    let column = [pile(PileRef::Tableau(0), "", "AC 2C 3C")];
    assert!(Columns::<1, 2>::from_piles(&column).is_none());
    let talon = [
        pile(PileRef::Stock, "AC 2C", ""),
        pile(PileRef::Waste, "", "3C"),
    ];
    assert!(Talon::<2>::from_piles(&talon).is_none());
}

#[test]
fn the_stock_is_drawn_once_without_a_redeal() {
    let piles = [pile(PileRef::Stock, "AC 2C", "")];
    let mut talon = Talon::<24>::from_piles(&piles).unwrap();
    let drawn = [0, 1, 2, 3].map(|draws| talon.drawn_by(draws));
    assert_eq!(drawn, [None, Some(TWO_OF_CLUBS), Some(ACE_OF_CLUBS), None]);
    for _ in 0..3 {
        talon.draw();
    }
    assert_eq!(talon.waste_top(), Some(ACE_OF_CLUBS));
    assert_eq!(talon.drawn_by(1), None);
}

#[test]
fn redeal_draws_turn_the_waste_over_and_round_trip_in_order() {
    let piles = [pile(PileRef::Stock, "AD 2C AC", "")];
    let mut talon = Talon::<24>::from_piles(&piles).unwrap();
    assert_eq!(
        talon.in_order().0.collect::<Vec<_>>(),
        [ACE_OF_CLUBS, TWO_OF_CLUBS, ACE_OF_DIAMONDS]
    );
    talon.draw_redeal(2);
    assert_eq!(talon.waste_top(), Some(TWO_OF_CLUBS));
    talon.draw_redeal(2);
    assert_eq!(talon.waste_top(), Some(ACE_OF_DIAMONDS));
    let (cards, drawn) = talon.in_order();
    let ordered: Vec<_> = cards.collect();
    assert_eq!(drawn, 3);
    assert!(
        Talon::<24>::from_order(&ordered, drawn)
            .unwrap()
            .same(&talon)
    );
    assert!(Talon::<2>::from_order(&ordered, drawn).is_none());
    talon.draw_redeal(2);
    assert_eq!(talon.waste_top(), None);
    assert_eq!(talon.in_order().1, 0);
}

#[test]
fn feed_set_ignores_stock_waste_split_while_feed_ordered_tracks_it() {
    let key = |ordered, stock, waste| {
        let talon = Talon::<24>::from_piles(&[
            pile(PileRef::Stock, stock, ""),
            pile(PileRef::Waste, "", waste),
        ])
        .unwrap();
        let mut hash = PositionHash::new();
        if ordered {
            talon.feed_ordered(&mut hash);
        } else {
            talon.feed_set(&mut hash);
        }
        hash.key()
    };
    assert_eq!(key(false, "AC", "2C"), key(false, "2C AC", ""));
    assert_ne!(key(true, "AC", "2C"), key(true, "2C AC", ""));
}

#[test]
fn limited_recycles_count_down_and_stop_redealing_when_exhausted() {
    let piles = [pile(PileRef::Stock, "AD 2C AC", "")];
    let mut talon = Talon::<24>::from_piles(&piles).unwrap();
    talon.set_recycles_left(Some(1));
    assert!(talon.draw_redeal(3));
    assert_eq!(talon.recycles_left(), Some(1));
    assert!(talon.stock().is_empty());
    assert!(talon.draw_redeal(3));
    assert_eq!(talon.recycles_left(), Some(0));
    assert_eq!(talon.stock().len(), 3);
    assert!(talon.draw_redeal(3));
    assert!(!talon.draw_redeal(3));
    assert_eq!(talon.recycles_left(), Some(0));
    assert_eq!(talon.waste_top(), Some(ACE_OF_DIAMONDS));
}
