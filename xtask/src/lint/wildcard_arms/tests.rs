//! Unit tests for the wildcard-arms rule.

use std::path::PathBuf;

use super::*;

fn project_enums(root: &Path) -> Result<ProjectEnums, crate::error::XtaskError> {
    let mut files = Vec::new();
    for crate_dir in crate::lint::list_dir(&root.join("crates"))? {
        let src = crate_dir.join("src");
        if !src.is_dir() {
            continue;
        }
        let mut paths = Vec::new();
        crate::lint::collect_rust_files(&src, &mut paths)?;
        for path in paths {
            let text =
                std::fs::read_to_string(&path).map_err(|source| crate::error::XtaskError::Io {
                    path: path.clone(),
                    source,
                })?;
            if let Ok(syntax) = syn::parse_file(&text) {
                let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
                files.push((rel, syntax));
            }
        }
    }
    Ok(project_enums_from_asts(
        files.iter().map(|(p, s)| (p.as_path(), s)),
    ))
}

fn check(file: &SourceFile, enums: &ProjectEnums) -> Vec<Finding> {
    check_allowing(file, enums, ALLOWED)
}

fn check_allowing(
    file: &SourceFile,
    enums: &ProjectEnums,
    allowed: &[(&'static str, &'static str, &'static str)],
) -> Vec<Finding> {
    let Ok(syntax) = syn::parse_file(&file.text) else {
        return Vec::new();
    };
    check_allowing_syntax(file, &syntax, enums, allowed)
}

fn project(names: &[&str], payloads: &[(&str, &str)]) -> ProjectEnums {
    ProjectEnums {
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        payloads: payloads
            .iter()
            .map(|(kind, variant)| ((*kind).to_owned(), (*variant).to_owned()))
            .collect(),
    }
}

fn enums(names: &[&str]) -> ProjectEnums {
    project(names, &[])
}

fn source(path: &str, text: &str) -> SourceFile {
    SourceFile {
        path: PathBuf::from(path),
        text: text.to_owned(),
    }
}

const SAMPLE: &str = "crates/tui/src/widgets/sample.rs";

#[test]
fn wildcard_over_a_project_enum_is_flagged() {
    let code = r#"
            fn pick(action: Action) -> u8 {
                match action {
                    Action::Up => 1,
                    _ => 2,
                }
            }
        "#;
    let findings = check(&source(SAMPLE, code), &enums(&["Action"]));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "wildcard-arms");
    assert_eq!(findings[0].severity, Severity::Error);
    assert_eq!(findings[0].line, 5);
    assert!(findings[0].message.contains("Action"));
}

#[test]
fn binding_catch_all_over_a_project_enum_is_flagged() {
    let code = r#"
            fn pick(action: Action) -> u8 {
                match action {
                    Action::Up => 1,
                    other => 2,
                }
            }
        "#;
    let findings = check(&source(SAMPLE, code), &enums(&["Action"]));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].line, 5);
}

#[test]
fn nested_variants_and_self_are_flagged() {
    let code = r#"
            fn pick(action: Option<Action>) -> u8 {
                match action {
                    Some(Action::Up) => 1,
                    None => 2,
                    _ => 3,
                }
            }

            impl Screen {
                fn row(self) -> u8 {
                    match self {
                        Self::Board => 1,
                        _ => 2,
                    }
                }
            }
        "#;
    let findings = check(&source(SAMPLE, code), &enums(&["Action", "Screen"]));
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0].line, 6);
    assert_eq!(findings[1].line, 14);
}

#[test]
fn wildcard_over_an_open_domain_passes() {
    let code = r#"
            fn pick(key: KeyCode, c: char) -> u8 {
                let first = match key {
                    KeyCode::Enter => 1,
                    _ => 2,
                };
                match c {
                    'a' => 1,
                    _ => first,
                }
            }
        "#;
    let findings = check(&source(SAMPLE, code), &enums(&["Action"]));
    assert!(findings.is_empty());
}

#[test]
fn guarded_wildcards_are_not_defaults() {
    let code = r#"
            fn pick(action: Action, blocked: bool) -> u8 {
                match action {
                    Action::Up => 1,
                    _ if blocked => 2,
                    Action::Down => 3,
                }
            }
        "#;
    let findings = check(&source(SAMPLE, code), &enums(&["Action"]));
    assert!(findings.is_empty());
}

#[test]
fn test_modules_are_ignored() {
    let code = r#"
            #[cfg(test)]
            mod tests {
                fn pick(action: Action) -> u8 {
                    match action {
                        Action::Up => 1,
                        _ => 2,
                    }
                }
            }
        "#;
    let findings = check(&source(SAMPLE, code), &enums(&["Action"]));
    assert!(findings.is_empty());
}

#[test]
fn test_files_and_other_crates_are_ignored() {
    let code = r#"
            fn pick(action: Action) -> u8 {
                match action {
                    Action::Up => 1,
                    _ => 2,
                }
            }
        "#;
    let allowed = enums(&["Action"]);
    assert!(
        check(
            &source("crates/tui/src/widgets/sample_tests.rs", code),
            &allowed
        )
        .is_empty()
    );
    assert!(
        check(
            &source("crates/tui/src/widgets/tests/sample.rs", code),
            &allowed
        )
        .is_empty()
    );
    assert!(check(&source("crates/core/src/sample.rs", code), &allowed).is_empty());
}

#[test]
fn an_allowed_site_passes() {
    let code = r#"
            fn pick(action: Action) -> u8 {
                match action {
                    Action::Up => 1,
                    _ => 2,
                }
            }
        "#;
    let table = [(SAMPLE, "pick", "the default is the point of this match")];
    let findings = check_allowing(&source(SAMPLE, code), &enums(&["Action"]), &table);
    assert!(findings.is_empty());
}

#[test]
fn a_named_sibling_payload_flags_the_wildcard() {
    let code = r#"
            fn pick(modal: Modal) -> u8 {
                match modal {
                    Modal::Text(TextDialog::Pause { .. }) => 1,
                    Modal::Text(_) => 2,
                    Modal::Help(_) => 3,
                }
            }
        "#;
    let findings = check(
        &source(SAMPLE, code),
        &project(&["Modal", "TextDialog"], &[("Modal", "Text")]),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].line, 5);
    assert!(findings[0].message.contains("Modal::Text"));
}

#[test]
fn variant_payload_wildcard_is_flagged() {
    let code = r#"
            fn pick(variant: Variant) -> u8 {
                match variant {
                    Variant::Klondike(_) => 1,
                    Variant::Golf => 2,
                }
            }
        "#;
    let findings = check(
        &source(SAMPLE, code),
        &project(&["Variant", "DrawCount"], &[("Variant", "Klondike")]),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].line, 4);
    assert!(findings[0].message.contains("Variant::Klondike"));
}

#[test]
fn payload_wildcard_without_a_named_sibling_passes() {
    let code = r#"
            fn pick(error: MoveError) -> u8 {
                match error {
                    MoveError::NoSuchPile(_) => 1,
                    MoveError::EmptySource(_) => 2,
                    MoveError::FaceDown => 3,
                }
            }
        "#;
    let findings = check(
        &source(SAMPLE, code),
        &project(
            &["MoveError", "PileRef"],
            &[("MoveError", "NoSuchPile"), ("MoveError", "EmptySource")],
        ),
    );
    assert!(findings.is_empty());
}

#[test]
fn focus_item_payload_wildcard_passes() {
    let code = r#"
            fn pick(item: FocusItem) -> u8 {
                match item {
                    FocusItem::Variant(_) => 1,
                    FocusItem::Heading(_) => 2,
                }
            }
        "#;
    let findings = check(
        &source(SAMPLE, code),
        &project(
            &["FocusItem", "Variant", "Heading"],
            &[("FocusItem", "Variant"), ("FocusItem", "Heading")],
        ),
    );
    assert!(findings.is_empty());
}

#[test]
fn binding_a_project_enum_payload_passes() {
    let code = r#"
            fn pick(variant: Variant) -> u8 {
                match variant {
                    Variant::Klondike(kind) => 1,
                    Variant::Golf => 2,
                }
            }
        "#;
    let findings = check(
        &source(SAMPLE, code),
        &project(&["Variant", "DrawCount"], &[("Variant", "Klondike")]),
    );
    assert!(findings.is_empty());
}

#[test]
fn project_enums_names_the_workspace_types() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in the workspace");
    let enums = project_enums(root).expect("the crates are readable");
    for name in [
        "Action",
        "Screen",
        "Modal",
        "Variant",
        "GameFamily",
        "Token",
    ] {
        assert!(enums.names.contains(name), "missing `{name}`");
    }
    assert!(!enums.names.contains("KeyCode"));
    assert!(
        enums
            .payloads
            .contains(&("Variant".to_owned(), "Klondike".to_owned()))
    );
    assert!(
        !enums
            .payloads
            .contains(&("Variant".to_owned(), "Golf".to_owned()))
    );
}

#[test]
fn wildcard_over_macro_generated_variant_and_game_family_is_flagged() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in the workspace");
    let enums = project_enums(root).expect("the crates are readable");
    let code = r#"
            fn pick_variant(variant: Variant) -> u8 {
                match variant {
                    Variant::Golf => 1,
                    _ => 2,
                }
            }

            fn pick_family(family: GameFamily) -> u8 {
                match family {
                    GameFamily::Golf => 1,
                    _ => 2,
                }
            }

            fn pick_payload(variant: Variant) -> u8 {
                match variant {
                    Variant::Klondike(_) => 1,
                    Variant::Golf => 2,
                }
            }
        "#;
    let findings = check(&source(SAMPLE, code), &enums);
    assert_eq!(findings.len(), 3, "{findings:?}");
    assert!(findings[0].message.contains("Variant"));
    assert!(findings[1].message.contains("GameFamily"));
    assert!(findings[2].message.contains("Variant::Klondike"));
}
