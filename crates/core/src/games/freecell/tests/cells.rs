use super::*;
use crate::game::deal_with;
use crate::moves::MoveError::{NoSuchPile, NotEnoughSpace};
use crate::rules::{EmptyColumn, RunTarget, freecell_run_capacity};

const LONG_SAME_SUIT: &str = "KS QS JS 10S 9S 8S 7S 6S 5S 4S 3S 2S AS";
const FILLERS: [&str; 6] = ["2C", "2D", "2H", "3C", "3D", "3H"];

fn run_table(cells: FreeCellCells, filled: &[u8]) -> FreeCell {
    let mut game = table_with(FreeCellRules::BakersGame, cells);
    game.columns[0] = cards(LONG_SAME_SUIT);
    for &index in filled {
        game.columns[usize::from(index)] = cards(FILLERS[usize::from(index) - 2]);
    }
    game
}

#[test]
fn each_cell_count_has_only_that_many_cells_and_deals_the_same_columns() {
    for cells in FreeCellCells::ALL {
        let count = cells.count();
        let options = GameOptions {
            freecell_cells: cells,
            ..GameOptions::DEFAULT
        };
        let piles = deal_with(Variant::FreeCell(FreeCellRules::Classic), 42, options).piles();
        let cell_piles: Vec<PileRef> = piles
            .iter()
            .filter_map(|p| matches!(p.pile, PileRef::Cell(_)).then_some(p.pile))
            .collect();
        let expected: Vec<PileRef> = (0..u8::try_from(count).unwrap()).map(cell).collect();
        assert_eq!(cell_piles, expected);

        let default_cols: Vec<_> = deal_with(
            Variant::FreeCell(FreeCellRules::Classic),
            42,
            GameOptions::DEFAULT,
        )
        .piles()
        .into_iter()
        .filter(|p| matches!(p.pile, PileRef::Tableau(_)))
        .collect();
        let cols: Vec<_> = piles
            .into_iter()
            .filter(|p| matches!(p.pile, PileRef::Tableau(_)))
            .collect();
        assert_eq!(cols, default_cols);

        if count < 4 {
            let mut game = table_with(FreeCellRules::Classic, cells);
            game.columns[0] = cards("7H");
            let missing = cell(u8::try_from(count).unwrap());
            assert_rejected(&game, transfer(tab(0), missing, 1), NoSuchPile(missing));
            assert_rejected(&game, transfer(missing, tab(0), 1), NoSuchPile(missing));
        }
    }
}

#[test]
fn run_limit_scales_with_each_cell_count_and_empty_columns() {
    for cells in FreeCellCells::ALL {
        let free = cells.count();
        let no_other_empty = freecell_run_capacity(EmptyColumn::Any, free, 1, RunTarget::Empty);
        assert_eq!(no_other_empty, free + 1);
        let mut game = run_table(cells, &[2, 3, 4, 5, 6, 7]);
        let max = u8::try_from(no_other_empty).unwrap();
        assert_accepted(&mut game, transfer(tab(0), tab(1), max));
        let too_many = run_table(cells, &[2, 3, 4, 5, 6, 7]);
        assert_rejected(&too_many, transfer(tab(0), tab(1), max + 1), NotEnoughSpace);

        let one_other_empty = freecell_run_capacity(EmptyColumn::Any, free, 2, RunTarget::Empty);
        assert_eq!(one_other_empty, (free + 1) * 2);
        let mut with_empty = run_table(cells, &[3, 4, 5, 6, 7]);
        let max_empty = u8::try_from(one_other_empty).unwrap();
        assert_accepted(&mut with_empty, transfer(tab(0), tab(1), max_empty));
        let too_many_empty = run_table(cells, &[3, 4, 5, 6, 7]);
        assert_rejected(
            &too_many_empty,
            transfer(tab(0), tab(1), max_empty + 1),
            NotEnoughSpace,
        );

        let non_empty_target =
            freecell_run_capacity(EmptyColumn::Any, free, 1, RunTarget::Occupied);
        assert_eq!(non_empty_target, (free + 1) * 2);
    }
}
