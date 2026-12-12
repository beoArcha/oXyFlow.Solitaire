//! Built-in achievement identifiers, icons and registry list.

use std::borrow::Borrow;
use std::collections::BTreeSet;

use crate::game::GameFamily;

use super::counters::{Counters, keys, started_key, won_key};
use super::rules::{AchievementEntry, AchievementIcon, EveryVariant, Threshold, check_in};

/// Stable identifiers for built-in achievements.
pub mod ids {
    pub const FIRST_GAME: &str = "first_game";
    pub const FIRST_WIN: &str = "first_win";
    pub const FIRST_RESTART: &str = "first_restart";
    pub const WIN_AFTER_RESTART: &str = "win_after_restart";
    pub const TEN_WINS: &str = "ten_wins";
    pub const KLONDIKE_FAMILY_WON: &str = "klondike_family_won";
    pub const SPIDER_FAMILY_WON: &str = "spider_family_won";
    pub const FREE_CELL_FAMILY_WON: &str = "free_cell_family_won";
    pub const PYRAMID_FAMILY_WON: &str = "pyramid_family_won";
    pub const YUKON_FAMILY_WON: &str = "yukon_family_won";
    pub const SCORPION_FAMILY_WON: &str = "scorpion_family_won";
    pub const GOLF_FAMILY_WON: &str = "golf_family_won";
    pub const TRI_PEAKS_FAMILY_WON: &str = "tri_peaks_family_won";
    pub const EVERY_VARIANT_STARTED: &str = "every_variant_started";
    pub const WIN_STREAK_3: &str = "win_streak_3";
    pub const WIN_STREAK_5: &str = "win_streak_5";
    pub const WIN_STREAK_10: &str = "win_streak_10";
    pub const FIFTY_WINS: &str = "fifty_wins";
    pub const HUNDRED_WINS: &str = "hundred_wins";
    pub const FIVE_HUNDRED_WINS: &str = "five_hundred_wins";
    pub const WIN_WITHOUT_HELP: &str = "win_without_help";
}

const TEN_WINS_TARGET: u64 = 10;
const WIN_STREAK_3_TARGET: u64 = 3;
const WIN_STREAK_5_TARGET: u64 = 5;
const WIN_STREAK_10_TARGET: u64 = 10;
const FIFTY_WINS_TARGET: u64 = 50;
const HUNDRED_WINS_TARGET: u64 = 100;
const FIVE_HUNDRED_WINS_TARGET: u64 = 500;

const FIRST_GAME_RULE: Threshold = Threshold {
    id: ids::FIRST_GAME,
    counter: keys::GAMES_STARTED,
    at_least: 1,
};

const FIRST_WIN_RULE: Threshold = Threshold {
    id: ids::FIRST_WIN,
    counter: keys::WINS,
    at_least: 1,
};

const FIRST_RESTART_RULE: Threshold = Threshold {
    id: ids::FIRST_RESTART,
    counter: keys::RESTARTS,
    at_least: 1,
};

const WIN_AFTER_RESTART_RULE: Threshold = Threshold {
    id: ids::WIN_AFTER_RESTART,
    counter: keys::WINS_AFTER_RESTART,
    at_least: 1,
};

const TEN_WINS_RULE: Threshold = Threshold {
    id: ids::TEN_WINS,
    counter: keys::WINS,
    at_least: TEN_WINS_TARGET,
};

const KLONDIKE_FAMILY_RULE: EveryVariant = EveryVariant {
    id: ids::KLONDIKE_FAMILY_WON,
    family: Some(GameFamily::Klondike),
    key: won_key,
};

const SPIDER_FAMILY_RULE: EveryVariant = EveryVariant {
    id: ids::SPIDER_FAMILY_WON,
    family: Some(GameFamily::Spider),
    key: won_key,
};

const FREE_CELL_FAMILY_RULE: EveryVariant = EveryVariant {
    id: ids::FREE_CELL_FAMILY_WON,
    family: Some(GameFamily::FreeCell),
    key: won_key,
};

const PYRAMID_FAMILY_RULE: EveryVariant = EveryVariant {
    id: ids::PYRAMID_FAMILY_WON,
    family: Some(GameFamily::Pyramid),
    key: won_key,
};

const YUKON_FAMILY_RULE: EveryVariant = EveryVariant {
    id: ids::YUKON_FAMILY_WON,
    family: Some(GameFamily::Yukon),
    key: won_key,
};

const SCORPION_FAMILY_RULE: EveryVariant = EveryVariant {
    id: ids::SCORPION_FAMILY_WON,
    family: Some(GameFamily::Scorpion),
    key: won_key,
};

const GOLF_FAMILY_RULE: EveryVariant = EveryVariant {
    id: ids::GOLF_FAMILY_WON,
    family: Some(GameFamily::Golf),
    key: won_key,
};

const TRI_PEAKS_FAMILY_RULE: EveryVariant = EveryVariant {
    id: ids::TRI_PEAKS_FAMILY_WON,
    family: Some(GameFamily::TriPeaks),
    key: won_key,
};

const EVERY_VARIANT_STARTED_RULE: EveryVariant = EveryVariant {
    id: ids::EVERY_VARIANT_STARTED,
    family: None,
    key: started_key,
};

const WIN_STREAK_3_RULE: Threshold = Threshold {
    id: ids::WIN_STREAK_3,
    counter: keys::BEST_WIN_STREAK,
    at_least: WIN_STREAK_3_TARGET,
};

const WIN_STREAK_5_RULE: Threshold = Threshold {
    id: ids::WIN_STREAK_5,
    counter: keys::BEST_WIN_STREAK,
    at_least: WIN_STREAK_5_TARGET,
};

const WIN_STREAK_10_RULE: Threshold = Threshold {
    id: ids::WIN_STREAK_10,
    counter: keys::BEST_WIN_STREAK,
    at_least: WIN_STREAK_10_TARGET,
};

const FIFTY_WINS_RULE: Threshold = Threshold {
    id: ids::FIFTY_WINS,
    counter: keys::WINS,
    at_least: FIFTY_WINS_TARGET,
};

const HUNDRED_WINS_RULE: Threshold = Threshold {
    id: ids::HUNDRED_WINS,
    counter: keys::WINS,
    at_least: HUNDRED_WINS_TARGET,
};

const FIVE_HUNDRED_WINS_RULE: Threshold = Threshold {
    id: ids::FIVE_HUNDRED_WINS,
    counter: keys::WINS,
    at_least: FIVE_HUNDRED_WINS_TARGET,
};

const WIN_WITHOUT_HELP_RULE: Threshold = Threshold {
    id: ids::WIN_WITHOUT_HELP,
    counter: keys::WINS_WITHOUT_HELP,
    at_least: 1,
};

/// Ordered list of all achievements known to this build.
pub const REGISTRY: &[AchievementEntry] = &[
    AchievementEntry {
        rule: &FIRST_GAME_RULE,
        icon: AchievementIcon {
            unicode: "☺",
            ascii: ":)",
        },
    },
    AchievementEntry {
        rule: &FIRST_WIN_RULE,
        icon: AchievementIcon {
            unicode: "☼",
            ascii: "*",
        },
    },
    AchievementEntry {
        rule: &FIRST_RESTART_RULE,
        icon: AchievementIcon {
            unicode: "◊",
            ascii: "<>",
        },
    },
    AchievementEntry {
        rule: &WIN_AFTER_RESTART_RULE,
        icon: AchievementIcon {
            unicode: "‼",
            ascii: "!!",
        },
    },
    AchievementEntry {
        rule: &TEN_WINS_RULE,
        icon: AchievementIcon {
            unicode: "∞",
            ascii: "10",
        },
    },
    AchievementEntry {
        rule: &KLONDIKE_FAMILY_RULE,
        icon: AchievementIcon {
            unicode: "▲",
            ascii: "K1",
        },
    },
    AchievementEntry {
        rule: &SPIDER_FAMILY_RULE,
        icon: AchievementIcon {
            unicode: "●",
            ascii: "S1",
        },
    },
    AchievementEntry {
        rule: &FREE_CELL_FAMILY_RULE,
        icon: AchievementIcon {
            unicode: "■",
            ascii: "FC",
        },
    },
    AchievementEntry {
        rule: &PYRAMID_FAMILY_RULE,
        icon: AchievementIcon {
            unicode: "▄",
            ascii: "P1",
        },
    },
    AchievementEntry {
        rule: &YUKON_FAMILY_RULE,
        icon: AchievementIcon {
            unicode: "▼",
            ascii: "Y1",
        },
    },
    AchievementEntry {
        rule: &SCORPION_FAMILY_RULE,
        icon: AchievementIcon {
            unicode: "◙",
            ascii: "C1",
        },
    },
    AchievementEntry {
        rule: &GOLF_FAMILY_RULE,
        icon: AchievementIcon {
            unicode: "○",
            ascii: "G1",
        },
    },
    AchievementEntry {
        rule: &TRI_PEAKS_FAMILY_RULE,
        icon: AchievementIcon {
            unicode: "◦",
            ascii: "T1",
        },
    },
    AchievementEntry {
        rule: &EVERY_VARIANT_STARTED_RULE,
        icon: AchievementIcon {
            unicode: "□",
            ascii: "21",
        },
    },
    AchievementEntry {
        rule: &WIN_STREAK_3_RULE,
        icon: AchievementIcon {
            unicode: "►",
            ascii: "3>",
        },
    },
    AchievementEntry {
        rule: &WIN_STREAK_5_RULE,
        icon: AchievementIcon {
            unicode: "»",
            ascii: "5>",
        },
    },
    AchievementEntry {
        rule: &WIN_STREAK_10_RULE,
        icon: AchievementIcon {
            unicode: "›",
            ascii: ">>",
        },
    },
    AchievementEntry {
        rule: &FIFTY_WINS_RULE,
        icon: AchievementIcon {
            unicode: "♪",
            ascii: "50",
        },
    },
    AchievementEntry {
        rule: &HUNDRED_WINS_RULE,
        icon: AchievementIcon {
            unicode: "♫",
            ascii: "1H",
        },
    },
    AchievementEntry {
        rule: &FIVE_HUNDRED_WINS_RULE,
        icon: AchievementIcon {
            unicode: "‰",
            ascii: "5H",
        },
    },
    AchievementEntry {
        rule: &WIN_WITHOUT_HELP_RULE,
        icon: AchievementIcon {
            unicode: "§",
            ascii: "0H",
        },
    },
];

/// Looks up a built-in achievement entry by its stable identifier.
pub fn find(id: &str) -> Option<&'static AchievementEntry> {
    REGISTRY.iter().find(|entry| entry.id() == id)
}

/// Returns the ids of newly earned built-in achievements for `counters`, skipping `already_earned`.
pub fn check<S>(counters: &Counters, already_earned: &BTreeSet<S>) -> Vec<&'static str>
where
    S: Borrow<str> + Ord,
{
    check_in(REGISTRY, counters, already_earned)
}
