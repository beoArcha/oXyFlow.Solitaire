use std::collections::{BTreeSet, HashSet};

use crate::game::{GameFamily, Variant};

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
    assert!(check(&counters_with(&[(keys::WINS_AFTER_RESTART, 3)]), &earned).is_empty());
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
        counter: "made_up_counter",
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
            &counters_with(&[("made_up_counter", 2)]),
            &empty_earned()
        )
        .is_empty()
    );
    assert_eq!(
        check_in(
            &extended,
            &counters_with(&[("made_up_counter", 3)]),
            &empty_earned()
        ),
        vec!["streak_three"]
    );
    let earned = BTreeSet::from(["streak_three"]);
    assert!(
        check_in(
            &extended,
            &counters_with(&[("made_up_counter", 4)]),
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
fn registry_has_twenty_four_with_unique_ids_and_valid_icons() {
    assert_eq!(REGISTRY.len(), 24);
    let unique: HashSet<&str> = REGISTRY.iter().map(AchievementEntry::id).collect();
    assert_eq!(unique.len(), REGISTRY.len());
    let unicode_icons: HashSet<&str> = REGISTRY.iter().map(|entry| entry.icon.unicode).collect();
    assert_eq!(unicode_icons.len(), REGISTRY.len());
    let ascii_icons: HashSet<&str> = REGISTRY.iter().map(|entry| entry.icon.ascii).collect();
    assert_eq!(ascii_icons.len(), REGISTRY.len());

    let expected = [
        (ids::FIRST_GAME, "☺", ":)"),
        (ids::FIRST_WIN, "☼", "*"),
        (ids::FIRST_RESTART, "◊", "<>"),
        (ids::WIN_AFTER_RESTART, "‼", "!!"),
        (ids::TEN_WINS, "∞", "10"),
        (ids::KLONDIKE_FAMILY_WON, "▲", "K1"),
        (ids::SPIDER_FAMILY_WON, "●", "S1"),
        (ids::FREE_CELL_FAMILY_WON, "■", "FC"),
        (ids::PYRAMID_FAMILY_WON, "▄", "P1"),
        (ids::YUKON_FAMILY_WON, "▼", "Y1"),
        (ids::SCORPION_FAMILY_WON, "◙", "C1"),
        (ids::GOLF_FAMILY_WON, "○", "G1"),
        (ids::TRI_PEAKS_FAMILY_WON, "◦", "T1"),
        (ids::CANFIELD_FAMILY_WON, "▪", "CF"),
        (ids::BELLE_LUCIE_FAMILY_WON, "▬", "BL"),
        (ids::MONTE_CARLO_FAMILY_WON, "▫", "MC"),
        (ids::EVERY_VARIANT_STARTED, "□", "[]"),
        (ids::WIN_STREAK_3, "►", "3>"),
        (ids::WIN_STREAK_5, "»", "5>"),
        (ids::WIN_STREAK_10, "›", ">>"),
        (ids::FIFTY_WINS, "♪", "50"),
        (ids::HUNDRED_WINS, "♫", "1H"),
        (ids::FIVE_HUNDRED_WINS, "‰", "5H"),
        (ids::WIN_WITHOUT_HELP, "§", "0H"),
    ];
    for (id, unicode, ascii) in expected {
        let entry = find(id);
        assert!(entry.is_some(), "missing registry entry {id}");
        if let Some(entry) = entry {
            assert_eq!(entry.icon, AchievementIcon { unicode, ascii });
            assert_eq!(entry.icon.unicode.chars().count(), 1);
            assert!(
                !['♠', '♣', '♥', '♦'].contains(&entry.icon.unicode.chars().next().unwrap_or(' '))
            );
            assert!(
                !entry.icon.ascii.is_empty()
                    && entry.icon.ascii.chars().count() <= 2
                    && entry.icon.ascii.bytes().all(|byte| byte.is_ascii_graphic())
            );
        }
    }
    assert!(find("unknown_achievement").is_none());
}

#[test]
fn achievement_ids_are_pinned_as_saved_literals() {
    let actual: Vec<&str> = REGISTRY.iter().map(AchievementEntry::id).collect();
    let expected = [
        "first_game",
        "first_win",
        "first_restart",
        "win_after_restart",
        "ten_wins",
        "klondike_family_won",
        "spider_family_won",
        "free_cell_family_won",
        "pyramid_family_won",
        "yukon_family_won",
        "scorpion_family_won",
        "golf_family_won",
        "tri_peaks_family_won",
        "canfield_family_won",
        "belle_lucie_family_won",
        "monte_carlo_family_won",
        "every_variant_started",
        "win_streak_3",
        "win_streak_5",
        "win_streak_10",
        "fifty_wins",
        "hundred_wins",
        "five_hundred_wins",
        "win_without_help",
    ];
    assert_eq!(actual, expected);
}

fn variants_of(family: GameFamily) -> Vec<Variant> {
    Variant::ALL
        .into_iter()
        .filter(|variant| variant.family() == family)
        .collect()
}

fn counters_setting(keys_and_values: &[(String, u64)]) -> Counters {
    let mut counters = Counters::new();
    for (key, value) in keys_and_values {
        counters.set(key.clone(), *value);
    }
    counters
}

fn won_counters(variants: &[Variant]) -> Counters {
    counters_setting(
        &variants
            .iter()
            .map(|variant| (won_key(*variant), 1))
            .collect::<Vec<_>>(),
    )
}

fn started_counters(variants: &[Variant]) -> Counters {
    counters_setting(
        &variants
            .iter()
            .map(|variant| (started_key(*variant), 1))
            .collect::<Vec<_>>(),
    )
}

fn family_id(family: GameFamily) -> &'static str {
    match family {
        GameFamily::Klondike => ids::KLONDIKE_FAMILY_WON,
        GameFamily::Spider => ids::SPIDER_FAMILY_WON,
        GameFamily::FreeCell => ids::FREE_CELL_FAMILY_WON,
        GameFamily::Pyramid => ids::PYRAMID_FAMILY_WON,
        GameFamily::Yukon => ids::YUKON_FAMILY_WON,
        GameFamily::Scorpion => ids::SCORPION_FAMILY_WON,
        GameFamily::Golf => ids::GOLF_FAMILY_WON,
        GameFamily::TriPeaks => ids::TRI_PEAKS_FAMILY_WON,
        GameFamily::Canfield => ids::CANFIELD_FAMILY_WON,
        GameFamily::BelleLucie => ids::BELLE_LUCIE_FAMILY_WON,
        GameFamily::MonteCarlo => ids::MONTE_CARLO_FAMILY_WON,
    }
}

#[test]
fn every_family_needs_every_variant_won() {
    for family in GameFamily::ALL {
        let variants = variants_of(family);
        let id = family_id(family);
        let almost = won_counters(&variants[..variants.len() - 1]);
        assert!(
            !check(&almost, &empty_earned()).contains(&id),
            "{family:?} earned with one variant missing"
        );
        let complete = won_counters(&variants);
        assert!(
            check(&complete, &empty_earned()).contains(&id),
            "{family:?} not earned with every variant won"
        );
    }
}

#[test]
fn every_variant_started_needs_every_variant() {
    let almost = started_counters(&Variant::ALL[..Variant::ALL.len() - 1]);
    assert!(!check(&almost, &empty_earned()).contains(&ids::EVERY_VARIANT_STARTED));
    let complete = started_counters(&Variant::ALL);
    assert!(check(&complete, &empty_earned()).contains(&ids::EVERY_VARIANT_STARTED));
}

#[test]
fn an_earned_family_stays_earned_when_a_variant_is_added() {
    let variants = variants_of(GameFamily::Klondike);
    let earned = BTreeSet::from([ids::KLONDIKE_FAMILY_WON.to_owned()]);
    let now_incomplete = won_counters(&variants[..variants.len() - 1]);
    let newly = check(&now_incomplete, &earned);
    assert!(!newly.contains(&ids::KLONDIKE_FAMILY_WON));
    assert!(earned.contains(ids::KLONDIKE_FAMILY_WON));
    let complete_again = won_counters(&variants);
    assert!(
        !check(&complete_again, &earned).contains(&ids::KLONDIKE_FAMILY_WON),
        "an earned family achievement must not be earned twice"
    );
}

#[test]
fn win_streak_three_triggers_at_three() {
    assert!(
        !check(
            &counters_with(&[(keys::BEST_WIN_STREAK, 2)]),
            &empty_earned()
        )
        .contains(&ids::WIN_STREAK_3)
    );
    assert!(
        check(
            &counters_with(&[(keys::BEST_WIN_STREAK, 3)]),
            &empty_earned()
        )
        .contains(&ids::WIN_STREAK_3)
    );
}

#[test]
fn win_streak_five_triggers_at_five() {
    assert!(
        !check(
            &counters_with(&[(keys::BEST_WIN_STREAK, 4)]),
            &empty_earned()
        )
        .contains(&ids::WIN_STREAK_5)
    );
    assert!(
        check(
            &counters_with(&[(keys::BEST_WIN_STREAK, 5)]),
            &empty_earned()
        )
        .contains(&ids::WIN_STREAK_5)
    );
}

#[test]
fn win_streak_ten_triggers_at_ten() {
    assert!(
        !check(
            &counters_with(&[(keys::BEST_WIN_STREAK, 9)]),
            &empty_earned()
        )
        .contains(&ids::WIN_STREAK_10)
    );
    assert!(
        check(
            &counters_with(&[(keys::BEST_WIN_STREAK, 10)]),
            &empty_earned()
        )
        .contains(&ids::WIN_STREAK_10)
    );
}

#[test]
fn fifty_wins_triggers_at_fifty() {
    assert!(
        !check(&counters_with(&[(keys::WINS, 49)]), &empty_earned()).contains(&ids::FIFTY_WINS)
    );
    assert!(check(&counters_with(&[(keys::WINS, 50)]), &empty_earned()).contains(&ids::FIFTY_WINS));
}

#[test]
fn hundred_wins_triggers_at_a_hundred() {
    assert!(
        !check(&counters_with(&[(keys::WINS, 99)]), &empty_earned()).contains(&ids::HUNDRED_WINS)
    );
    assert!(
        check(&counters_with(&[(keys::WINS, 100)]), &empty_earned()).contains(&ids::HUNDRED_WINS)
    );
}

#[test]
fn five_hundred_wins_triggers_at_five_hundred() {
    assert!(
        !check(&counters_with(&[(keys::WINS, 499)]), &empty_earned())
            .contains(&ids::FIVE_HUNDRED_WINS)
    );
    assert!(
        check(&counters_with(&[(keys::WINS, 500)]), &empty_earned())
            .contains(&ids::FIVE_HUNDRED_WINS)
    );
}

#[test]
fn win_without_help_triggers_at_one() {
    assert!(
        !check(
            &counters_with(&[(keys::WINS_WITHOUT_HELP, 0)]),
            &empty_earned()
        )
        .contains(&ids::WIN_WITHOUT_HELP)
    );
    assert!(
        check(
            &counters_with(&[(keys::WINS_WITHOUT_HELP, 1)]),
            &empty_earned()
        )
        .contains(&ids::WIN_WITHOUT_HELP)
    );
}

#[test]
fn every_variant_has_a_unique_stable_snake_case_name_and_keys() {
    let mut seen = HashSet::new();
    for variant in Variant::DEFINED {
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
    assert_eq!(seen.len(), Variant::DEFINED.len());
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
