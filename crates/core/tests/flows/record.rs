//! The JSON of a `SessionRecord` is the save format (R-18, T-03). These tests pin its exact text:
//! a change breaks every saved game and must be a deliberate, versioned decision.

use oxysol_core::{
    DrawCount, GameOptions, MonteCarloRules, Move, PileRef, Session, SessionRecord, StockPasses,
    Variant,
};

const SMALL_RECORD: &str = r#"{"variant":{"klondike":"three"},"seed":42,"moves":["stock",{"transfer":{"from":{"tableau":2},"to":{"foundation":0},"count":1}},"stock"],"cursor":2}"#;
const LARGEST_SEED: &str =
    r#"{"variant":{"klondike":"one"},"seed":18446744073709551615,"moves":[],"cursor":0}"#;
const PYRAMID_PAIR_RECORD: &str = r#"{"variant":{"pyramid":"relaxed"},"seed":42,"moves":["stock","stock",{"remove":{"first":{"pyramid":{"row":6,"index":0}},"second":"waste"}}],"cursor":3}"#;
const FREECELL_CELL_RECORD: &str = r#"{"variant":{"free_cell":"classic"},"seed":42,"moves":[{"transfer":{"from":{"tableau":0},"to":{"cell":0},"count":1}}],"cursor":1}"#;
const MONTE_CARLO_CONSOLIDATE_RECORD: &str = r#"{"variant":{"monte_carlo":"classic"},"seed":42,"moves":[{"remove":{"first":{"tableau":2},"second":{"tableau":7}}},"stock"],"cursor":2}"#;

const MOVE_CASES: [(Move, &str); 4] = [
    (Move::Stock, r#""stock""#),
    (
        Move::Transfer {
            from: PileRef::Waste,
            to: PileRef::Tableau(2),
            count: 1,
        },
        r#"{"transfer":{"from":"waste","to":{"tableau":2},"count":1}}"#,
    ),
    (
        Move::Remove {
            first: PileRef::Waste,
            second: None,
        },
        r#"{"remove":{"first":"waste","second":null}}"#,
    ),
    (
        Move::Remove {
            first: PileRef::Waste,
            second: Some(PileRef::Pyramid { row: 7, index: 1 }),
        },
        r#"{"remove":{"first":"waste","second":{"pyramid":{"row":7,"index":1}}}}"#,
    ),
];

const PILES: [PileRef; 6] = [
    PileRef::Stock,
    PileRef::Waste,
    PileRef::Foundation(2),
    PileRef::Tableau(6),
    PileRef::Cell(1),
    PileRef::Pyramid { row: 3, index: 1 },
];

fn pinned_pile_json(pile: PileRef) -> String {
    match pile {
        PileRef::Stock => r#""stock""#.to_owned(),
        PileRef::Waste => r#""waste""#.to_owned(),
        PileRef::Foundation(index) => format!(r#"{{"foundation":{index}}}"#),
        PileRef::Tableau(index) => format!(r#"{{"tableau":{index}}}"#),
        PileRef::Cell(index) => format!(r#"{{"cell":{index}}}"#),
        PileRef::Pyramid { row, index } => {
            format!(r#"{{"pyramid":{{"row":{row},"index":{index}}}}}"#)
        }
    }
}

fn small_record() -> SessionRecord {
    SessionRecord {
        variant: Variant::Klondike(DrawCount::Three),
        seed: 42,
        options: GameOptions::DEFAULT,
        moves: vec![
            Move::Stock,
            Move::Transfer {
                from: PileRef::Tableau(2),
                to: PileRef::Foundation(0),
                count: 1,
            },
            Move::Stock,
        ],
        cursor: 2,
    }
}

#[test]
fn a_small_record_serializes_to_the_pinned_json() {
    let json = serde_json::to_string(&small_record()).expect("a record serializes");
    assert_eq!(json, SMALL_RECORD);
}

#[test]
fn the_pinned_json_restores_the_same_game() {
    let record: SessionRecord = serde_json::from_str(SMALL_RECORD).expect("the pinned JSON parses");
    assert_eq!(record, small_record());
    let session = Session::restore(record).expect("the pinned record replays");
    assert_eq!(session.record(), small_record());
    assert_eq!(session.seed(), 42);
}

#[test]
fn the_largest_seed_survives_json() {
    let record: SessionRecord = serde_json::from_str(LARGEST_SEED).expect("the JSON parses");
    assert_eq!(record.seed, u64::MAX);
    assert_eq!(
        serde_json::to_string(&record).expect("a record serializes"),
        LARGEST_SEED
    );
    let session = Session::restore(record).expect("an empty log replays");
    assert_eq!(session.seed(), u64::MAX);
}

#[test]
fn non_default_options_round_trip_in_session_record() {
    let options = GameOptions {
        klondike_passes: StockPasses::One,
        klondike_any_empty: true,
        ..GameOptions::DEFAULT
    };
    let session = Session::with_options(Variant::Klondike(DrawCount::One), 7, options);
    let json = serde_json::to_string(&session.record()).expect("record serializes");
    assert!(json.contains("\"options\""), "{json}");
    let parsed: SessionRecord = serde_json::from_str(&json).expect("record parses");
    let restored = Session::restore(parsed).expect("restores with options");
    assert_eq!(restored.options(), options);
}

#[test]
fn every_move_form_round_trips_through_its_pinned_json() {
    for (mv, json) in MOVE_CASES {
        assert_eq!(
            serde_json::to_string(&mv).expect("a move serializes"),
            json,
            "{mv:?}"
        );
        assert_eq!(
            serde_json::from_str::<Move>(json).expect("the pinned JSON parses"),
            mv,
            "{json}"
        );
    }
}

#[test]
fn every_pile_kind_round_trips_through_its_pinned_json() {
    for pile in PILES {
        let json = pinned_pile_json(pile);
        assert_eq!(
            serde_json::to_string(&pile).expect("a pile serializes"),
            json,
            "{pile:?}"
        );
        assert_eq!(
            serde_json::from_str::<PileRef>(&json).expect("the pinned JSON parses"),
            pile,
            "{json}"
        );
    }
}

#[test]
fn a_pyramid_pair_record_restores_the_pair_removal() {
    let record: SessionRecord =
        serde_json::from_str(PYRAMID_PAIR_RECORD).expect("the pinned JSON parses");
    let restored = Session::restore(record.clone()).expect("the pinned record replays");
    assert_eq!(restored.record(), record);
    let removed = PileRef::Pyramid { row: 6, index: 0 };
    let snapshot = restored
        .game()
        .piles()
        .into_iter()
        .find(|pile| pile.pile == removed)
        .expect("the pyramid position exists");
    assert!(
        snapshot.cards.is_empty(),
        "Pyramid Relaxed: the pair left {removed:?} occupied"
    );
}

#[test]
fn a_freecell_cell_record_restores_the_card_in_the_cell() {
    let record: SessionRecord =
        serde_json::from_str(FREECELL_CELL_RECORD).expect("the pinned JSON parses");
    let restored = Session::restore(record.clone()).expect("the pinned record replays");
    assert_eq!(restored.record(), record);
    let cell = restored
        .game()
        .piles()
        .into_iter()
        .find(|pile| pile.pile == PileRef::Cell(0))
        .expect("the cell exists");
    assert_eq!(
        cell.cards.len(),
        1,
        "FreeCell Classic: the move left the cell empty"
    );
}

#[test]
fn a_monte_carlo_record_restores_and_undoes_over_closing_gaps() {
    let record: SessionRecord =
        serde_json::from_str(MONTE_CARLO_CONSOLIDATE_RECORD).expect("the pinned JSON parses");
    assert_eq!(
        record.variant,
        Variant::MonteCarlo(MonteCarloRules::Classic)
    );
    let mut restored = Session::restore(record.clone()).expect("the pinned record replays");
    assert_eq!(restored.record(), record);
    let stock_after = restored
        .game()
        .piles()
        .into_iter()
        .find(|pile| pile.pile == PileRef::Stock)
        .expect("stock exists");
    assert_eq!(stock_after.cards.len(), 25);

    assert!(restored.undo() == Ok(true));
    let piles_before = restored.game().piles();
    let stock_before = piles_before
        .iter()
        .find(|pile| pile.pile == PileRef::Stock)
        .expect("stock exists");
    assert_eq!(stock_before.cards.len(), 27);
    let gap = piles_before
        .iter()
        .find(|pile| pile.pile == PileRef::Tableau(2))
        .expect("slot 2 exists");
    assert!(gap.cards.is_empty());
}
