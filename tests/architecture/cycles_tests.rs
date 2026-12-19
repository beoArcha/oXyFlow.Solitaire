use super::{SourceUnit, file_module, module_edges};
use crate::exceptions::{Exception, exception_errors, parse_exceptions};
use crate::graph::{crate_sccs, full_sccs, single_top, top_level_sccs};
use std::collections::BTreeSet;
use std::path::Path;

fn unit(module: &[&str], text: &str) -> SourceUnit {
    SourceUnit {
        module: module.iter().map(|part| part.to_string()).collect(),
        text: text.to_owned(),
    }
}

fn stub(module: &[&str]) -> SourceUnit {
    unit(module, "")
}

fn names(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| part.to_string()).collect()
}

fn members(parts: &[&str]) -> BTreeSet<String> {
    parts.iter().map(|part| part.to_string()).collect()
}

fn has_edge(edges: &BTreeSet<(Vec<String>, Vec<String>)>, from: &[&str], to: &[&str]) -> bool {
    edges.contains(&(names(from), names(to)))
}

#[test]
fn file_kinds_resolve_to_one_module_path() {
    assert_eq!(file_module(Path::new("screens.rs")), names(&["screens"]));
    assert_eq!(
        file_module(Path::new("screens/mod.rs")),
        names(&["screens"])
    );
    assert_eq!(
        file_module(Path::new("screens/board.rs")),
        names(&["screens", "board"])
    );
    assert_eq!(
        file_module(Path::new("screens/board/mod.rs")),
        names(&["screens", "board"])
    );
    assert_eq!(file_module(Path::new("lib.rs")), names(&[]));
    assert_eq!(file_module(Path::new("main.rs")), names(&[]));
}

#[test]
fn grouped_spaced_aliased_and_glob_paths_count() {
    let units = vec![
        unit(
            &["app"],
            "use crate :: { screens :: { board , settings as renamed } , theme :: * };\n\
             use crate::input::Input;",
        ),
        stub(&["screens", "board"]),
        stub(&["screens", "settings"]),
        stub(&["theme"]),
        stub(&["input"]),
    ];
    let edges = module_edges(&units);
    assert!(
        has_edge(&edges, &["app"], &["screens", "board"]),
        "{edges:?}"
    );
    assert!(
        has_edge(&edges, &["app"], &["screens", "settings"]),
        "{edges:?}"
    );
    assert!(has_edge(&edges, &["app"], &["theme"]), "{edges:?}");
    assert!(has_edge(&edges, &["app"], &["input"]), "{edges:?}");
}

#[test]
fn inline_mod_is_part_of_the_module_path() {
    let units = vec![
        unit(
            &[],
            "mod screens { pub fn draw() { let _ = crate::widgets::W; } }",
        ),
        unit(&["card_style"], "mod embedded { use crate::theme::Token; }"),
        stub(&["widgets"]),
        stub(&["theme"]),
    ];
    let edges = module_edges(&units);
    assert!(has_edge(&edges, &["screens"], &["widgets"]), "{edges:?}");
    assert!(
        has_edge(&edges, &["card_style", "embedded"], &["theme"]),
        "{edges:?}"
    );
}

#[test]
fn comments_strings_and_cfg_test_code_do_not_count() {
    let units = vec![
        unit(
            &["app"],
            "// use crate::widgets;\n\
             let text = \"crate::widgets\";\n\
             #[cfg(test)]\n\
             mod tests { use crate::widgets; }\n\
             use crate::screens;",
        ),
        stub(&["screens"]),
        stub(&["widgets"]),
    ];
    let edges = module_edges(&units);
    assert_eq!(edges.len(), 1, "{edges:?}");
    assert!(has_edge(&edges, &["app"], &["screens"]));
}

#[test]
fn top_level_cycle_is_a_warning_and_inner_cycle_is_info() {
    let units = vec![
        unit(&["screens", "board"], "use crate::screens::settings;"),
        unit(&["screens", "settings"], "use crate::screens::board;"),
        unit(&["screens"], "use crate::widgets;"),
        unit(&["widgets"], "use crate::screens;"),
    ];
    let edges = module_edges(&units);
    let full = full_sccs(&edges);
    assert_eq!(
        full,
        vec![
            members(&["screens", "widgets"]),
            members(&["screens::board", "screens::settings"]),
        ]
    );
    assert!(!single_top(&full[0]));
    assert!(single_top(&full[1]));
    let tops = top_level_sccs(&edges);
    assert_eq!(tops, vec![members(&["screens", "widgets"])]);
    assert!(!single_top(&tops[0]));
}

#[test]
fn crate_cycle_is_an_scc() {
    let edges: BTreeSet<(String, String)> = [
        ("a".to_owned(), "b".to_owned()),
        ("b".to_owned(), "c".to_owned()),
        ("c".to_owned(), "a".to_owned()),
        ("c".to_owned(), "d".to_owned()),
    ]
    .into_iter()
    .collect();
    assert_eq!(crate_sccs(&edges), vec![members(&["a", "b", "c"])]);
}

fn entry(package: &str, modules: &[&str], card: &str) -> Exception {
    Exception {
        package: package.to_owned(),
        modules: members(modules),
        reason: "test reason".to_owned(),
        card: card.to_owned(),
    }
}

#[test]
fn listed_exception_matches_and_stale_or_unlisted_fails() {
    let warnings: BTreeSet<(String, String)> =
        BTreeSet::from([("pkg".to_owned(), "alpha,beta".to_owned())]);
    let listed = vec![entry("pkg", &["beta", "alpha"], "P9-48")];
    assert!(exception_errors(&warnings, &listed).is_empty());

    let stale = exception_errors(&BTreeSet::new(), &listed);
    assert_eq!(stale.len(), 1);
    assert!(
        stale[0].contains("stale exception in pkg: {alpha,beta}"),
        "{stale:?}"
    );

    let unlisted = exception_errors(&warnings, &[]);
    assert_eq!(unlisted.len(), 1);
    assert!(
        unlisted[0].contains("unlisted cycle in pkg: {alpha,beta}"),
        "{unlisted:?}"
    );
}

#[test]
fn exception_parsing_rejects_bad_card_missing_reason_and_duplicate() {
    let good = "[[exception]]\npackage = \"pkg\"\nmodules = [\"beta\", \"alpha\"]\n\
                reason = \"because\"\ncard = \"P9-37\"\n";
    let parsed = parse_exceptions(good).expect("a well-formed entry parses");
    let mut expected = vec![entry("pkg", &["alpha", "beta"], "P9-37")];
    expected[0].reason = "because".to_owned();
    assert_eq!(parsed, expected);

    let bad_card = good.replace("P9-37", "P9-99");
    assert!(parse_exceptions(&bad_card).is_err());

    let no_reason = "[[exception]]\npackage = \"pkg\"\nmodules = [\"alpha\"]\ncard = \"P9-48\"\n";
    assert!(parse_exceptions(no_reason).is_err());

    let duplicate = format!("{good}{good}");
    assert!(parse_exceptions(&duplicate).is_err());
}
