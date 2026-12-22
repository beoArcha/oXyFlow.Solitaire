//! Tests for the generated site pages, their escaping and their summary entries.

use oxysol_tui::action::HelpGroup;
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::i18n::{self, Locale};
use oxysol_tui::input::KeySpec;
use oxysol_tui::widgets::overlay::SiteKeyRow;

use super::{SITE_SRC, controls, markdown, render, summary};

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
fn every_offered_language_has_a_controls_page() {
    let src = workspace_src();
    let files = render(&src).expect("site pages render");
    let pages = files
        .iter()
        .filter(|file| file.target.ends_with("controls.md"))
        .count();
    assert_eq!(pages, Locale::offered().len());
    assert!(files.iter().any(|file| file.target == "controls.md"));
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
    let page = controls::body("Switcher", "Title", &rows);
    assert!(page.contains("- **Up / k** — Move up (Game)"), "{page}");
    assert!(
        page.contains("- **k** — Other action (Choose a game)"),
        "{page}"
    );
    assert!(page.contains("- **Left** — Move left\n"), "{page}");
}

#[test]
fn summary_update_is_idempotent_and_adds_missing_parts() {
    let existing = "# Summary\n\n---\n\n# English\n\n- [Introduction](en/index.md)\n- [Features](features.md)\n";
    let languages = vec![
        summary::Language {
            name: "English".to_owned(),
            features: "features.md".to_owned(),
            pages: vec![summary::Page {
                title: "A * B?".to_owned(),
                target: "controls.md".to_owned(),
            }],
        },
        summary::Language {
            name: "Čeština".to_owned(),
            features: "cs/features.md".to_owned(),
            pages: vec![summary::Page {
                title: "Ovládání".to_owned(),
                target: "cs/controls.md".to_owned(),
            }],
        },
    ];
    let once = summary::update(existing, &languages);
    assert!(once.contains("- [Features](features.md)\n- [A \\* B?](controls.md)"));
    assert!(once.contains("---\n\n# Čeština\n\n- [Ovládání](cs/controls.md)"));
    assert_eq!(summary::update(&once, &languages), once);
}
