use std::collections::{BTreeSet, HashSet};

use crate::game::Variant;

use super::*;

fn counters_with(pairs: &[(&str, u64)]) -> Counters {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), *value))
        .collect()
}

fn empty_earned() -> BTreeSet<String> {
    BTreeSet::new()
}

#[test]
fn first_game_triggers_at_one_started_game() {
    assert!(check(&Counters::new(), &empty_earned()).is_empty());
    assert_eq!(
        check(&counters_with(&[(keys::GAMES_STARTED, 1)]), &empty_earned()),
        vec![ids::FIRST_GAME]
    );
    let earned = BTreeSet::from([ids::FIRST_GAME.to_owned()]);
    assert!(check(&counters_with(&[(keys::GAMES_STARTED, 5)]), &earned).is_empty());
}

#[test]
fn first_win_triggers_at_one_win() {
    assert!(check(&counters_with(&[(keys::WINS, 0)]), &empty_earned()).is_empty());
    assert_eq!(
        check(&counters_with(&[(keys::WINS, 1)]), &empty_earned()),
        vec![ids::FIRST_WIN]
    );
    let earned = BTreeSet::from([ids::FIRST_WIN.to_owned()]);
    assert!(check(&counters_with(&[(keys::WINS, 9)]), &earned).is_empty());
}

#[test]
fn first_restart_triggers_at_one_restart() {
    assert!(check(&counters_with(&[(keys::RESTARTS, 0)]), &empty_earned()).is_empty());
    assert_eq!(
        check(&counters_with(&[(keys::RESTARTS, 1)]), &empty_earned()),
        vec![ids::FIRST_RESTART]
    );
    let earned = BTreeSet::from([ids::FIRST_RESTART.to_owned()]);
    assert!(check(&counters_with(&[(keys::RESTARTS, 4)]), &earned).is_empty());
}

#[test]
fn win_after_restart_triggers_at_one_win_after_restart() {
    assert!(
        check(
            &counters_with(&[(keys::WINS_AFTER_RESTART, 0)]),
            &empty_earned()
        )
        .is_empty()
    );
    assert_eq!(
        check(
            &counters_with(&[(keys::WINS_AFTER_RESTART, 1)]),
            &empty_earned()
        ),
        vec![ids::WIN_AFTER_RESTART]
    );
    let earned = BTreeSet::from([ids::WIN_AFTER_RESTART.to_owned()]);
    assert!(
        check(
            &counters_with(&[(keys::WINS_AFTER_RESTART, 3)]),
            &earned
        )
        .is_empty()
    );
}

#[test]
fn ten_wins_triggers_at_ten_wins_and_not_at_nine() {
    assert_eq!(
        check(&counters_with(&[(keys::WINS, 9)]), &empty_earned()),
        vec![ids::FIRST_WIN]
    );
    assert_eq!(
        check(&counters_with(&[(keys::WINS, 10)]), &empty_earned()),
        vec![ids::FIRST_WIN, ids::TEN_WINS]
    );
    let earned = BTreeSet::from([ids::FIRST_WIN.to_owned()]);
    assert_eq!(
        check(&counters_with(&[(keys::WINS, 10)]), &earned),
        vec![ids::TEN_WINS]
    );
    let earned_both = BTreeSet::from([ids::FIRST_WIN.to_owned(), ids::TEN_WINS.to_owned()]);
    assert!(check(&counters_with(&[(keys::WINS, 25)]), &earned_both).is_empty());
}

#[test]
fn adding_a_threshold_to_the_registry_needs_no_change_to_check() {
    const STREAK_THREE: Threshold = Threshold {
        id: "streak_three",
        counter: keys::BEST_WIN_STREAK,
        at_least: 3,
    };
    let mut extended = REGISTRY.to_vec();
    extended.push(AchievementEntry {
        rule: &STREAK_THREE,
        icon: AchievementIcon {
            unicode: "♦",
            ascii: "3",
        },
    });

    assert!(
        check_in(
            &extended,
            &counters_with(&[(keys::BEST_WIN_STREAK, 2)]),
            &empty_earned()
        )
        .is_empty()
    );
    assert_eq!(
        check_in(
            &extended,
            &counters_with(&[(keys::BEST_WIN_STREAK, 3)]),
            &empty_earned()
        ),
        vec!["streak_three"]
    );
    let earned = BTreeSet::from(["streak_three"]);
    assert!(
        check_in(
            &extended,
            &counters_with(&[(keys::BEST_WIN_STREAK, 4)]),
            &earned
        )
        .is_empty()
    );
}

#[test]
fn unknown_counter_keys_and_unknown_earned_ids_are_ignored() {
    let counters = counters_with(&[("from_newer_version", 99), (keys::GAMES_STARTED, 1)]);
    let earned = BTreeSet::from(["future_achievement"]);
    assert_eq!(check(&counters, &earned), vec![ids::FIRST_GAME]);
}

#[test]
fn registry_has_the_first_five_with_unique_ids_and_valid_icons() {
    assert_eq!(REGISTRY.len(), 5);
    let unique: HashSet<&str> = REGISTRY.iter().map(AchievementEntry::id).collect();
    assert_eq!(unique.len(), REGISTRY.len());

    let expected = [
        (ids::FIRST_GAME, "☺", ":)"),
        (ids::FIRST_WIN, "☼", "*"),
        (ids::FIRST_RESTART, "◊", "<>"),
        (ids::WIN_AFTER_RESTART, "‼", "!!"),
        (ids::TEN_WINS, "∞", "10"),
    ];
    for (id, unicode, ascii) in expected {
        let entry = find(id);
        assert!(entry.is_some(), "missing registry entry {id}");
        if let Some(entry) = entry {
            assert_eq!(entry.icon, AchievementIcon { unicode, ascii });
            assert_eq!(entry.icon.unicode.chars().count(), 1);
            assert!(
                !entry.icon.ascii.is_empty()
                    && entry
                        .icon
                        .ascii
                        .bytes()
                        .all(|byte| byte.is_ascii_graphic())
            );
        }
    }
    assert!(find("unknown_achievement").is_none());
}

#[test]
fn every_variant_has_a_unique_stable_snake_case_name_and_keys() {
    let mut seen = HashSet::new();
    for variant in Variant::ALL {
        let name = variant_name(variant);
        assert!(!name.is_empty(), "{variant:?}");
        assert!(
            name.bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'_'),
            "variant name `{name}` must be lowercase ASCII snake_case"
        );
        assert!(seen.insert(name), "duplicate variant name `{name}`");
        assert_eq!(started_key(variant), format!("started.{name}"));
        assert_eq!(won_key(variant), format!("won.{name}"));
    }
    assert_eq!(seen.len(), Variant::ALL.len());
}

#[test]
fn counters_apply_add_one_set_zero_and_keep_max_of() {
    let mut counters = Counters::new();
    let initial = counters.apply_all(&[CounterChange::keep_max_of(
        keys::BEST_WIN_STREAK,
        keys::WIN_STREAK,
    )]);
    assert_eq!(initial.get(keys::BEST_WIN_STREAK), 0);

    let win = [
        CounterChange::add_one(keys::WINS),
        CounterChange::add_one(keys::WIN_STREAK),
        CounterChange::keep_max_of(keys::BEST_WIN_STREAK, keys::WIN_STREAK),
    ];
    let first = counters.apply_all(&win);
    assert_eq!(first.get(keys::WINS), 1);
    assert_eq!(first.get(keys::WIN_STREAK), 1);
    assert_eq!(first.get(keys::BEST_WIN_STREAK), 1);

    let second = counters.apply_all(&win);
    assert_eq!(second.get(keys::WINS), 2);
    assert_eq!(second.get(keys::WIN_STREAK), 2);
    assert_eq!(second.get(keys::BEST_WIN_STREAK), 2);

    let reset = counters.apply_all(&[CounterChange::set_zero(keys::WIN_STREAK)]);
    assert_eq!(reset.len(), 1);
    assert_eq!(reset.get(keys::WIN_STREAK), 0);
    assert_eq!(counters.get(keys::BEST_WIN_STREAK), 2);

    let third = counters.apply_all(&win);
    assert_eq!(third.get(keys::WINS), 3);
    assert_eq!(third.get(keys::WIN_STREAK), 1);
    assert_eq!(third.get(keys::BEST_WIN_STREAK), 2);
}
