//! What each game's page is made of: the localization keys of its text and the controls it lists.
//! The words live in `locales/*/rules.toml`; the keys come from the key table at draw time.

use oxysol_core::{FreeCellCells, GameOptions, StockPasses};

use super::state::Rules;
use crate::action::Action;

/// One line of the controls section: the actions whose keys are shown and what they do.
#[derive(Debug, Clone, Copy)]
pub struct Control {
    pub actions: &'static [Action],
    pub text: &'static str,
}

/// The content of one game's page.
#[derive(Debug, Clone, Copy)]
pub struct Page {
    pub goal: &'static [&'static str],
    pub layout: &'static [&'static str],
    pub moves: &'static [&'static str],
    pub controls: &'static [Control],
    pub controls_note: &'static str,
    pub tips: &'static [&'static str],
}

const NAVIGATE: Control = Control {
    actions: &[Action::Left, Action::Right, Action::Up, Action::Down],
    text: "rules.control.navigate",
};
const SELECT: Control = Control {
    actions: &[Action::Select],
    text: "rules.control.select",
};
const SELECT_PAIR: Control = Control {
    actions: &[Action::Select],
    text: "rules.control.select_pair",
};
const BACK: Control = Control {
    actions: &[Action::Back],
    text: "rules.control.back",
};
const STOCK: Control = Control {
    actions: &[Action::Stock],
    text: "rules.control.stock",
};
const DEAL: Control = Control {
    actions: &[Action::Stock],
    text: "rules.control.deal",
};
const DEAL_SCORPION: Control = Control {
    actions: &[Action::Stock],
    text: "rules.control.deal_scorpion",
};
const RUN: Control = Control {
    actions: &[Action::RunMore, Action::RunLess],
    text: "rules.control.run",
};
const QUICK_MOVE: Control = Control {
    actions: &[Action::QuickMove],
    text: "rules.control.quick_move",
};
const WASTE_QUICK_MOVE: Control = Control {
    actions: &[Action::WasteQuickMove],
    text: "rules.control.waste_quick_move",
};
const UNDO: Control = Control {
    actions: &[Action::Undo],
    text: "rules.control.undo",
};
const HINT: Control = Control {
    actions: &[Action::Hint],
    text: "rules.control.hint",
};

const WINNABLE: Control = Control {
    actions: &[Action::Winnable],
    text: "rules.control.winnable",
};

const KLONDIKE: Page = Page {
    goal: &["rules.klondike.goal"],
    layout: &[
        "rules.klondike.layout_1",
        "rules.klondike.layout_2",
        "rules.klondike.layout_3",
    ],
    moves: &[
        "rules.klondike.moves_1",
        "rules.klondike.moves_2",
        "rules.klondike.moves_3",
        "rules.klondike.moves_4",
        "rules.klondike.moves_5",
    ],
    controls: &[
        NAVIGATE,
        SELECT,
        BACK,
        STOCK,
        RUN,
        QUICK_MOVE,
        WASTE_QUICK_MOVE,
        UNDO,
        HINT,
        WINNABLE,
    ],
    controls_note: "rules.control.mouse",
    tips: &[
        "rules.klondike.tips_1",
        "rules.klondike.tips_2",
        "rules.klondike.tips_3",
        "rules.klondike.tips_4",
    ],
};

const SPIDER: Page = Page {
    goal: &["rules.spider.goal"],
    layout: &[
        "rules.spider.layout_1",
        "rules.spider.layout_2",
        "rules.spider.layout_3",
    ],
    moves: &[
        "rules.spider.moves_1",
        "rules.spider.moves_2",
        "rules.spider.moves_3",
        "rules.spider.moves_4",
        "rules.spider.moves_5",
    ],
    controls: &[
        NAVIGATE, SELECT, BACK, DEAL, RUN, QUICK_MOVE, UNDO, HINT, WINNABLE,
    ],
    controls_note: "rules.control.mouse",
    tips: &[
        "rules.spider.tips_1",
        "rules.spider.tips_2",
        "rules.spider.tips_3",
        "rules.spider.tips_4",
    ],
};

const FREECELL: Page = Page {
    goal: &["rules.freecell.goal"],
    layout: &[
        "rules.freecell.layout_1",
        "rules.freecell.layout_2",
        "rules.freecell.layout_3",
        "rules.freecell.layout_4",
        "rules.freecell.layout_5",
    ],
    moves: &[
        "rules.freecell.moves_1",
        "rules.freecell.moves_2",
        "rules.freecell.moves_3",
        "rules.freecell.moves_4",
        "rules.freecell.moves_5",
    ],
    controls: &[
        NAVIGATE, SELECT, BACK, RUN, QUICK_MOVE, UNDO, HINT, WINNABLE,
    ],
    controls_note: "rules.control.mouse",
    tips: &[
        "rules.freecell.tips_1",
        "rules.freecell.tips_2",
        "rules.freecell.tips_3",
        "rules.freecell.tips_4",
    ],
};

const PYRAMID: Page = Page {
    goal: &["rules.pyramid.goal"],
    layout: &[
        "rules.pyramid.layout_1",
        "rules.pyramid.layout_2",
        "rules.pyramid.layout_3",
        "rules.pyramid.layout_4",
    ],
    moves: &[
        "rules.pyramid.moves_1",
        "rules.pyramid.moves_2",
        "rules.pyramid.moves_3",
        "rules.pyramid.moves_4",
    ],
    controls: &[
        NAVIGATE,
        SELECT_PAIR,
        BACK,
        STOCK,
        QUICK_MOVE,
        WASTE_QUICK_MOVE,
        UNDO,
        HINT,
        WINNABLE,
    ],
    controls_note: "rules.control.mouse",
    tips: &[
        "rules.pyramid.tips_1",
        "rules.pyramid.tips_2",
        "rules.pyramid.tips_3",
    ],
};

const YUKON: Page = Page {
    goal: &["rules.yukon.goal"],
    layout: &[
        "rules.yukon.layout_1",
        "rules.yukon.layout_2",
        "rules.yukon.layout_3",
        "rules.yukon.layout_4",
        "rules.yukon.layout_5",
        "rules.yukon.layout_6",
    ],
    moves: &[
        "rules.yukon.moves_1",
        "rules.yukon.moves_2",
        "rules.yukon.moves_3",
        "rules.yukon.moves_4",
        "rules.yukon.moves_5",
    ],
    controls: &[
        NAVIGATE, SELECT, BACK, RUN, QUICK_MOVE, UNDO, HINT, WINNABLE,
    ],
    controls_note: "rules.control.mouse",
    tips: &[
        "rules.yukon.tips_1",
        "rules.yukon.tips_2",
        "rules.yukon.tips_3",
        "rules.yukon.tips_4",
    ],
};

const SCORPION: Page = Page {
    goal: &["rules.scorpion.goal"],
    layout: &[
        "rules.scorpion.layout_1",
        "rules.scorpion.layout_2",
        "rules.scorpion.layout_3",
        "rules.scorpion.layout_4",
    ],
    moves: &[
        "rules.scorpion.moves_1",
        "rules.scorpion.moves_2",
        "rules.scorpion.moves_3",
        "rules.scorpion.moves_4",
        "rules.scorpion.moves_5",
        "rules.scorpion.moves_6",
    ],
    controls: &[
        NAVIGATE,
        SELECT,
        BACK,
        DEAL_SCORPION,
        RUN,
        QUICK_MOVE,
        UNDO,
        HINT,
    ],
    controls_note: "rules.control.mouse_scorpion",
    tips: &[
        "rules.scorpion.tips_1",
        "rules.scorpion.tips_2",
        "rules.scorpion.tips_3",
        "rules.scorpion.tips_4",
    ],
};

const GOLF: Page = Page {
    goal: &["rules.golf.goal"],
    layout: &["rules.golf.layout_1", "rules.golf.layout_2"],
    moves: &[
        "rules.golf.moves_1",
        "rules.golf.moves_2",
        "rules.golf.moves_3",
        "rules.golf.moves_4",
    ],
    controls: &[
        NAVIGATE, SELECT, BACK, STOCK, QUICK_MOVE, UNDO, HINT, WINNABLE,
    ],
    controls_note: "rules.control.mouse",
    tips: &[
        "rules.golf.tips_1",
        "rules.golf.tips_2",
        "rules.golf.tips_3",
    ],
};

const TRIPEAKS: Page = Page {
    goal: &["rules.tripeaks.goal"],
    layout: &["rules.tripeaks.layout_1", "rules.tripeaks.layout_2"],
    moves: &[
        "rules.tripeaks.moves_1",
        "rules.tripeaks.moves_2",
        "rules.tripeaks.moves_3",
        "rules.tripeaks.moves_4",
    ],
    controls: &[
        NAVIGATE, SELECT, BACK, STOCK, QUICK_MOVE, UNDO, HINT, WINNABLE,
    ],
    controls_note: "rules.control.mouse",
    tips: &[
        "rules.tripeaks.tips_1",
        "rules.tripeaks.tips_2",
        "rules.tripeaks.tips_3",
    ],
};

/// The page of `rules`.
pub const fn page(rules: Rules) -> Page {
    match rules {
        Rules::Klondike => KLONDIKE,
        Rules::Spider => SPIDER,
        Rules::FreeCell => FREECELL,
        Rules::Pyramid => PYRAMID,
        Rules::Yukon => YUKON,
        Rules::Scorpion => SCORPION,
        Rules::Golf => GOLF,
        Rules::TriPeaks => TRIPEAKS,
    }
}

/// Resolves a template key of `rules` under `options`, returning `None` when a default-only line
/// does not apply to the active rules.
pub fn resolve_key(rules: Rules, options: GameOptions, key: &'static str) -> Option<&'static str> {
    match rules {
        Rules::Klondike => resolve_klondike(options, key),
        Rules::Spider => resolve_spider(options, key),
        Rules::FreeCell => resolve_freecell(options, key),
        Rules::Golf => resolve_golf(options, key),
        Rules::TriPeaks => resolve_tripeaks(options, key),
        Rules::Pyramid | Rules::Yukon | Rules::Scorpion => Some(key),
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
