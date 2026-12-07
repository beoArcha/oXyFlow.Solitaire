//! Built-in achievement identifiers, icons and registry list.

use std::borrow::Borrow;
use std::collections::BTreeSet;

use super::counters::{Counters, keys};
use super::rules::{AchievementEntry, AchievementIcon, Threshold, check_in};

/// Stable identifiers for built-in achievements.
pub mod ids {
    pub const FIRST_GAME: &str = "first_game";
    pub const FIRST_WIN: &str = "first_win";
    pub const FIRST_RESTART: &str = "first_restart";
    pub const WIN_AFTER_RESTART: &str = "win_after_restart";
    pub const TEN_WINS: &str = "ten_wins";
}

const TEN_WINS_TARGET: u64 = 10;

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
