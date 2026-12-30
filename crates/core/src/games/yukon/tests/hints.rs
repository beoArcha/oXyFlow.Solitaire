use super::*;

#[test]
fn a_foundation_move_comes_first() {
    let mut game = table();
    game.columns[0] = column("", "AS");
    game.columns[1] = column("9D", "5H");
    game.columns[2] = column("", "6C");
    assert_eq!(
        game.hint(HintKnowledge::DEFAULT),
        Some(transfer(tab(0), found(0), 1))
    );
}

#[test]
fn then_a_group_that_uncovers_a_face_down_card() {
    let mut game = table();
    game.columns[0] = column("", "8S 4D 6C");
    game.columns[1] = column("9D", "5H 3C");
    game.columns[2] = column("", "7H");
    assert_eq!(
        game.hint(HintKnowledge::DEFAULT),
        Some(transfer(tab(1), tab(0), 2))
    );
}

#[test]
fn then_a_group_that_leaves_a_card_it_did_not_fit_on() {
    let mut game = table();
    game.columns[0] = column("", "6C 8S 4D 2H");
    game.columns[1] = column("", "5S");
    assert_eq!(
        game.hint(HintKnowledge::DEFAULT),
        Some(transfer(tab(0), tab(1), 2))
    );
}

#[test]
fn a_group_that_already_fits_where_it_lies_is_not_suggested() {
    let mut game = table();
    game.columns[0] = column("", "5S 4D");
    game.columns[1] = column("", "5C");
    assert!(game.legal_moves().contains(&transfer(tab(0), tab(1), 1)));
    assert_eq!(game.hint(HintKnowledge::DEFAULT), None);
}

#[test]
fn a_king_is_not_moved_from_an_empty_column_bottom_to_another_empty_column() {
    let mut game = table();
    game.columns[0] = column("", "KH QS");
    assert!(game.legal_moves().contains(&transfer(tab(0), tab(1), 2)));
    assert_eq!(game.hint(HintKnowledge::DEFAULT), None);
}

#[test]
fn a_king_buried_in_a_column_goes_to_an_empty_column() {
    let mut game = table();
    game.columns[0] = column("", "3C KH QS");
    assert_eq!(
        game.hint(HintKnowledge::DEFAULT),
        Some(transfer(tab(0), tab(1), 2))
    );
}

fn full_suit(suit: char) -> Vec<Card> {
    let codes: Vec<String> = RANKS.iter().map(|r| format!("{r}{suit}")).collect();
    cards(&codes.join(" "))
}

fn session_with(rules: YukonRules, game: Yukon) -> crate::session::Session {
    use std::cell::RefCell;
    thread_local! {
        static PRESET: RefCell<Option<Yukon>> = const { RefCell::new(None) };
    }
    PRESET.with(|slot| *slot.borrow_mut() = Some(game));
    fn dealer(
        _variant: crate::game::Variant,
        _seed: u64,
        _options: crate::game::GameOptions,
    ) -> Box<dyn Game> {
        let game = PRESET
            .with(|slot| slot.borrow().clone())
            .expect("preset Yukon game");
        Box::new(game)
    }
    let mut session = crate::session::Session::with_dealer(
        crate::game::Variant::Yukon(rules),
        0,
        crate::game::GameOptions::DEFAULT,
        dealer,
    );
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

#[test]
fn foundation_take_back_wins_through_session() {
    let mut game = table();
    *game.foundation_mut(0) = full_suit('C');
    *game.foundation_mut(1) = full_suit('D');
    *game.foundation_mut(2) = cards("AH 2H 3H 4H 5H");
    *game.foundation_mut(3) = cards("AS 2S");
    game.columns[0] = column("5S 3S", "4S");
    game.columns[1] = column("KH QH JH 10H 9H 8H 7H 6H KS QS JS 10S 9S 8S 7S", "6S");
    let expected = transfer(found(2), tab(1), 1);
    assert_eq!(game.hint(HintKnowledge::Rules), Some(expected));

    let mut session = session_with(YukonRules::Classic, game);
    assert_eq!(session.rule_hint(), Some(expected));
    while let Some(hint) = session.rule_hint() {
        assert_eq!(session.apply(hint), Ok(()), "{hint:?}");
    }
    assert!(session.game().is_won());
}

#[test]
fn take_back_that_enables_no_gain_is_not_a_candidate() {
    let mut game = table();
    *game.foundation_mut(2) = cards("AH 2H 3H 4H 5H");
    game.columns[1] = column("", "6S");
    assert!(game.legal_moves().contains(&transfer(found(2), tab(1), 1)));
    assert_eq!(game.hint(HintKnowledge::Rules), None);

    game.columns[0] = column("9C", "5D 4S");
    assert!(
        !game
            .hint_candidates(HintKnowledge::Rules)
            .contains(&transfer(found(2), tab(1), 1))
    );
}

#[test]
fn take_back_ranks_below_direct_gain() {
    let mut game = table();
    *game.foundation_mut(2) = cards("AH 2H 3H 4H 5H");
    game.columns[0] = column("3S", "4S");
    game.columns[1] = column("", "6S");
    game.columns[2] = column("", "8S");
    game.columns[3] = column("9C", "7H");
    let candidates = game.hint_candidates(HintKnowledge::Rules);
    let direct = candidates
        .iter()
        .position(|&mv| mv == transfer(tab(3), tab(2), 1))
        .unwrap();
    let take_back = candidates
        .iter()
        .position(|&mv| mv == transfer(found(2), tab(1), 1))
        .unwrap();
    assert!(direct < take_back, "{candidates:?}");
}

#[test]
fn following_the_hints_never_repeats_a_position() {
    for seed in 0..30 {
        let mut session =
            crate::session::Session::new(crate::game::Variant::Yukon(YukonRules::Classic), seed);
        session.set_hint_knowledge(HintKnowledge::Rules).unwrap();
        let mut seen = vec![session.game().piles()];
        let mut previous: Option<(Move, Card)> = None;
        while let Some(hint) = session.rule_hint() {
            let moved = hint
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
            ) = (previous, hint, moved)
            {
                assert!(
                    !(from == prev_to && card == prev_card),
                    "seed {seed}: moved {card:?} down then straight back up"
                );
            }
            assert_eq!(session.apply(hint), Ok(()), "seed {seed}: {hint:?}");
            let piles = session.game().piles();
            assert!(!seen.contains(&piles), "seed {seed}: a position came back");
            seen.push(piles);
            previous = moved.map(|card| (hint, card));
        }
    }
}
