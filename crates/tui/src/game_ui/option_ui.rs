//! The texts of every rule option, keyed by its core [`OptionId`]: the Settings row, its
//! description, one text per value and the header badge per non-default value.

use oxysol_core::{GameOptions, OptionDef, OptionId, Variant};

use crate::i18n::t;

/// The localization keys that name one rule option and its values in the interface.
pub struct OptionUi {
    pub label_key: &'static str,
    pub description_key: &'static str,
    /// One key per value in `OptionDef::values.as_strs()`, default at index 0.
    pub value_keys: &'static [&'static str],
    /// Header badge key per value (`None` at index 0 for the default).
    pub header_keys: &'static [Option<&'static str>],
}

const KLONDIKE_PASSES: OptionUi = OptionUi {
    label_key: "settings.row.klondike_passes",
    description_key: "settings.desc.klondike_passes",
    value_keys: &[
        "settings.game_option.passes_unlimited",
        "settings.game_option.passes_three",
        "settings.game_option.passes_one",
    ],
    header_keys: &[
        None,
        Some("board.header.option.passes_three"),
        Some("board.header.option.passes_one"),
    ],
};

const KLONDIKE_ANY_EMPTY: OptionUi = OptionUi {
    label_key: "settings.row.klondike_empty_column",
    description_key: "settings.desc.klondike_empty_column",
    value_keys: &[
        "settings.game_option.king_only",
        "settings.game_option.any_card",
    ],
    header_keys: &[None, Some("board.header.option.any_empty")],
};

const SPIDER_DEAL_EMPTY: OptionUi = OptionUi {
    label_key: "settings.row.spider_deal",
    description_key: "settings.desc.spider_deal",
    value_keys: &[
        "settings.game_option.columns_filled",
        "settings.game_option.any_time",
    ],
    header_keys: &[None, Some("board.header.option.spider_deal")],
};

const FREECELL_CELLS: OptionUi = OptionUi {
    label_key: "settings.row.freecell_cells",
    description_key: "settings.desc.freecell_cells",
    value_keys: &[
        "settings.game_option.cells_four",
        "settings.game_option.cells_three",
        "settings.game_option.cells_two",
        "settings.game_option.cells_one",
    ],
    header_keys: &[
        None,
        Some("board.header.option.freecell_cells_three"),
        Some("board.header.option.freecell_cells_two"),
        Some("board.header.option.freecell_cells_one"),
    ],
};

const ADJACENT_KEY: &str = "settings.game_option.adjacent";
const NOT_ADJACENT_KEY: &str = "settings.game_option.not_adjacent";

const GOLF_WRAP: OptionUi = OptionUi {
    label_key: "settings.row.golf_wrap",
    description_key: "settings.desc.golf_wrap",
    value_keys: &[NOT_ADJACENT_KEY, ADJACENT_KEY],
    header_keys: &[None, Some("board.header.option.golf_wrap")],
};

const GOLF_KING_STOPS: OptionUi = OptionUi {
    label_key: "settings.row.golf_king_stops",
    description_key: "settings.desc.golf_king_stops",
    value_keys: &[
        "settings.game_option.queen_follows",
        "settings.game_option.nothing_follows",
    ],
    header_keys: &[None, Some("board.header.option.golf_king_stops")],
};

const TRIPEAKS_NO_WRAP: OptionUi = OptionUi {
    label_key: "settings.row.tripeaks_wrap",
    description_key: "settings.desc.tripeaks_wrap",
    value_keys: &[ADJACENT_KEY, NOT_ADJACENT_KEY],
    header_keys: &[None, Some("board.header.option.tripeaks_no_wrap")],
};

const CANFIELD_DRAW_ONE: OptionUi = OptionUi {
    label_key: "settings.row.canfield_draw_one",
    description_key: "settings.desc.canfield_draw_one",
    value_keys: &[
        "settings.game_option.draw_three",
        "settings.game_option.draw_one",
    ],
    header_keys: &[None, Some("board.header.option.canfield_draw_one")],
};

const CANFIELD_PARTIAL_MOVE: OptionUi = OptionUi {
    label_key: "settings.row.canfield_partial_move",
    description_key: "settings.desc.canfield_partial_move",
    value_keys: &[
        "settings.game_option.whole_column",
        "settings.game_option.partial_column",
    ],
    header_keys: &[None, Some("board.header.option.canfield_partial_move")],
};

const BELLE_LUCIE_MERCI: OptionUi = OptionUi {
    label_key: "settings.row.belle_lucie_merci",
    description_key: "settings.desc.belle_lucie_merci",
    value_keys: &[
        "settings.game_option.merci_off",
        "settings.game_option.merci_on",
    ],
    header_keys: &[None, Some("board.header.option.belle_lucie_merci")],
};

const MONTE_CARLO_AUTO_CLOSE: OptionUi = OptionUi {
    label_key: "settings.row.monte_carlo_auto_close",
    description_key: "settings.desc.monte_carlo_auto_close",
    value_keys: &[
        "settings.game_option.gaps_manual",
        "settings.game_option.gaps_auto",
    ],
    header_keys: &[None, Some("board.header.option.monte_carlo_auto_close")],
};

const NESTOR_RESERVE_ROW: OptionUi = OptionUi {
    label_key: "settings.row.nestor_reserve_row",
    description_key: "settings.desc.nestor_reserve_row",
    value_keys: &[
        "settings.game_option.reserve_all_open",
        "settings.game_option.reserve_last_only",
    ],
    header_keys: &[None, Some("board.header.option.nestor_reserve_row")],
};

/// The texts of one rule option.
pub const fn option_ui(id: OptionId) -> &'static OptionUi {
    match id {
        OptionId::KlondikePasses => &KLONDIKE_PASSES,
        OptionId::KlondikeAnyEmpty => &KLONDIKE_ANY_EMPTY,
        OptionId::SpiderDealEmpty => &SPIDER_DEAL_EMPTY,
        OptionId::FreeCellCells => &FREECELL_CELLS,
        OptionId::GolfWrap => &GOLF_WRAP,
        OptionId::GolfKingStops => &GOLF_KING_STOPS,
        OptionId::TriPeaksNoWrap => &TRIPEAKS_NO_WRAP,
        OptionId::CanfieldDrawOne => &CANFIELD_DRAW_ONE,
        OptionId::CanfieldPartialMove => &CANFIELD_PARTIAL_MOVE,
        OptionId::BelleLucieMerci => &BELLE_LUCIE_MERCI,
        OptionId::MonteCarloAutoClose => &MONTE_CARLO_AUTO_CLOSE,
        OptionId::NestorReserveRow => &NESTOR_RESERVE_ROW,
    }
}

/// Every rule option definition of all games, in [`Variant::ALL`] order, each option once.
pub(crate) fn all_option_defs() -> Vec<&'static OptionDef> {
    let mut defs: Vec<&'static OptionDef> = Vec::new();
    for variant in Variant::ALL {
        for def in variant.rules().options() {
            if !defs.iter().any(|seen| seen.id == def.id) {
                defs.push(def);
            }
        }
    }
    defs
}

/// The definition of one option, from the games that carry it.
fn option_def(id: OptionId) -> Option<&'static OptionDef> {
    all_option_defs().into_iter().find(|def| def.id == id)
}

/// The text a Settings row shows for `options`.
pub(crate) fn value_text(id: OptionId, options: &GameOptions) -> String {
    let ui = option_ui(id);
    let key = option_def(id)
        .and_then(|def| ui.value_keys.get(def.index(options)).copied())
        .or_else(|| ui.value_keys.first().copied());
    key.map_or_else(String::new, |key| t(key).into_owned())
}

/// `options` after one step on `id` (`forward` to the next value, wrapping at both ends).
pub(crate) fn stepped(id: OptionId, options: GameOptions, forward: bool) -> GameOptions {
    let Some(def) = option_def(id) else {
        return options;
    };
    let count = def.values.as_strs().len();
    if count == 0 {
        return options;
    }
    let index = def.index(&options);
    let next = if forward {
        (index + 1) % count
    } else {
        (index + count - 1) % count
    };
    let mut stepped = options;
    if def.apply(&mut stepped, next) {
        stepped
    } else {
        options
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Locale, set_locale};
    use crate::screens::settings::options::Field;
    use crate::screens::settings::tabs::Tab;

    fn en_texts(keys: &[&str]) -> Vec<String> {
        keys.iter().map(|key| t(key).into_owned()).collect()
    }

    #[test]
    fn every_option_has_a_key_for_every_value_and_the_header_starts_with_none() {
        for def in all_option_defs() {
            let ui = option_ui(def.id);
            let count = def.values.as_strs().len();
            assert_eq!(ui.value_keys.len(), count, "{:?} values", def.id);
            assert_eq!(ui.header_keys.len(), count, "{:?} header", def.id);
            assert_eq!(ui.header_keys.first(), Some(&None), "{:?}", def.id);
        }
    }

    #[test]
    fn every_option_key_has_a_text_in_every_locale() {
        for locale in Locale::offered() {
            set_locale(locale);
            for def in all_option_defs() {
                let ui = option_ui(def.id);
                let mut keys = vec![ui.label_key, ui.description_key];
                keys.extend_from_slice(ui.value_keys);
                keys.extend(ui.header_keys.iter().flatten().copied());
                for key in keys {
                    let text = t(key);
                    assert_ne!(text.as_ref(), key, "{locale:?} {key}");
                    assert!(!text.is_empty(), "{locale:?} {key}");
                }
            }
        }
        set_locale(Locale::EnUs);
    }

    struct Expected {
        id: OptionId,
        values: &'static [&'static str],
        header: &'static [Option<&'static str>],
    }

    #[test]
    fn every_value_reads_as_expected_in_the_row_and_in_the_header() {
        set_locale(Locale::EnUs);
        let expected: [Expected; 12] = [
            Expected {
                id: OptionId::KlondikePasses,
                values: &["Unlimited passes", "3 passes total", "1 pass, no recycle"],
                header: &[None, Some("3 stock passes"), Some("1 stock pass")],
            },
            Expected {
                id: OptionId::KlondikeAnyEmpty,
                values: &["King only", "Any card"],
                header: &[None, Some("Any card on empty")],
            },
            Expected {
                id: OptionId::SpiderDealEmpty,
                values: &["Fill columns first", "Allow empty columns"],
                header: &[None, Some("Deal with empty column")],
            },
            Expected {
                id: OptionId::FreeCellCells,
                values: &[
                    "4 free cells",
                    "3 free cells",
                    "2 free cells",
                    "1 free cell",
                ],
                header: &[
                    None,
                    Some("3 free cells"),
                    Some("2 free cells"),
                    Some("1 free cell"),
                ],
            },
            Expected {
                id: OptionId::GolfWrap,
                values: &["Cannot be joined", "Can be joined"],
                header: &[None, Some("King–Ace adjacent")],
            },
            Expected {
                id: OptionId::GolfKingStops,
                values: &["Play goes on", "Play stops (harder)"],
                header: &[None, Some("Nothing on a King")],
            },
            Expected {
                id: OptionId::TriPeaksNoWrap,
                values: &["Can be joined", "Cannot be joined"],
                header: &[None, Some("King–Ace not adjacent")],
            },
            Expected {
                id: OptionId::CanfieldDrawOne,
                values: &["3 cards at a time", "1 card at a time"],
                header: &[None, Some("Draw 1")],
            },
            Expected {
                id: OptionId::CanfieldPartialMove,
                values: &["Whole column only", "Part of a column"],
                header: &[None, Some("Part of a column")],
            },
            Expected {
                id: OptionId::BelleLucieMerci,
                values: &["No extra move", "1 buried card, once"],
                header: &[None, Some("Merci on")],
            },
            Expected {
                id: OptionId::MonteCarloAutoClose,
                values: &["Close by hand", "Close by themselves"],
                header: &[None, Some("Gaps close by themselves")],
            },
            Expected {
                id: OptionId::NestorReserveRow,
                values: &["All four open", "Last one only"],
                header: &[None, Some("Reserve in a row")],
            },
        ];
        for case in expected {
            let Expected { id, values, header } = case;
            let ui = option_ui(id);
            assert_eq!(en_texts(ui.value_keys), values, "{id:?} row values");
            let header_texts: Vec<Option<String>> = ui
                .header_keys
                .iter()
                .map(|key| key.map(|key| t(key).into_owned()))
                .collect();
            let expected_header: Vec<Option<String>> = header
                .iter()
                .map(|text| text.map(ToOwned::to_owned))
                .collect();
            assert_eq!(header_texts, expected_header, "{id:?} header values");
        }
    }

    #[test]
    fn the_rules_rows_are_the_options_of_all_games_in_variant_order() {
        let derived: Vec<OptionId> = all_option_defs().iter().map(|def| def.id).collect();
        assert_eq!(
            derived,
            [
                OptionId::KlondikePasses,
                OptionId::KlondikeAnyEmpty,
                OptionId::SpiderDealEmpty,
                OptionId::FreeCellCells,
                OptionId::GolfWrap,
                OptionId::GolfKingStops,
                OptionId::TriPeaksNoWrap,
                OptionId::CanfieldDrawOne,
                OptionId::CanfieldPartialMove,
                OptionId::BelleLucieMerci,
                OptionId::MonteCarloAutoClose,
                OptionId::NestorReserveRow,
            ]
        );
        let rows: Vec<OptionId> = Tab::Rules
            .fields()
            .iter()
            .filter_map(|field| match field {
                Field::GameOption(id) => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(rows, derived, "Rules tab option rows");
    }
}
