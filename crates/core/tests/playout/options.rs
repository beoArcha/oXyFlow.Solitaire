//! The option sets a variant is played with: the default and every single non-default option that
//! applies to it.

use oxysol_core::{FreeCellCells, GameOptions, StockPasses, Variant};

pub fn option_sets(variant: Variant) -> Vec<GameOptions> {
    let GameOptions {
        klondike_passes: _,
        klondike_any_empty: _,
        spider_deal_empty: _,
        golf_wrap: _,
        golf_king_stops: _,
        tripeaks_no_wrap: _,
        freecell_cells: _,
    } = GameOptions::DEFAULT;

    let default = GameOptions::DEFAULT;
    let mut candidates = Vec::new();
    for passes in non_default_passes() {
        candidates.push(GameOptions {
            klondike_passes: passes,
            ..default
        });
    }
    candidates.push(GameOptions {
        klondike_any_empty: !default.klondike_any_empty,
        ..default
    });
    candidates.push(GameOptions {
        spider_deal_empty: !default.spider_deal_empty,
        ..default
    });
    candidates.push(GameOptions {
        golf_wrap: !default.golf_wrap,
        ..default
    });
    candidates.push(GameOptions {
        golf_king_stops: !default.golf_king_stops,
        ..default
    });
    candidates.push(GameOptions {
        tripeaks_no_wrap: !default.tripeaks_no_wrap,
        ..default
    });
    for cells in FreeCellCells::ALL {
        if cells != default.freecell_cells {
            candidates.push(GameOptions {
                freecell_cells: cells,
                ..default
            });
        }
    }

    let default = default.for_variant(variant);
    let mut sets = vec![default];
    for candidate in candidates {
        let normalized = candidate.for_variant(variant);
        if normalized != default && !sets.contains(&normalized) {
            sets.push(normalized);
        }
    }
    sets
}

fn non_default_passes() -> Vec<StockPasses> {
    match GameOptions::DEFAULT.klondike_passes {
        StockPasses::Unlimited => vec![StockPasses::Three, StockPasses::One],
        StockPasses::Three => vec![StockPasses::Unlimited, StockPasses::One],
        StockPasses::One => vec![StockPasses::Unlimited, StockPasses::Three],
    }
}
