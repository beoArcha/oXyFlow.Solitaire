//! Tests of the command-line parser.

use oxysol_tui::i18n::{self, Locale};

use super::*;

fn to_args(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn test_no_arguments() {
    let parsed = parse(Vec::<String>::new()).unwrap();
    assert_eq!(
        parsed,
        Cli {
            show_version: false,
            show_help: false,
            ascii: false,
            new_window: false,
            colors: None,
            game: None,
            seed: None,
            lang: None,
            full_screen: None,
            priority: None,
            #[cfg(feature = "dev-bridge")]
            dev_bridge: false,
            #[cfg(feature = "dev-bridge")]
            dev_log: None,
            #[cfg(feature = "dev-bridge")]
            dev_script: None,
            #[cfg(feature = "dev-bridge")]
            dev_out: None,
            #[cfg(feature = "dev-bridge")]
            dev_viewport: None,
            #[cfg(feature = "dev-bridge")]
            dev_strict: false,
        }
    );
}

#[test]
fn test_dev_bridge_flag_follows_feature() {
    let result = parse(to_args(&["--dev-bridge"]));
    #[cfg(feature = "dev-bridge")]
    assert!(result.unwrap().dev_bridge);
    #[cfg(not(feature = "dev-bridge"))]
    assert_eq!(
        result.unwrap_err(),
        CliError::UnknownArgument("--dev-bridge".to_owned())
    );
}

#[test]
fn test_dev_log_flag_follows_feature_and_requires_dev_bridge() {
    let with_bridge = parse(to_args(&["--dev-bridge", "--dev-log", "bridge.jsonl"]));
    #[cfg(feature = "dev-bridge")]
    assert_eq!(
        with_bridge.unwrap().dev_log,
        Some(PathBuf::from("bridge.jsonl"))
    );
    #[cfg(not(feature = "dev-bridge"))]
    assert_eq!(
        with_bridge.unwrap_err(),
        CliError::UnknownArgument("--dev-bridge".to_owned())
    );

    let log_only = parse(to_args(&["--dev-log", "bridge.jsonl"]));
    #[cfg(feature = "dev-bridge")]
    assert_eq!(
        log_only.unwrap_err(),
        CliError::Requires {
            flag: "--dev-log",
            required: "--dev-bridge",
        }
    );
    #[cfg(not(feature = "dev-bridge"))]
    assert_eq!(
        log_only.unwrap_err(),
        CliError::UnknownArgument("--dev-log".to_owned())
    );
}

#[test]
fn test_version_flag_long_and_short() {
    for flag in ["--version", "-V"] {
        let parsed = parse(to_args(&[flag])).unwrap();
        assert!(parsed.show_version, "{flag}");
    }
    assert!(!parse(to_args(&["--help"])).unwrap().show_version);
}

#[test]
fn test_error_detail_uses_the_current_locale() {
    i18n::set_locale(Locale::PlPl);
    assert_eq!(
        CliError::UnknownArgument("--bogus".to_owned()).localized(),
        "nieznany argument: --bogus"
    );
    assert_eq!(
        CliError::MissingValue("--seed").localized(),
        "brak wartości flagi `--seed`"
    );
    assert_eq!(
        CliError::InvalidValue {
            flag: "--seed",
            value: "abc".to_owned()
        }
        .localized(),
        "nieprawidłowa wartość `abc` flagi `--seed`"
    );
    assert_eq!(
        format!("{}", CliError::UnknownArgument("--bogus".to_owned())),
        "nieznany argument: --bogus"
    );
    i18n::set_locale(Locale::EnUs);
    assert_eq!(
        CliError::UnknownArgument("--bogus".to_owned()).localized(),
        "unknown argument: --bogus"
    );
}

#[test]
fn test_help_flag() {
    for flag in ["--help", "-h"] {
        let parsed = parse(to_args(&[flag])).unwrap();
        assert!(parsed.show_help, "{flag}");
    }
}

#[test]
fn test_ascii_flag() {
    let parsed = parse(to_args(&["--ascii"])).unwrap();
    assert!(parsed.ascii);
}

#[test]
fn test_new_window_flag_long_and_short_keep_the_other_flags() {
    for flag in ["--new-window", "-n"] {
        let parsed = parse(to_args(&[
            "--ascii", flag, "--seed", "5", "--colors", "256",
        ]))
        .unwrap();
        assert!(parsed.new_window);
        assert!(parsed.ascii);
        assert_eq!(parsed.seed, Some(5));
        assert_eq!(parsed.colors, Some(ColorArg::Ansi256));
    }
    assert!(!parse(to_args(&["--ascii"])).unwrap().new_window);
}

#[test]
fn test_full_screen_flags_force_the_setting_and_the_last_one_wins() {
    for flag in ["--fullscreen", "-f", "-fs"] {
        assert_eq!(
            parse(to_args(&[flag])).unwrap().full_screen,
            Some(true),
            "{flag}"
        );
    }
    assert_eq!(
        parse(to_args(&["--no-fullscreen"])).unwrap().full_screen,
        Some(false)
    );
    let last = parse(to_args(&["--fullscreen", "--seed", "3", "--no-fullscreen"])).unwrap();
    assert_eq!(last.full_screen, Some(false));
    assert_eq!(last.seed, Some(3));
    let last_short = parse(to_args(&["-fs", "--seed", "3", "--no-fullscreen"])).unwrap();
    assert_eq!(last_short.full_screen, Some(false));
    let short_wins = parse(to_args(&["--no-fullscreen", "-fs"])).unwrap();
    assert_eq!(short_wins.full_screen, Some(true));
    let f_wins = parse(to_args(&["--no-fullscreen", "-f"])).unwrap();
    assert_eq!(f_wins.full_screen, Some(true));
    let f_loses = parse(to_args(&["-f", "--seed", "3", "--no-fullscreen"])).unwrap();
    assert_eq!(f_loses.full_screen, Some(false));
    let long_wins = parse(to_args(&["--no-fullscreen", "--fullscreen"])).unwrap();
    assert_eq!(long_wins.full_screen, Some(true));
    assert_eq!(parse(to_args(&["--ascii"])).unwrap().full_screen, None);
}

#[test]
fn test_combined_short_and_long_flags_in_any_order() {
    let first = parse(to_args(&["-n", "-fs"])).unwrap();
    assert!(first.new_window);
    assert_eq!(first.full_screen, Some(true));

    let second = parse(to_args(&["-fs", "-n", "--seed", "5"])).unwrap();
    assert!(second.new_window);
    assert_eq!(second.full_screen, Some(true));
    assert_eq!(second.seed, Some(5));

    let third = parse(to_args(&["-n", "-h"])).unwrap();
    assert!(third.new_window);
    assert!(third.show_help);
}

#[test]
fn test_colors_flag_all_three_values() {
    let parsed16 = parse(to_args(&["--colors", "16"])).unwrap();
    assert_eq!(parsed16.colors, Some(ColorArg::Ansi16));

    let parsed256 = parse(to_args(&["--colors", "256"])).unwrap();
    assert_eq!(parsed256.colors, Some(ColorArg::Ansi256));

    let parsed_tc = parse(to_args(&["--colors", "truecolor"])).unwrap();
    assert_eq!(parsed_tc.colors, Some(ColorArg::TrueColor));
}

#[test]
fn test_colors_without_value() {
    let err = parse(to_args(&["--colors"])).unwrap_err();
    assert_eq!(err, CliError::MissingValue("--colors"));
}

#[test]
fn test_colors_invalid_value() {
    let err = parse(to_args(&["--colors", "8"])).unwrap_err();
    assert_eq!(
        err,
        CliError::InvalidValue {
            flag: "--colors",
            value: "8".to_string(),
        }
    );
}

#[test]
fn test_seed_42() {
    let parsed = parse(to_args(&["--seed", "42"])).unwrap();
    assert_eq!(parsed.seed, Some(42));
}

#[test]
fn test_seed_u64_max() {
    let parsed = parse(to_args(&["--seed", "18446744073709551615"])).unwrap();
    assert_eq!(parsed.seed, Some(18446744073709551615));
}

#[test]
fn test_seed_negative_one() {
    let err = parse(to_args(&["--seed", "-1"])).unwrap_err();
    assert_eq!(
        err,
        CliError::InvalidValue {
            flag: "--seed",
            value: "-1".to_string(),
        }
    );
}

#[test]
fn test_seed_abc() {
    let err = parse(to_args(&["--seed", "abc"])).unwrap_err();
    assert_eq!(
        err,
        CliError::InvalidValue {
            flag: "--seed",
            value: "abc".to_string(),
        }
    );
}

#[test]
fn test_seed_without_value() {
    let err = parse(to_args(&["--seed"])).unwrap_err();
    assert_eq!(err, CliError::MissingValue("--seed"));
}

#[test]
fn test_priority_flag_takes_each_level_and_keeps_the_other_flags() {
    for level in ProcessPriority::ALL {
        let parsed = parse(to_args(&["--priority", level.flag_name(), "--seed", "9"])).unwrap();
        assert_eq!(parsed.priority, Some(level));
        assert_eq!(parsed.seed, Some(9));
    }
    assert_eq!(parse(to_args(&["--ascii"])).unwrap().priority, None);
}

#[test]
fn test_priority_flag_the_last_one_wins() {
    let parsed = parse(to_args(&["--priority", "low", "--priority", "highest"])).unwrap();
    assert_eq!(parsed.priority, Some(ProcessPriority::Highest));
}

#[test]
fn test_priority_flag_rejects_real_time_and_other_words() {
    for bad in ["realtime", "Normal", "7", ""] {
        let err = parse(to_args(&["--priority", bad])).unwrap_err();
        assert_eq!(
            err,
            CliError::InvalidValue {
                flag: "--priority",
                value: bad.to_string(),
            }
        );
    }
    assert_eq!(
        parse(to_args(&["--priority"])).unwrap_err(),
        CliError::MissingValue("--priority")
    );
}

#[test]
fn test_game_accepts_every_canonical_id_the_aliases_and_the_last_one_wins() {
    for variant in Variant::ALL {
        let id = variant.spec().name;
        assert_eq!(
            parse(to_args(&["--game", id])).unwrap().game,
            Some(variant),
            "{id}"
        );
    }
    assert_eq!(
        parse(to_args(&["--game", "klondike"])).unwrap().game,
        Some(Variant::Klondike(oxysol_core::DrawCount::One))
    );
    assert_eq!(
        parse(to_args(&["--game", "KLONDIKE_ONE"])).unwrap().game,
        Some(Variant::Klondike(oxysol_core::DrawCount::One))
    );
    assert_eq!(
        parse(to_args(&["--game", "klondike_one", "--game", "golf"]))
            .unwrap()
            .game,
        Some(Variant::Golf)
    );
    assert_eq!(
        parse(to_args(&["--game"])).unwrap_err(),
        CliError::MissingValue("--game")
    );
}

#[test]
fn test_unknown_game_lists_the_canonical_ids_on_their_own_line() {
    i18n::set_locale(Locale::EnUs);
    let err = parse(to_args(&["--game", "no_such_game"])).unwrap_err();
    assert_eq!(err, CliError::UnknownGame("no_such_game".to_owned()));
    let text = err.localized();
    let (message, list) = text
        .split_once('\n')
        .expect("the id list is on its own line");
    assert!(message.contains("no_such_game"), "{message}");
    assert_eq!(
        list,
        Variant::ALL
            .iter()
            .map(|variant| variant.spec().name)
            .collect::<Vec<_>>()
            .join(", ")
    );
}

#[test]
fn test_lang_accepts_offered_ids_short_tags_and_the_last_one_wins() {
    for (tag, expected) in [
        ("en-US", Locale::EnUs),
        ("pl-PL", Locale::PlPl),
        ("PL-pl", Locale::PlPl),
        ("pl", Locale::PlPl),
        ("de_AT.UTF-8", Locale::DeDe),
        ("pt", Locale::PtBr),
        ("pt-PT", Locale::PtBr),
        ("uk", Locale::UkUa),
    ] {
        assert_eq!(
            parse(to_args(&["--lang", tag])).unwrap().lang,
            Some(expected),
            "{tag}"
        );
    }
    assert_eq!(
        parse(to_args(&["--lang", "pl-PL", "--lang", "de"]))
            .unwrap()
            .lang,
        Some(Locale::DeDe)
    );
    assert_eq!(
        parse(to_args(&["--lang"])).unwrap_err(),
        CliError::MissingValue("--lang")
    );
}

#[test]
fn test_unknown_and_incomplete_lang_fails_with_the_offered_ids_on_their_own_line() {
    i18n::set_locale(Locale::EnUs);
    for bad in ["xx", "ja", "ja-JP", "zh", "zh-CN", "zh-TW", ""] {
        let err = parse(to_args(&["--lang", bad])).unwrap_err();
        assert_eq!(err, CliError::UnknownLanguage(bad.to_owned()), "{bad}");
        let text = err.localized();
        let (message, list) = text
            .split_once('\n')
            .expect("the id list is on its own line");
        assert!(message.contains(bad), "{message}");
        assert_eq!(
            list,
            Locale::offered()
                .iter()
                .map(|locale| locale.id())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}

#[test]
fn test_requested_locale_is_the_last_valid_lang_on_the_line() {
    assert_eq!(
        requested_locale(&to_args(&["--bogus", "--lang", "pl"])),
        Some(Locale::PlPl)
    );
    assert_eq!(
        requested_locale(&to_args(&["--lang", "pl", "--lang", "de", "--bogus"])),
        Some(Locale::DeDe)
    );
    assert_eq!(
        requested_locale(&to_args(&["--lang", "de", "--lang", "xx"])),
        Some(Locale::DeDe)
    );
    assert_eq!(
        requested_locale(&to_args(&["--lang", "de", "--lang"])),
        Some(Locale::DeDe)
    );
    assert_eq!(requested_locale(&to_args(&["--lang"])), None);
    assert_eq!(requested_locale(&to_args(&["--lang", "xx"])), None);
}

#[test]
fn test_unknown_argument() {
    let err = parse(to_args(&["--unknown"])).unwrap_err();
    assert_eq!(err, CliError::UnknownArgument("--unknown".to_string()));
}

#[test]
#[cfg(not(feature = "dev-bridge"))]
fn script_flags_are_unknown_arguments_without_the_feature() {
    for flag in [
        "--dev-script",
        "--dev-out",
        "--dev-viewport",
        "--dev-strict",
    ] {
        assert_eq!(
            parse(to_args(&[flag])).unwrap_err(),
            CliError::UnknownArgument(flag.to_owned()),
            "{flag}"
        );
    }
}
