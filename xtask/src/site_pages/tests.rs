//! Tests for the generated site pages, their escaping and their summary entries.

use std::collections::BTreeSet;

use oxysol_core::achievements::registry::REGISTRY;
use oxysol_core::{GameFamily, Variant};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::i18n::{self, Locale};
use oxysol_tui::site::HelpGroup;
use oxysol_tui::site::KeySpec;
use oxysol_tui::site::SiteKeyRow;

use super::{SITE_SRC, controls, markdown, render, summary};

/// The counts that the hand-written texts name, each with the word that they use for it.
const GAMES: (usize, &str) = (26, "twenty-six");
const FAMILIES: (usize, &str) = (11, "eleven");
const RULE_OPTIONS: (usize, &str) = (12, "twelve");

const STALE_HINT: &str = "run `cargo xtask-art site-pages` and commit the result";

fn workspace_src() -> std::path::PathBuf {
    let root = crate::check::workspace_root().expect("workspace root");
    root.join(SITE_SRC)
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n")
}

#[test]
fn committed_site_pages_match_generator() {
    let src = workspace_src();
    let files = render(&src).expect("site pages render");
    for file in &files {
        let path = src.join(&file.target);
        let committed = std::fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "`{}` cannot be read ({error}); {STALE_HINT}",
                path.display()
            )
        });
        assert_eq!(
            normalize(&committed),
            normalize(&file.content),
            "`{}` is out of date; {STALE_HINT}",
            path.display()
        );
    }
}

#[test]
fn every_offered_language_has_every_generated_page() {
    let src = workspace_src();
    let files = render(&src).expect("site pages render");
    let targets: BTreeSet<&str> = files.iter().map(|file| file.target.as_str()).collect();
    for locale in Locale::offered() {
        let folder = super::site_folder(&src, locale);
        for relative in ["controls.md", "rules.md"] {
            let target = super::target_for(locale, &folder, relative);
            assert!(targets.contains(target.as_str()), "missing {target}");
        }
        for family in GameFamily::ALL {
            let relative = format!("rules/{}.md", family.key());
            let target = super::target_for(locale, &folder, &relative);
            assert!(targets.contains(target.as_str()), "missing {target}");
        }
    }
    assert!(targets.contains("controls.md"));
    assert!(targets.contains("rules.md"));
}

#[test]
fn generated_pages_have_no_placeholders_or_raw_keys() {
    let src = workspace_src();
    let files = render(&src).expect("site pages render");
    for file in &files {
        if file.target == super::SUMMARY_FILE {
            continue;
        }
        assert!(!file.content.contains('{'), "{} contains {{", file.target);
        assert!(!file.content.contains('}'), "{} contains }}", file.target);
        let text = without_link_targets(&file.content);
        for prefix in ["rules.", "help.", "settings.", "common.", "menu.", "board."] {
            assert!(
                !text.contains(prefix),
                "{} contains raw key prefix `{prefix}`",
                file.target
            );
        }
    }
}

fn without_link_targets(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut chars = content.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == ']' && chars.peek() == Some(&'(') {
            chars.next();
            for skipped in chars.by_ref() {
                if skipped == ')' {
                    break;
                }
            }
            out.push(']');
        } else {
            out.push(ch);
        }
    }
    out
}

#[test]
fn rendering_twice_gives_the_same_files() {
    let src = workspace_src();
    let first = render(&src).expect("site pages render");
    let second = render(&src).expect("site pages render");
    assert_eq!(first, second);
}

#[test]
fn generation_restores_the_locale() {
    let src = workspace_src();
    let saved = i18n::locale();
    i18n::set_locale(Locale::DeDe);
    let _ = render(&src).expect("site pages render");
    assert_eq!(i18n::locale(), Locale::DeDe);
    i18n::set_locale(saved);
}

#[test]
fn markdown_and_html_specials_are_escaped() {
    let input = "+ / - ? ! * | # < & ` _ [x] \\";
    let expected = r"+ / - ? ! \* \| # &lt; &amp; \` \_ \[x\] \\";
    assert_eq!(markdown::escape(input), expected);
}

#[test]
fn generated_controls_page_escapes_its_keys() {
    let src = workspace_src();
    let files = render(&src).expect("site pages render");
    let english = files
        .iter()
        .find(|file| file.target == "controls.md")
        .expect("English controls page");
    assert!(english.content.contains("**+ / -**"));
    assert!(english.content.contains("**Ctrl +/-/0**"));
    assert!(!english.content.contains(r"\+"));
    assert!(!english.content.contains(r"\-"));
}

#[test]
fn conflicting_keys_are_marked_by_spec() {
    let row = |group, title: &str, keys: &str, text: &str, specs, screen: &str| SiteKeyRow {
        group: Some(group),
        title: title.to_owned(),
        keys: keys.to_owned(),
        text: text.to_owned(),
        specs,
        screens: vec![screen.to_owned()],
    };
    let rows = vec![
        row(
            HelpGroup::Navigation,
            "Navigation",
            "Up / k",
            "Move up",
            vec![KeySpec::plain(KeyCode::Up), KeySpec::ch('k')],
            "Game",
        ),
        row(
            HelpGroup::Board,
            "Moves",
            "k",
            "Other action",
            vec![KeySpec::ch('k')],
            "Choose a game",
        ),
        row(
            HelpGroup::Navigation,
            "Navigation",
            "Left",
            "Move left",
            vec![KeySpec::plain(KeyCode::Left)],
            "Game",
        ),
    ];
    let page = controls::body("Title", &rows);
    assert!(page.contains("- **Up / k** — Move up (Game)"), "{page}");
    assert!(
        page.contains("- **k** — Other action (Choose a game)"),
        "{page}"
    );
    assert!(page.contains("- **Left** — Move left\n"), "{page}");
}

#[test]
fn summary_update_is_idempotent_and_adds_missing_parts() {
    let existing = "# Summary\n\n---\n\n# English\n\n- [Features](features.md)\n";
    let languages = vec![
        summary::Language {
            name: "English".to_owned(),
            features: "features.md".to_owned(),
            pages: vec![
                summary::Page {
                    title: "A * B?".to_owned(),
                    target: "controls.md".to_owned(),
                    children: Vec::new(),
                },
                summary::Page {
                    title: "Rules".to_owned(),
                    target: "rules.md".to_owned(),
                    children: vec![summary::Page {
                        title: "Klondike".to_owned(),
                        target: "rules/klondike.md".to_owned(),
                        children: Vec::new(),
                    }],
                },
            ],
        },
        summary::Language {
            name: "Čeština".to_owned(),
            features: "cs/features.md".to_owned(),
            pages: vec![
                summary::Page {
                    title: "Ovládání".to_owned(),
                    target: "cs/controls.md".to_owned(),
                    children: Vec::new(),
                },
                summary::Page {
                    title: "Pravidla".to_owned(),
                    target: "cs/rules.md".to_owned(),
                    children: vec![summary::Page {
                        title: "Klondike".to_owned(),
                        target: "cs/rules/klondike.md".to_owned(),
                        children: Vec::new(),
                    }],
                },
            ],
        },
    ];
    let once = summary::update(existing, &languages);
    assert!(once.contains(
        "- [Features](features.md)\n- [A \\* B?](controls.md)\n- [Rules](rules.md)\n  - [Klondike](rules/klondike.md)"
    ));
    assert!(once.contains(
        "---\n\n# Čeština\n\n- [Ovládání](cs/controls.md)\n- [Pravidla](cs/rules.md)\n  - [Klondike](cs/rules/klondike.md)"
    ));
    assert_eq!(summary::update(&once, &languages), once);
}

#[test]
fn write_file_preserves_crlf_and_skips_line_ending_only_differences() {
    let dir = crate::test_support::TempDir::new("site-pages-crlf");
    let path = dir.path().join("page.md");
    let crlf = "# Title\r\n\r\nBody\r\n";
    std::fs::write(&path, crlf).expect("seed crlf file");

    super::write_file(&path, "# Title\n\nBody\n").expect("skip identical text");
    assert_eq!(std::fs::read_to_string(&path).expect("read"), crlf);

    super::write_file(&path, "# Title\n\nUpdated\n").expect("write updated text");
    assert_eq!(
        std::fs::read_to_string(&path).expect("read"),
        "# Title\r\n\r\nUpdated\r\n"
    );
}

#[test]
fn every_count_in_the_written_texts_is_the_count_of_the_game() {
    let rule_options: usize = oxysol_tui::site::site_rule_pages()
        .iter()
        .map(|page| page.options.len())
        .sum();
    assert_eq!(Variant::ALL.len(), GAMES.0);
    assert_eq!(GameFamily::ALL.len(), FAMILIES.0);
    assert_eq!(rule_options, RULE_OPTIONS.0);

    let (games, options, achievements) = (GAMES.1, RULE_OPTIONS.1, REGISTRY.len());
    let games_in_families = format!("{games} games in {} families", FAMILIES.1);
    let places = [
        ("AGENTS.md", games_in_families.clone()),
        ("README.md", format!("<strong>{games} solitaire games in")),
        ("README.md", format!("**{games_in_families}.**")),
        ("README.md", format!("holds {options} rule options")),
        ("README.md", format!("**achievements.** {achievements} to")),
        ("docs/site/src/features.md", games_in_families),
        (
            "docs/site/src/features.md",
            format!("{options} **rule options**"),
        ),
        (
            "docs/site/src/features.md",
            format!("**{achievements} achievements**"),
        ),
        (
            "docs/site/text/en.json",
            format!("oxysol: {games} free solitaire games"),
        ),
        (
            "docs/site/text/en.json",
            format!("\"tagline\": \"{games} solitaire games"),
        ),
    ];

    let root = crate::check::workspace_root().expect("workspace root");
    for (file, sentence) in places {
        let text = std::fs::read_to_string(root.join(file))
            .unwrap_or_else(|error| panic!("`{file}` cannot be read: {error}"))
            .to_lowercase();
        assert!(
            text.contains(&sentence),
            "`{file}` does not say `{sentence}`"
        );
    }
}
