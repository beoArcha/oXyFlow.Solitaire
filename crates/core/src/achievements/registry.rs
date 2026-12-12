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

const fn at_least(id: &'static str, counter: &'static str, at_least: u64) -> Threshold {
    Threshold {
        id,
        counter,
        at_least,
    }
}

const fn family_won(id: &'static str, family: GameFamily) -> EveryVariant {
    EveryVariant {
        id,
        family: Some(family),
        key: won_key,
    }
}

const fn icon(unicode: &'static str, ascii: &'static str) -> AchievementIcon {
    AchievementIcon { unicode, ascii }
}

const FIRST_GAME_RULE: Threshold = at_least(ids::FIRST_GAME, keys::GAMES_STARTED, 1);
const FIRST_WIN_RULE: Threshold = at_least(ids::FIRST_WIN, keys::WINS, 1);
const FIRST_RESTART_RULE: Threshold = at_least(ids::FIRST_RESTART, keys::RESTARTS, 1);
const WIN_AFTER_RESTART_RULE: Threshold =
    at_least(ids::WIN_AFTER_RESTART, keys::WINS_AFTER_RESTART, 1);
const TEN_WINS_RULE: Threshold = at_least(ids::TEN_WINS, keys::WINS, TEN_WINS_TARGET);
const KLONDIKE_FAMILY_RULE: EveryVariant =
    family_won(ids::KLONDIKE_FAMILY_WON, GameFamily::Klondike);
const SPIDER_FAMILY_RULE: EveryVariant = family_won(ids::SPIDER_FAMILY_WON, GameFamily::Spider);
const FREE_CELL_FAMILY_RULE: EveryVariant =
    family_won(ids::FREE_CELL_FAMILY_WON, GameFamily::FreeCell);
const PYRAMID_FAMILY_RULE: EveryVariant = family_won(ids::PYRAMID_FAMILY_WON, GameFamily::Pyramid);
const YUKON_FAMILY_RULE: EveryVariant = family_won(ids::YUKON_FAMILY_WON, GameFamily::Yukon);
const SCORPION_FAMILY_RULE: EveryVariant =
    family_won(ids::SCORPION_FAMILY_WON, GameFamily::Scorpion);
const GOLF_FAMILY_RULE: EveryVariant = family_won(ids::GOLF_FAMILY_WON, GameFamily::Golf);
const TRI_PEAKS_FAMILY_RULE: EveryVariant =
    family_won(ids::TRI_PEAKS_FAMILY_WON, GameFamily::TriPeaks);

const EVERY_VARIANT_STARTED_RULE: EveryVariant = EveryVariant {
    id: ids::EVERY_VARIANT_STARTED,
    family: None,
    key: started_key,
};

const WIN_STREAK_3_RULE: Threshold = at_least(
    ids::WIN_STREAK_3,
    keys::BEST_WIN_STREAK,
    WIN_STREAK_3_TARGET,
);
const WIN_STREAK_5_RULE: Threshold = at_least(
    ids::WIN_STREAK_5,
    keys::BEST_WIN_STREAK,
    WIN_STREAK_5_TARGET,
);
const WIN_STREAK_10_RULE: Threshold = at_least(
    ids::WIN_STREAK_10,
    keys::BEST_WIN_STREAK,
    WIN_STREAK_10_TARGET,
);
const FIFTY_WINS_RULE: Threshold = at_least(ids::FIFTY_WINS, keys::WINS, FIFTY_WINS_TARGET);
const HUNDRED_WINS_RULE: Threshold = at_least(ids::HUNDRED_WINS, keys::WINS, HUNDRED_WINS_TARGET);
const FIVE_HUNDRED_WINS_RULE: Threshold =
    at_least(ids::FIVE_HUNDRED_WINS, keys::WINS, FIVE_HUNDRED_WINS_TARGET);
const WIN_WITHOUT_HELP_RULE: Threshold =
    at_least(ids::WIN_WITHOUT_HELP, keys::WINS_WITHOUT_HELP, 1);

/// Ordered list of all achievements known to this build.
pub const REGISTRY: &[AchievementEntry] = &[
    AchievementEntry {
        rule: &FIRST_GAME_RULE,
        icon: icon("☺", ":)"),
    },
    AchievementEntry {
        rule: &FIRST_WIN_RULE,
        icon: icon("☼", "*"),
    },
    AchievementEntry {
        rule: &FIRST_RESTART_RULE,
        icon: icon("◊", "<>"),
    },
    AchievementEntry {
        rule: &WIN_AFTER_RESTART_RULE,
        icon: icon("‼", "!!"),
    },
    AchievementEntry {
        rule: &TEN_WINS_RULE,
        icon: icon("∞", "10"),
    },
    AchievementEntry {
        rule: &KLONDIKE_FAMILY_RULE,
        icon: icon("▲", "K1"),
    },
    AchievementEntry {
        rule: &SPIDER_FAMILY_RULE,
        icon: icon("●", "S1"),
    },
    AchievementEntry {
        rule: &FREE_CELL_FAMILY_RULE,
        icon: icon("■", "FC"),
    },
    AchievementEntry {
        rule: &PYRAMID_FAMILY_RULE,
        icon: icon("▄", "P1"),
    },
    AchievementEntry {
        rule: &YUKON_FAMILY_RULE,
        icon: icon("▼", "Y1"),
    },
    AchievementEntry {
        rule: &SCORPION_FAMILY_RULE,
        icon: icon("◙", "C1"),
    },
    AchievementEntry {
        rule: &GOLF_FAMILY_RULE,
        icon: icon("○", "G1"),
    },
    AchievementEntry {
        rule: &TRI_PEAKS_FAMILY_RULE,
        icon: icon("◦", "T1"),
    },
    AchievementEntry {
        rule: &EVERY_VARIANT_STARTED_RULE,
        icon: icon("□", "[]"),
    },
    AchievementEntry {
        rule: &WIN_STREAK_3_RULE,
        icon: icon("►", "3>"),
    },
    AchievementEntry {
        rule: &WIN_STREAK_5_RULE,
        icon: icon("»", "5>"),
    },
    AchievementEntry {
        rule: &WIN_STREAK_10_RULE,
        icon: icon("›", ">>"),
    },
    AchievementEntry {
        rule: &FIFTY_WINS_RULE,
        icon: icon("♪", "50"),
    },
    AchievementEntry {
        rule: &HUNDRED_WINS_RULE,
        icon: icon("♫", "1H"),
    },
    AchievementEntry {
        rule: &FIVE_HUNDRED_WINS_RULE,
        icon: icon("‰", "5H"),
    },
    AchievementEntry {
        rule: &WIN_WITHOUT_HELP_RULE,
        icon: icon("§", "0H"),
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
