use super::*;
use crate::game::deal_with;
use crate::moves::MoveError::{CountOutOfRange, NoSuchPile, NotEnoughSpace, TargetRejects};
use crate::rng::SplitMix64;
use crate::rules::{RunTarget, freecell_run_capacity};
use std::collections::HashSet;

#[test]
fn eight_off_deal_has_eight_columns_of_six_and_four_filled_cells() {
    let piles = FreeCell::deal(FreeCellRules::EightOff, 7).piles();
    let order: Vec<PileRef> = piles.iter().map(|p| p.pile).collect();
    let expected: Vec<PileRef> = (0..4)
        .map(found)
        .chain((0..8).map(cell))
        .chain((0..8).map(tab))
        .collect();
    assert_eq!(order, expected);
    assert!(piles[..4].iter().all(|p| p.cards.is_empty()));
    let cell_lens: Vec<usize> = piles[4..12].iter().map(|p| p.cards.len()).collect();
    assert_eq!(cell_lens, [1, 1, 1, 1, 0, 0, 0, 0]);
    let col_lens: Vec<usize> = piles[12..].iter().map(|p| p.cards.len()).collect();
    assert_eq!(col_lens, [6, 6, 6, 6, 6, 6, 6, 6]);
    assert!(piles.iter().flat_map(|p| &p.cards).all(|c| c.face_up));
    let ids: HashSet<u16> = piles
        .iter()
        .flat_map(|p| p.cards.iter().map(|c| c.card.id.0))
        .collect();
    assert_eq!(ids.len(), 52);
}

#[test]
fn seahaven_towers_deal_has_ten_columns_of_five_and_two_middle_cells_filled() {
    let piles = FreeCell::deal(FreeCellRules::SeahavenTowers, 7).piles();
    let order: Vec<PileRef> = piles.iter().map(|p| p.pile).collect();
    let expected: Vec<PileRef> = (0..4)
        .map(found)
        .chain((0..4).map(cell))
        .chain((0..10).map(tab))
        .collect();
    assert_eq!(order, expected);
    assert!(piles[..4].iter().all(|p| p.cards.is_empty()));
    let cell_lens: Vec<usize> = piles[4..8].iter().map(|p| p.cards.len()).collect();
    assert_eq!(cell_lens, [0, 1, 1, 0]);
    let col_lens: Vec<usize> = piles[8..].iter().map(|p| p.cards.len()).collect();
    assert_eq!(col_lens, [5; 10]);
    assert!(piles.iter().flat_map(|p| &p.cards).all(|c| c.face_up));
    let ids: HashSet<u16> = piles
        .iter()
        .flat_map(|p| p.cards.iter().map(|c| c.card.id.0))
        .collect();
    assert_eq!(ids.len(), 52);
}

#[test]
fn eight_off_and_seahaven_ignore_the_freecell_cells_option_and_follow_seed() {
    for rules in [FreeCellRules::EightOff, FreeCellRules::SeahavenTowers] {
        let one_cell = GameOptions {
            freecell_cells: FreeCellCells::One,
            ..GameOptions::DEFAULT
        };
        let default = deal_with(Variant::FreeCell(rules), 42, GameOptions::DEFAULT).piles();
        let overridden = deal_with(Variant::FreeCell(rules), 42, one_cell).piles();
        assert_eq!(default, overridden, "{rules:?}");
        assert_ne!(
            default,
            deal_with(Variant::FreeCell(rules), 43, GameOptions::DEFAULT).piles(),
            "{rules:?}"
        );
    }
}

#[test]
fn both_build_down_in_same_suit_and_take_kings_only_on_empty_columns() {
    for rules in [FreeCellRules::EightOff, FreeCellRules::SeahavenTowers] {
        let mut game = table_rules(rules);
        game.columns[0] = cards("7S");
        game.columns[1] = cards("8S");
        game.columns[2] = cards("8H");
        game.columns[3] = cards("KS QS JS");
        game.columns[4] = cards("9S 8S");
        game.cells[0] = cards("QD");
        game.cells[1] = cards("KH");

        assert_rejected(&game, transfer(tab(0), tab(2), 1), TargetRejects);
        assert_accepted(&mut game, transfer(tab(0), tab(1), 1));
        assert_eq!(cards_of(&game, tab(1)), cards("8S 7S"));

        assert_rejected(&game, transfer(tab(1), tab(5), 2), TargetRejects);
        assert_rejected(&game, transfer(tab(4), tab(5), 2), TargetRejects);
        assert_rejected(&game, transfer(cell(0), tab(5), 1), TargetRejects);
        assert_rejected(&game, transfer(tab(3), tab(5), 2), TargetRejects);

        assert_accepted(&mut game, transfer(tab(3), tab(5), 3));
        assert_eq!(cards_of(&game, tab(5)), cards("KS QS JS"));
        assert_accepted(&mut game, transfer(cell(1), tab(3), 1));
        assert_eq!(cards_of(&game, tab(3)), cards("KH"));
    }
}

#[test]
fn empty_columns_do_not_raise_run_capacity_in_eight_off_or_seahaven() {
    for rules in [FreeCellRules::EightOff, FreeCellRules::SeahavenTowers] {
        for free_cells in 0..=rules.cell_count(GameOptions::DEFAULT) {
            for empty_columns in 0..=4 {
                for target in [RunTarget::Occupied, RunTarget::Empty] {
                    assert_eq!(
                        freecell_run_capacity(
                            rules.empty_column(),
                            free_cells,
                            empty_columns,
                            target,
                        ),
                        free_cells + 1
                    );
                }
            }
        }
    }

    let mut eight_off = table_rules(FreeCellRules::EightOff);
    eight_off.columns[0] = cards("KS QS JS 10S");
    eight_off.columns[1] = cards("JD");
    for (idx, code) in ["2C", "3C", "4C", "5C", "6C", "7C"].iter().enumerate() {
        eight_off.cells[idx] = cards(code);
    }
    assert_rejected(&eight_off, transfer(tab(0), tab(2), 4), NotEnoughSpace);
    eight_off.columns[0] = cards("KS QS JS");
    assert_accepted(&mut eight_off, transfer(tab(0), tab(2), 3));
    assert_eq!(cards_of(&eight_off, tab(2)), cards("KS QS JS"));

    let mut seahaven = table_rules(FreeCellRules::SeahavenTowers);
    seahaven.columns[0] = cards("KS QS");
    seahaven.columns[1] = cards("10S");
    for idx in 0..4 {
        seahaven.cells[idx] = cards(&format!("{}D", idx + 2));
    }
    assert_rejected(&seahaven, transfer(tab(0), tab(2), 2), NotEnoughSpace);
    seahaven.columns[0] = cards("KS");
    assert_accepted(&mut seahaven, transfer(tab(0), tab(2), 1));
    assert_eq!(cards_of(&seahaven, tab(2)), cards("KS"));
    seahaven.columns[0] = cards("KS QS");
    assert_rejected(&seahaven, transfer(tab(0), tab(3), 2), NotEnoughSpace);

    let mut onto_non_empty = table_rules(FreeCellRules::SeahavenTowers);
    onto_non_empty.columns[0] = cards("7S 6S 5S");
    onto_non_empty.columns[1] = cards("8S");
    for idx in 0..3 {
        onto_non_empty.cells[idx] = cards(&format!("{}D", idx + 2));
    }
    assert_rejected(&onto_non_empty, transfer(tab(0), tab(1), 3), NotEnoughSpace);
    onto_non_empty.columns[0] = cards("7S 6S");
    assert_accepted(&mut onto_non_empty, transfer(tab(0), tab(1), 2));
    assert_eq!(cards_of(&onto_non_empty, tab(1)), cards("8S 7S 6S"));
}

#[test]
fn cells_accept_cards_when_emptied_and_missing_piles_are_rejected() {
    let mut eight_off = FreeCell::deal(FreeCellRules::EightOff, 1);
    let first = cards_of(&eight_off, cell(0))[0];
    eight_off.cells[0].clear();
    let top = *eight_off.columns[0].last().unwrap();
    assert_accepted(&mut eight_off, transfer(tab(0), cell(0), 1));
    assert_eq!(cards_of(&eight_off, cell(0)), vec![top]);
    assert_ne!(first, top);
    assert_rejected(
        &eight_off,
        transfer(tab(0), cell(8), 1),
        NoSuchPile(cell(8)),
    );
    assert_rejected(&eight_off, transfer(tab(0), tab(8), 1), NoSuchPile(tab(8)));

    let mut seahaven = FreeCell::deal(FreeCellRules::SeahavenTowers, 1);
    assert_rejected(
        &seahaven,
        transfer(tab(0), tab(9), 2),
        CountOutOfRange { count: 2 },
    );
    assert_rejected(&seahaven, transfer(tab(0), cell(4), 1), NoSuchPile(cell(4)));
    assert_rejected(&seahaven, transfer(tab(0), tab(10), 1), NoSuchPile(tab(10)));
    assert_accepted(&mut seahaven, transfer(tab(0), cell(0), 1));
}

fn assert_legal_matches_apply_with_pool(game: &FreeCell, pool: &[PileRef], counts: &[u8]) {
    let legal = game.legal_moves();
    for &from in pool {
        for &to in pool {
            for &count in counts {
                let mv = transfer(from, to, count);
                let mut copy = game.clone();
                assert_eq!(legal.contains(&mv), copy.apply(mv).is_ok(), "{mv:?}");
            }
        }
    }
}

#[test]
fn legal_moves_match_apply_on_random_playouts_for_eight_off_and_seahaven() {
    const COUNTS: [u8; 10] = [0, 1, 2, 3, 4, 5, 8, 9, 13, 255];
    for rules in [FreeCellRules::EightOff, FreeCellRules::SeahavenTowers] {
        let pool: Vec<PileRef> = (0..4)
            .map(found)
            .chain((0..u8::try_from(rules.cell_count(GameOptions::DEFAULT)).unwrap()).map(cell))
            .chain((0..u8::try_from(rules.column_count()).unwrap()).map(tab))
            .collect();
        for seed in 0..3 {
            let mut game = FreeCell::deal(rules, seed);
            let mut rng = SplitMix64::new(seed + 50);
            for _ in 0..30 {
                assert_legal_matches_apply_with_pool(&game, &pool, &COUNTS);
                let legal = game.legal_moves();
                let Some(&mv) = legal.get(
                    usize::try_from(rng.below(u64::try_from(legal.len()).unwrap_or(1))).unwrap(),
                ) else {
                    break;
                };
                assert_eq!(game.apply(mv), Ok(()));
            }
        }
    }
}

#[test]
fn each_game_takes_only_its_own_cell_counts() {
    for rules in [FreeCellRules::Classic, FreeCellRules::BakersGame] {
        assert!((1..=4).all(|count| rules.takes_cell_count(count)));
        assert!(!rules.takes_cell_count(0) && !rules.takes_cell_count(5));
    }
    assert!(FreeCellRules::EightOff.takes_cell_count(8));
    assert!(!FreeCellRules::EightOff.takes_cell_count(4));
    assert!(FreeCellRules::SeahavenTowers.takes_cell_count(4));
    assert!(!FreeCellRules::SeahavenTowers.takes_cell_count(8));
}
