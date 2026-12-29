//! Which template key a page line uses under the game options: a line that only the default rules
//! show disappears or names the rule that is on instead.

use oxysol_core::{FreeCellCells, GameFamily, GameOptions, StockPasses};

/// Resolves a template key of `rules` under `options`, returning `None` when a default-only line
/// does not apply to the active rules.
pub fn resolve_key(
    rules: GameFamily,
    options: GameOptions,
    key: &'static str,
) -> Option<&'static str> {
    match rules {
        GameFamily::Klondike => resolve_klondike(options, key),
        GameFamily::Spider => resolve_spider(options, key),
        GameFamily::FreeCell => resolve_freecell(options, key),
        GameFamily::Golf => resolve_golf(options, key),
        GameFamily::TriPeaks => resolve_tripeaks(options, key),
        GameFamily::Canfield => resolve_canfield(options, key),
        GameFamily::BelleLucie => resolve_belle_lucie(options, key),
        GameFamily::MonteCarlo => resolve_monte_carlo(options, key),
        GameFamily::Pyramid | GameFamily::Yukon | GameFamily::Scorpion => Some(key),
    }
}

fn resolve_freecell(options: GameOptions, key: &'static str) -> Option<&'static str> {
    match key {
        "rules.freecell.layout_2" => Some(match options.freecell_cells {
            FreeCellCells::One => "rules.freecell.layout_2_one",
            FreeCellCells::Two => "rules.freecell.layout_2_two",
            FreeCellCells::Three => "rules.freecell.layout_2_three",
            FreeCellCells::Four => key,
        }),
        "rules.freecell.tips_2" if options.freecell_cells != FreeCellCells::Four => {
            Some("rules.freecell.tips_2_fewer")
        }
        _ => Some(key),
    }
}

fn resolve_klondike(options: GameOptions, key: &'static str) -> Option<&'static str> {
    match key {
        "rules.klondike.moves_2" if options.klondike_any_empty => {
            Some("rules.klondike.moves_2_any_empty")
        }
        "rules.klondike.moves_5" => match options.klondike_passes {
            StockPasses::Unlimited => Some(key),
            StockPasses::Three => Some("rules.klondike.moves_5_passes_3"),
            StockPasses::One => Some("rules.klondike.moves_5_passes_1"),
        },
        "rules.klondike.tips_3" if options.klondike_any_empty => None,
        _ => Some(key),
    }
}

fn resolve_spider(options: GameOptions, key: &'static str) -> Option<&'static str> {
    match key {
        "rules.spider.moves_5" if options.spider_deal_empty => {
            Some("rules.spider.moves_5_deal_empty")
        }
        _ => Some(key),
    }
}

fn resolve_tripeaks(options: GameOptions, key: &'static str) -> Option<&'static str> {
    match key {
        "rules.tripeaks.moves_2" if options.tripeaks_no_wrap => {
            Some("rules.tripeaks.moves_2_no_wrap")
        }
        "rules.tripeaks.tips_2" if options.tripeaks_no_wrap => None,
        _ => Some(key),
    }
}

fn resolve_golf(options: GameOptions, key: &'static str) -> Option<&'static str> {
    match key {
        "rules.golf.moves_2" => Some(match (options.golf_wrap, options.golf_king_stops) {
            (false, false) => key,
            (true, false) => "rules.golf.moves_2_wrap",
            (false, true) => "rules.golf.moves_2_king_stops",
            (true, true) => "rules.golf.moves_2_wrap_king_stops",
        }),
        _ => Some(key),
    }
}

fn resolve_canfield(options: GameOptions, key: &'static str) -> Option<&'static str> {
    match key {
        "rules.canfield.moves_2" if options.canfield_partial_move => {
            Some("rules.canfield.moves_2_partial")
        }
        "rules.canfield.moves_5" if options.canfield_draw_one => {
            Some("rules.canfield.moves_5_draw_one")
        }
        _ => Some(key),
    }
}

fn resolve_belle_lucie(options: GameOptions, key: &'static str) -> Option<&'static str> {
    match key {
        "rules.belle_lucie.moves_5" if options.belle_lucie_merci => {
            Some("rules.belle_lucie.moves_5_merci")
        }
        _ => Some(key),
    }
}

fn resolve_monte_carlo(options: GameOptions, key: &'static str) -> Option<&'static str> {
    match key {
        "rules.monte_carlo.moves_2" if options.monte_carlo_auto_close => {
            Some("rules.monte_carlo.moves_2_auto_close")
        }
        "rules.monte_carlo.moves_4" if options.monte_carlo_auto_close => {
            Some("rules.monte_carlo.moves_4_auto_close")
        }
        "rules.monte_carlo.tips_1" if options.monte_carlo_auto_close => None,
        "rules.control.mouse_monte_carlo" if options.monte_carlo_auto_close => {
            Some("rules.control.mouse_monte_carlo_auto_close")
        }
        "rules.monte_carlo.layout_3" if options.nestor_reserve_row => {
            Some("rules.monte_carlo.layout_3_reserve_row")
        }
        "rules.monte_carlo.moves_5" if options.nestor_reserve_row => {
            Some("rules.monte_carlo.moves_5_reserve_row")
        }
        _ => Some(key),
    }
}
