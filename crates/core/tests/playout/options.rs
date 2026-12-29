//! The option sets a variant is played with: the default and every single non-default option that
//! applies to it.

use oxysol_core::{GameOptions, Variant};

pub fn option_sets(variant: Variant) -> Vec<GameOptions> {
    let GameOptions {
        klondike_passes: _,
        klondike_any_empty: _,
        spider_deal_empty: _,
        golf_wrap: _,
        golf_king_stops: _,
        tripeaks_no_wrap: _,
        freecell_cells: _,
        canfield_draw_one: _,
        canfield_partial_move: _,
        belle_lucie_merci: _,
        monte_carlo_auto_close: _,
        nestor_reserve_row: _,
    } = GameOptions::DEFAULT;

    let default = GameOptions::DEFAULT.for_variant(variant);
    let mut sets = vec![default];
    for opt in variant.rules().options() {
        for index in 1..opt.values.as_strs().len() {
            let mut changed = GameOptions::DEFAULT;
            assert!(opt.apply(&mut changed, index), "{}[{index}]", opt.name);
            let normalized = changed.for_variant(variant);
            if normalized != default && !sets.contains(&normalized) {
                sets.push(normalized);
            }
        }
    }
    sets
}
