//! The page of every game: the text keys of its sections and the controls it lists, in the order
//! the window draws them.

use super::Page;
use super::controls::{
    BACK, CLOSE_GAPS, DEAL, DEAL_SCORPION, HINT, NAVIGATE, QUICK_MOVE, REDEAL, RUN, SELECT,
    SELECT_PAIR, SELECT_TOUCHING_PAIR, SELECT_WASTE, STOCK, UNDO, WASTE_QUICK_MOVE, WINNABLE,
};

const MOUSE_NOTE: &str = "rules.control.mouse";
const MOUSE_NOTE_WASTE: &str = "rules.control.mouse_waste";
const MOUSE_NOTE_NO_STOCK: &str = "rules.control.mouse_no_stock";
const MOUSE_NOTE_YUKON: &str = "rules.control.mouse_yukon";
const MOUSE_NOTE_BELLE_LUCIE: &str = "rules.control.mouse_belle_lucie";

pub(in crate::game_ui) const SCORPION_GOAL: &str = "rules.scorpion.goal";
pub(in crate::game_ui) const GOLF_GOAL: &str = "rules.golf.goal";
pub(in crate::game_ui) const TRIPEAKS_GOAL: &str = "rules.tripeaks.goal";
pub(in crate::game_ui) const CANFIELD_GOAL: &str = "rules.canfield.goal";
pub(in crate::game_ui) const BELLE_LUCIE_GOAL: &str = "rules.belle_lucie.goal";

pub(super) const KLONDIKE_MOVES_2: &str = "rules.klondike.moves_2";
pub(super) const KLONDIKE_MOVES_5: &str = "rules.klondike.moves_5";
pub(super) const KLONDIKE_TIPS_3: &str = "rules.klondike.tips_3";
pub(super) const SPIDER_MOVES_5: &str = "rules.spider.moves_5";
pub(super) const FREECELL_LAYOUT_2: &str = "rules.freecell.layout_2";
pub(super) const FREECELL_TIPS_2: &str = "rules.freecell.tips_2";
pub(super) const GOLF_MOVES_2: &str = "rules.golf.moves_2";
pub(super) const TRIPEAKS_MOVES_2: &str = "rules.tripeaks.moves_2";
pub(super) const TRIPEAKS_TIPS_2: &str = "rules.tripeaks.tips_2";
pub(super) const CANFIELD_MOVES_2: &str = "rules.canfield.moves_2";
pub(super) const CANFIELD_MOVES_5: &str = "rules.canfield.moves_5";
pub(super) const BELLE_LUCIE_MOVES_5: &str = "rules.belle_lucie.moves_5";
pub(super) const MONTE_CARLO_LAYOUT_3: &str = "rules.monte_carlo.layout_3";
pub(super) const MONTE_CARLO_MOVES_2: &str = "rules.monte_carlo.moves_2";
pub(super) const MONTE_CARLO_MOVES_4: &str = "rules.monte_carlo.moves_4";
pub(super) const MONTE_CARLO_MOVES_5: &str = "rules.monte_carlo.moves_5";
pub(super) const MONTE_CARLO_TIPS_1: &str = "rules.monte_carlo.tips_1";
pub(super) const MONTE_CARLO_MOUSE: &str = "rules.control.mouse_monte_carlo";

pub(crate) const KLONDIKE: Page = Page {
    goal: &["rules.klondike.goal"],
    layout: &[
        "rules.klondike.layout_1",
        "rules.klondike.layout_2",
        "rules.klondike.layout_3",
    ],
    moves: &[
        "rules.klondike.moves_1",
        KLONDIKE_MOVES_2,
        "rules.klondike.moves_3",
        "rules.klondike.moves_4",
        KLONDIKE_MOVES_5,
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
    controls_note: MOUSE_NOTE,
    tips: &[
        "rules.klondike.tips_1",
        "rules.klondike.tips_2",
        KLONDIKE_TIPS_3,
        "rules.klondike.tips_4",
    ],
};

pub(crate) const SPIDER: Page = Page {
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
        SPIDER_MOVES_5,
    ],
    controls: &[
        NAVIGATE, SELECT, BACK, DEAL, RUN, QUICK_MOVE, UNDO, HINT, WINNABLE,
    ],
    controls_note: MOUSE_NOTE,
    tips: &[
        "rules.spider.tips_1",
        "rules.spider.tips_2",
        "rules.spider.tips_3",
        "rules.spider.tips_4",
    ],
};

pub(crate) const FREECELL: Page = Page {
    goal: &["rules.freecell.goal"],
    layout: &[
        "rules.freecell.layout_1",
        FREECELL_LAYOUT_2,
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
    controls_note: MOUSE_NOTE_NO_STOCK,
    tips: &[
        "rules.freecell.tips_1",
        FREECELL_TIPS_2,
        "rules.freecell.tips_3",
        "rules.freecell.tips_4",
    ],
};

pub(crate) const PYRAMID: Page = Page {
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
    controls_note: "rules.control.mouse_pyramid",
    tips: &[
        "rules.pyramid.tips_1",
        "rules.pyramid.tips_2",
        "rules.pyramid.tips_3",
    ],
};

pub(crate) const YUKON: Page = Page {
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
    controls_note: MOUSE_NOTE_YUKON,
    tips: &[
        "rules.yukon.tips_1",
        "rules.yukon.tips_2",
        "rules.yukon.tips_3",
        "rules.yukon.tips_4",
    ],
};

pub(crate) const SCORPION: Page = Page {
    goal: &[SCORPION_GOAL],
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
        WINNABLE,
    ],
    controls_note: "rules.control.mouse_scorpion",
    tips: &[
        "rules.scorpion.tips_1",
        "rules.scorpion.tips_2",
        "rules.scorpion.tips_3",
        "rules.scorpion.tips_4",
    ],
};

pub(crate) const GOLF: Page = Page {
    goal: &[GOLF_GOAL],
    layout: &["rules.golf.layout_1", "rules.golf.layout_2"],
    moves: &[
        "rules.golf.moves_1",
        GOLF_MOVES_2,
        "rules.golf.moves_3",
        "rules.golf.moves_4",
    ],
    controls: &[
        NAVIGATE,
        SELECT_WASTE,
        BACK,
        STOCK,
        QUICK_MOVE,
        UNDO,
        HINT,
        WINNABLE,
    ],
    controls_note: MOUSE_NOTE_WASTE,
    tips: &[
        "rules.golf.tips_1",
        "rules.golf.tips_2",
        "rules.golf.tips_3",
    ],
};

pub(crate) const TRIPEAKS: Page = Page {
    goal: &[TRIPEAKS_GOAL],
    layout: &["rules.tripeaks.layout_1", "rules.tripeaks.layout_2"],
    moves: &[
        "rules.tripeaks.moves_1",
        TRIPEAKS_MOVES_2,
        "rules.tripeaks.moves_3",
        "rules.tripeaks.moves_4",
    ],
    controls: &[
        NAVIGATE,
        SELECT_WASTE,
        BACK,
        STOCK,
        QUICK_MOVE,
        UNDO,
        HINT,
        WINNABLE,
    ],
    controls_note: MOUSE_NOTE_WASTE,
    tips: &[
        "rules.tripeaks.tips_1",
        TRIPEAKS_TIPS_2,
        "rules.tripeaks.tips_3",
    ],
};

pub(crate) const CANFIELD: Page = Page {
    goal: &[CANFIELD_GOAL],
    layout: &[
        "rules.canfield.layout_1",
        "rules.canfield.layout_2",
        "rules.canfield.layout_3",
    ],
    moves: &[
        "rules.canfield.moves_1",
        CANFIELD_MOVES_2,
        "rules.canfield.moves_3",
        "rules.canfield.moves_4",
        CANFIELD_MOVES_5,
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
    controls_note: MOUSE_NOTE,
    tips: &[
        "rules.canfield.tips_1",
        "rules.canfield.tips_2",
        "rules.canfield.tips_3",
    ],
};

pub(crate) const BELLE_LUCIE: Page = Page {
    goal: &[BELLE_LUCIE_GOAL],
    layout: &["rules.belle_lucie.layout_1", "rules.belle_lucie.layout_2"],
    moves: &[
        "rules.belle_lucie.moves_1",
        "rules.belle_lucie.moves_2",
        "rules.belle_lucie.moves_3",
        "rules.belle_lucie.moves_4",
        BELLE_LUCIE_MOVES_5,
    ],
    controls: &[NAVIGATE, SELECT, BACK, REDEAL, QUICK_MOVE, UNDO, HINT],
    controls_note: MOUSE_NOTE_BELLE_LUCIE,
    tips: &["rules.belle_lucie.tips_1", "rules.belle_lucie.tips_2"],
};

pub(crate) const MONTE_CARLO: Page = Page {
    goal: &["rules.monte_carlo.goal"],
    layout: &[
        "rules.monte_carlo.layout_1",
        "rules.monte_carlo.layout_2",
        MONTE_CARLO_LAYOUT_3,
    ],
    moves: &[
        "rules.monte_carlo.moves_1",
        MONTE_CARLO_MOVES_2,
        "rules.monte_carlo.moves_3",
        MONTE_CARLO_MOVES_4,
        MONTE_CARLO_MOVES_5,
    ],
    controls: &[
        NAVIGATE,
        SELECT_TOUCHING_PAIR,
        BACK,
        CLOSE_GAPS,
        QUICK_MOVE,
        UNDO,
        HINT,
        WINNABLE,
    ],
    controls_note: MONTE_CARLO_MOUSE,
    tips: &[
        MONTE_CARLO_TIPS_1,
        "rules.monte_carlo.tips_2",
        "rules.monte_carlo.tips_3",
        "rules.monte_carlo.tips_4",
        "rules.monte_carlo.tips_5",
    ],
};
