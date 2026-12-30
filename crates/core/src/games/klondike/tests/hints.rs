use super::*;

const WASTE: PileRef = PileRef::Waste;

fn assert_hint(game: &Klondike, expected: Option<Move>) {
    assert_eq!(game.hint(HintKnowledge::DEFAULT), expected);
    if let Some(mv) = expected {
        assert!(game.legal_moves().contains(&mv), "{mv:?} is not legal");
    }
}

#[test]
fn a_foundation_move_comes_first() {
    let mut game = table();
    *game.stock_mut() = cards("9S");
    *game.waste_mut() = cards("6D");
    *game.foundation_mut(0) = cards("AS");
    game.columns[0] = column("9C", "2S");
    game.columns[1] = column("", "3H");
    game.columns[2] = column("", "7S");
    assert_hint(&game, Some(transfer(tab(0), found(0), 1)));
}

#[test]
fn a_waste_card_may_go_to_a_foundation() {
    let mut game = table();
    *game.waste_mut() = cards("AD");
    game.columns[0] = column("", "7S");
    game.columns[1] = column("", "6D");
    assert_hint(&game, Some(transfer(WASTE, found(0), 1)));
}

#[test]
fn a_run_that_flips_a_card_beats_the_waste() {
    let mut game = table();
    *game.stock_mut() = cards("9S");
    *game.waste_mut() = cards("6D");
    game.columns[0] = column("9C", "6H");
    game.columns[1] = column("", "7S");
    assert_hint(&game, Some(transfer(tab(0), tab(1), 1)));
}

#[test]
fn a_whole_run_moves_as_one() {
    let mut game = table();
    game.columns[0] = column("9C", "7H 6S");
    game.columns[1] = column("", "8S");
    assert_hint(&game, Some(transfer(tab(0), tab(1), 2)));
}

#[test]
fn a_move_that_empties_a_column_beats_the_waste() {
    let mut game = table();
    *game.waste_mut() = cards("6D");
    game.columns[0] = column("", "6H");
    game.columns[1] = column("", "7S");
    assert_hint(&game, Some(transfer(tab(0), tab(1), 1)));
}

#[test]
fn the_waste_to_the_tableau_beats_the_stock() {
    let mut game = table();
    *game.stock_mut() = cards("9S");
    *game.waste_mut() = cards("6D");
    game.columns[0] = column("", "7S");
    game.columns[1] = column("", "KH");
    assert_hint(&game, Some(transfer(WASTE, tab(0), 1)));
}

#[test]
fn turning_a_card_over_beats_a_waste_play() {
    let mut game = table();
    *game.stock_mut() = cards("9S");
    *game.waste_mut() = cards("6D");
    game.columns[0] = column("", "7S");
    game.columns[1] = column("9C", "KH");
    assert_hint(&game, Some(transfer(tab(1), tab(2), 1)));
}

#[test]
fn a_waste_king_may_open_an_empty_column() {
    let mut game = table();
    *game.waste_mut() = cards("KD");
    assert_hint(&game, Some(transfer(WASTE, tab(0), 1)));
}

#[test]
fn a_king_that_reveals_a_card_beats_the_stock() {
    let mut game = table();
    *game.stock_mut() = cards("9S");
    game.columns[0] = column("9C", "KH QS");
    assert_hint(&game, Some(transfer(tab(0), tab(1), 2)));
}

#[test]
fn the_stock_is_the_last_resort_and_recycling_counts() {
    let mut game = table();
    *game.stock_mut() = cards("9S");
    assert_hint(&game, Some(Move::Stock));
    game.stock_mut().clear();
    *game.waste_mut() = cards("9S");
    assert_hint(&game, Some(Move::Stock));
}

#[test]
fn no_hint_without_moves() {
    assert_hint(&table(), None);
}

#[test]
fn never_suggests_a_move_out_of_a_foundation() {
    let mut game = table();
    *game.foundation_mut(0) = cards("AS 2S");
    game.columns[0] = column("", "3H");
    assert!(game.legal_moves().contains(&transfer(found(0), tab(0), 1)));
    assert_hint(&game, None);
    *game.stock_mut() = cards("9S");
    assert_hint(&game, Some(Move::Stock));
}

#[test]
fn never_suggests_a_king_from_the_bottom_of_a_column_to_an_empty_column() {
    let mut game = table();
    game.columns[0] = column("", "KH");
    assert!(game.legal_moves().contains(&transfer(tab(0), tab(1), 1)));
    assert_hint(&game, None);
    game.columns[0] = column("", "KH QS");
    assert!(game.legal_moves().contains(&transfer(tab(0), tab(1), 2)));
    assert_hint(&game, None);
}

#[test]
fn never_suggests_moving_part_of_a_run() {
    let mut game = table();
    game.columns[0] = column("9C", "7H 6S");
    game.columns[1] = column("", "7D");
    assert!(game.legal_moves().contains(&transfer(tab(0), tab(1), 1)));
    assert_hint(&game, None);
}

#[test]
fn player_knowledge_does_not_leak_a_face_down_card() {
    let mut first = table();
    *first.stock_mut() = cards("9S");
    *first.waste_mut() = cards("6D");
    first.columns[0] = column("4C", "7S");
    first.columns[1] = column("", "8H");
    let mut second = first.clone();
    second.columns[0] = column("3H", "7S");
    assert_eq!(
        first.hint(HintKnowledge::DEFAULT),
        second.hint(HintKnowledge::DEFAULT)
    );
}

#[test]
fn player_knowledge_does_not_leak_a_stock_card() {
    let mut first = table();
    *first.stock_mut() = cards("2D 3D");
    *first.waste_mut() = cards("6H");
    first.columns[0] = column("", "7S");
    first.columns[1] = column("", "8C");
    let mut second = first.clone();
    *second.stock_mut() = cards("KD QS");
    assert_eq!(
        first.hint(HintKnowledge::DEFAULT),
        second.hint(HintKnowledge::DEFAULT)
    );
}

#[test]
fn known_stock_that_brings_nothing_is_not_a_candidate() {
    let mut game = table();
    game.set_recycles(1);
    *game.stock_mut() = cards("2C");
    *game.waste_mut() = cards("3D");
    assert!(game.suggestions().is_empty());
    assert!(game.hint_candidates(HintKnowledge::DEFAULT).is_empty());
    assert_eq!(game.hint(HintKnowledge::DEFAULT), None);
}

#[test]
fn known_stock_with_a_foundation_card_stays_a_candidate_and_last() {
    let mut game = table();
    game.set_recycles(1);
    *game.stock_mut() = cards("2C");
    *game.waste_mut() = cards("5D");
    *game.foundation_mut(0) = cards("AC");
    game.columns[0] = column("", "6S");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn known_stock_fitting_a_covered_face_up_card_stays_a_candidate() {
    let mut game = table();
    game.set_recycles(1);
    *game.stock_mut() = cards("7H");
    game.columns[0] = column("", "8C 7D 6S");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn unknown_stock_stays_a_candidate_and_last() {
    let mut game = table();
    *game.stock_mut() = cards("2C");
    *game.waste_mut() = cards("5D");
    game.columns[0] = column("", "6S");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn draw_three_omits_a_known_stock_that_brings_nothing() {
    let mut game = Klondike::empty(DrawCount::Three);
    game.set_recycles(1);
    *game.stock_mut() = cards("2C 3D 4H");
    *game.waste_mut() = cards("5S");
    assert!(game.hint_candidates(HintKnowledge::DEFAULT).is_empty());
}

#[test]
fn three_passes_omits_a_known_stock_that_brings_nothing() {
    let options = crate::game::GameOptions {
        klondike_passes: crate::game::StockPasses::Three,
        ..crate::game::GameOptions::DEFAULT
    };
    let mut game = Klondike::empty_with(DrawCount::One, options);
    game.set_recycles(1);
    *game.stock_mut() = cards("2C");
    *game.waste_mut() = cards("3D");
    assert!(game.hint_candidates(HintKnowledge::DEFAULT).is_empty());
    *game.stock_mut() = cards("AC");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn one_pass_keeps_the_stock_while_it_can_be_drawn() {
    let options = crate::game::GameOptions {
        klondike_passes: crate::game::StockPasses::One,
        ..crate::game::GameOptions::DEFAULT
    };
    let mut game = Klondike::empty_with(DrawCount::One, options);
    *game.stock_mut() = cards("2C");
    *game.waste_mut() = cards("3D");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn any_empty_keeps_a_known_stock_when_an_empty_column_is_open() {
    let options = crate::game::GameOptions {
        klondike_any_empty: true,
        ..crate::game::GameOptions::DEFAULT
    };
    let mut game = Klondike::empty_with(DrawCount::One, options);
    game.set_recycles(1);
    *game.stock_mut() = cards("2C");
    game.columns[0] = column("", "7S");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn any_empty_omits_a_known_stock_when_no_column_has_only_face_up_cards() {
    let options = crate::game::GameOptions {
        klondike_any_empty: true,
        ..crate::game::GameOptions::DEFAULT
    };
    let mut game = Klondike::empty_with(DrawCount::One, options);
    game.set_recycles(1);
    *game.stock_mut() = cards("2C");
    *game.waste_mut() = cards("3D");
    for slot in &mut game.columns {
        *slot = column("4H", "7S");
    }
    assert!(game.hint_candidates(HintKnowledge::DEFAULT).is_empty());
}

#[test]
fn full_knowledge_keeps_the_stock_last_after_look_ahead() {
    let mut game = table();
    *game.stock_mut() = cards("AD");
    *game.waste_mut() = cards("KD");
    assert_eq!(
        game.hint(HintKnowledge::Player { stock_memory: 3 }),
        Some(transfer(WASTE, tab(0), 1))
    );
    let candidates = game.hint_candidates(HintKnowledge::Full);
    assert_eq!(candidates.last(), Some(&Move::Stock));
    assert_eq!(
        game.hint(HintKnowledge::Full),
        Some(transfer(WASTE, tab(0), 1))
    );
}

fn full_suit(suit: char) -> Vec<Card> {
    let codes: Vec<String> = RANKS.iter().map(|r| format!("{r}{suit}")).collect();
    cards(&codes.join(" "))
}

fn report_position() -> Klondike {
    let mut game = table();
    *game.foundation_mut(0) = full_suit('C');
    *game.foundation_mut(1) = full_suit('D');
    *game.foundation_mut(2) = cards("AH 2H 3H 4H 5H");
    *game.foundation_mut(3) = cards("AS 2S");
    *game.stock_mut() = cards("5S");
    game.columns[0] = column("3S", "4S");
    game.columns[1] = column("KH QH JH 10H 9H 8H 7H 6H KS QS JS 10S 9S 8S 7S", "6S");
    game
}

fn session_with(variant: crate::game::Variant, game: Klondike) -> crate::session::Session {
    use std::cell::RefCell;
    thread_local! {
        static PRESET: RefCell<Option<Klondike>> = const { RefCell::new(None) };
    }
    PRESET.with(|slot| *slot.borrow_mut() = Some(game));
    fn dealer(
        _variant: crate::game::Variant,
        _seed: u64,
        _options: crate::game::GameOptions,
    ) -> Box<dyn Game> {
        let game = PRESET
            .with(|slot| slot.borrow().clone())
            .expect("preset Klondike game");
        Box::new(game)
    }
    let mut session =
        crate::session::Session::with_dealer(variant, 0, crate::game::GameOptions::DEFAULT, dealer);
    session.set_hint_knowledge(HintKnowledge::Rules).unwrap();
    session
}

fn pile_top(piles: &[crate::pile::PileSnapshot], target: PileRef) -> Option<Card> {
    piles
        .iter()
        .find(|p| p.pile == target)
        .and_then(|p| p.cards.last())
        .map(|tc| tc.card)
}

fn assert_no_down_then_up_in_a_row(session: &mut crate::session::Session, label: &str) {
    let mut previous: Option<(Move, Card)> = None;
    for _ in 0..2_000 {
        if session.game().is_won() {
            return;
        }
        let Some(mv) = session.rule_hint() else {
            return;
        };
        let moved = mv
            .source()
            .and_then(|from| pile_top(&session.game().piles(), from));
        if let (
            Some((
                Move::Transfer {
                    from: PileRef::Foundation(_),
                    to: prev_to,
                    count: 1,
                },
                prev_card,
            )),
            Move::Transfer {
                from,
                to: PileRef::Foundation(_),
                count: 1,
            },
            Some(card),
        ) = (previous, mv, moved)
        {
            assert!(
                !(from == prev_to && card == prev_card),
                "{label}: moved {card:?} down then straight back up"
            );
        }
        assert_eq!(session.apply(mv), Ok(()), "{label}: {mv:?}");
        previous = moved.map(|card| (mv, card));
    }
}

#[test]
fn report_position_hints_foundation_take_back_and_wins_through_session() {
    let game = report_position();
    let expected = transfer(found(2), tab(1), 1);
    let candidates = game.hint_candidates(HintKnowledge::Rules);
    assert_eq!(candidates.first(), Some(&expected), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock), "{candidates:?}");

    let mut session = session_with(crate::game::Variant::Klondike(DrawCount::One), game);
    assert_eq!(session.rule_hint(), Some(expected));
    assert_no_down_then_up_in_a_row(&mut session, "report_position");
    assert!(session.game().is_won());
}

#[test]
fn take_back_that_enables_only_a_partial_run_is_not_a_candidate() {
    let mut game = table();
    *game.foundation_mut(2) = cards("AH 2H 3H 4H 5H");
    game.columns[0] = column("9C", "5D 4S");
    game.columns[1] = column("", "6S");
    assert!(game.legal_moves().contains(&transfer(found(2), tab(1), 1)));
    assert!(
        !game
            .hint_candidates(HintKnowledge::Rules)
            .contains(&transfer(found(2), tab(1), 1))
    );
}

#[test]
fn take_back_that_lets_a_waste_card_play_is_a_candidate() {
    let mut game = table();
    *game.foundation_mut(2) = cards("AH 2H 3H 4H 5H");
    *game.waste_mut() = cards("4S");
    game.columns[1] = column("", "6S");
    let candidates = game.hint_candidates(HintKnowledge::Rules);
    assert!(
        candidates.contains(&transfer(found(2), tab(1), 1)),
        "{candidates:?}"
    );
}

#[test]
fn take_back_ranks_below_direct_gain_and_above_stock() {
    let mut game = table();
    *game.foundation_mut(2) = cards("AH 2H 3H 4H 5H");
    game.columns[0] = column("3S", "4S");
    game.columns[1] = column("", "6S");
    *game.waste_mut() = cards("8D");
    game.columns[2] = column("", "9C");
    *game.stock_mut() = cards("2C");
    let candidates = game.hint_candidates(HintKnowledge::Rules);
    let direct = candidates
        .iter()
        .position(|&mv| mv == transfer(WASTE, tab(2), 1))
        .unwrap();
    let take_back = candidates
        .iter()
        .position(|&mv| mv == transfer(found(2), tab(1), 1))
        .unwrap();
    let stock = candidates.iter().position(|&mv| mv == Move::Stock).unwrap();
    assert!(direct < take_back, "{candidates:?}");
    assert!(take_back < stock, "{candidates:?}");
}

#[test]
fn following_hints_through_session_never_moves_a_card_down_and_up_in_a_row() {
    for draw in [DrawCount::One, DrawCount::Three] {
        for seed in 0..40 {
            let mut session =
                crate::session::Session::new(crate::game::Variant::Klondike(draw), seed);
            session.set_hint_knowledge(HintKnowledge::Rules).unwrap();
            assert_no_down_then_up_in_a_row(&mut session, &format!("{draw:?} seed {seed}"));
        }
    }
}
