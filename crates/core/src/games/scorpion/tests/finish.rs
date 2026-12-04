use super::*;
use crate::game::ScorpionRules;

const SPADES_HIGH: &str = "KS QS JS 10S 9S 8S";
const SPADES_LOW: &str = "7S 6S 5S 4S 3S 2S AS";

fn with_runs(rules: ScorpionRules, complete: &[&str], columns: &[&str]) -> Scorpion {
    let mut game = table(rules);
    for (foundation, run) in game.foundations.iter_mut().zip(complete) {
        *foundation = cards(run);
    }
    for (slot, codes) in game.columns.iter_mut().zip(columns) {
        *slot = column("", codes);
    }
    game
}

#[test]
fn single_same_suit_runs_without_stock_or_face_down_cards_finish_automatically() {
    for rules in [ScorpionRules::Classic, ScorpionRules::Wasp] {
        let mut game = with_runs(
            rules,
            &[HEARTS_RUN, CLUBS_RUN, DIAMONDS_RUN],
            &["KS QS JS", "10S 9S 8S 7S", "6S 5S 4S 3S 2S AS"],
        );
        let moves = game.forced_finish().expect("forced finish");
        assert_eq!(moves.len(), 2);
        for mv in moves {
            assert_accepted(&mut game, mv);
        }
        assert!(game.is_won());
    }
}

#[test]
fn stock_or_face_down_or_broken_column_prevents_forced_finish() {
    let mut with_stock = with_runs(
        ScorpionRules::Classic,
        &[HEARTS_RUN, CLUBS_RUN, DIAMONDS_RUN],
        &[SPADES_HIGH, SPADES_LOW],
    );
    with_stock.stock = cards("2C");
    assert_eq!(with_stock.forced_finish(), None);

    let mut with_down = with_runs(
        ScorpionRules::Classic,
        &[HEARTS_RUN, CLUBS_RUN, DIAMONDS_RUN],
        &[SPADES_HIGH],
    );
    with_down.columns[1] = column("2C", SPADES_LOW);
    assert_eq!(with_down.forced_finish(), None);

    let broken = with_runs(
        ScorpionRules::Classic,
        &[HEARTS_RUN, CLUBS_RUN, DIAMONDS_RUN],
        &["KS QH", "7S"],
    );
    assert_eq!(broken.forced_finish(), None);

    let won = with_runs(
        ScorpionRules::Classic,
        &[HEARTS_RUN, CLUBS_RUN, DIAMONDS_RUN, SPADES_RUN],
        &[],
    );
    assert_eq!(won.forced_finish(), None);
}
