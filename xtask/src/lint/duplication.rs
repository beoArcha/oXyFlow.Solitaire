//! Rule `duplication`: cross-module duplicate production tokens per file and per module.

mod tokens;

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::path::{Path, PathBuf};

use tokens::{WINDOW_TOKENS, WindowHash, tokenize_source};

use super::{Finding, Severity, SourceFile};

const FILE_AIM: usize = 30;
const FILE_LIMIT: usize = 45;
const MODULE_AIM: usize = 15;
const MODULE_LIMIT: usize = 30;
/// The per-file limits skip files with fewer production lines than this (T-101).
const SMALL_FILE_LINES: usize = 100;
const RULE: &str = "duplication";
const MULTI_SUBMODULE: u32 = u32::MAX;

/// Computes all findings in one pass over the sources; the window index is built once.
pub fn check_syntax(sources: &[(SourceFile, Option<syn::File>)]) -> Vec<Finding> {
    let metrics = measure(sources);
    let mut findings = Vec::new();
    for file in &metrics.files {
        if file.is_small() || file.is_config {
            continue;
        }
        add_finding(
            &mut findings,
            file.path.clone(),
            Scope::File,
            file.duplicated,
            file.token_count,
            super::is_solver_path(&file.path),
        );
    }
    for module in &metrics.modules {
        add_finding(
            &mut findings,
            PathBuf::from(&module.path),
            Scope::Module,
            module.duplicated,
            module.token_count,
            super::is_solver_path(Path::new(&module.path)),
        );
    }
    findings
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct WindowKey {
    module: u32,
    hash: WindowHash,
}

struct FileMetrics {
    path: PathBuf,
    module_id: u32,
    submodule_id: u32,
    token_count: usize,
    production_lines: usize,
    duplicated: usize,
    is_config: bool,
    windows: Vec<WindowHash>,
}

impl FileMetrics {
    fn is_small(&self) -> bool {
        self.production_lines < SMALL_FILE_LINES
    }
}

struct ModuleMetrics {
    path: String,
    token_count: usize,
    duplicated: usize,
}

struct Metrics {
    files: Vec<FileMetrics>,
    modules: Vec<ModuleMetrics>,
}

fn measure(sources: &[(SourceFile, Option<syn::File>)]) -> Metrics {
    let mut files = Vec::new();
    let mut module_names = Vec::new();
    let mut module_ids = HashMap::new();
    let mut submodule_ids = HashMap::new();
    for (source, syntax) in sources {
        if super::is_test_path(&source.path) {
            continue;
        }
        let Some((token_count, production_lines, windows)) = tokenize_source(&source.text) else {
            continue;
        };
        let (module, submodule) = module_and_submodule(&source.path);
        let module_id = match module_ids.get(&module) {
            Some(&id) => id,
            None => {
                let id = module_names.len() as u32;
                module_names.push(module.clone());
                module_ids.insert(module, id);
                id
            }
        };
        let key = (module_id, submodule);
        let submodule_id = match submodule_ids.get(&key) {
            Some(&id) => id,
            None => {
                let id = submodule_ids.len() as u32;
                submodule_ids.insert(key, id);
                id
            }
        };
        files.push(FileMetrics {
            path: source.path.clone(),
            module_id,
            submodule_id,
            token_count,
            production_lines,
            duplicated: 0,
            is_config: is_configuration(syntax.as_ref()),
            windows,
        });
    }
    let index = build_index(&files);
    let mut module_tokens = vec![0usize; module_names.len()];
    let mut module_duplicated = vec![0usize; module_names.len()];
    for file in &mut files {
        file.duplicated = count_duplicated(file, &index);
        let slot = file.module_id as usize;
        module_tokens[slot] += file.token_count;
        module_duplicated[slot] += file.duplicated;
    }
    let modules = module_names
        .into_iter()
        .enumerate()
        .map(|(slot, path)| ModuleMetrics {
            path,
            token_count: module_tokens[slot],
            duplicated: module_duplicated[slot],
        })
        .collect();
    Metrics { files, modules }
}

fn build_index(files: &[FileMetrics]) -> HashMap<WindowKey, u32> {
    let mut index: HashMap<WindowKey, u32> = HashMap::new();
    for file in files {
        for hash in &file.windows {
            let key = WindowKey {
                module: file.module_id,
                hash: *hash,
            };
            match index.entry(key) {
                Entry::Vacant(slot) => {
                    slot.insert(file.submodule_id);
                }
                Entry::Occupied(mut slot) => {
                    if *slot.get() != file.submodule_id && *slot.get() != MULTI_SUBMODULE {
                        slot.insert(MULTI_SUBMODULE);
                    }
                }
            }
        }
    }
    index
}

fn count_duplicated(file: &FileMetrics, index: &HashMap<WindowKey, u32>) -> usize {
    if file.windows.is_empty() {
        return 0;
    }
    let mut delta = vec![0i32; file.token_count + 1];
    for (start, hash) in file.windows.iter().enumerate() {
        let key = WindowKey {
            module: file.module_id,
            hash: *hash,
        };
        if index
            .get(&key)
            .is_some_and(|holders| *holders == MULTI_SUBMODULE || *holders != file.submodule_id)
        {
            delta[start] += 1;
            delta[start + WINDOW_TOKENS] -= 1;
        }
    }
    let mut active = 0i32;
    let mut count = 0;
    for slot in delta.iter().take(file.token_count) {
        active += *slot;
        if active > 0 {
            count += 1;
        }
    }
    count
}

#[derive(Clone, Copy)]
enum Scope {
    File,
    Module,
}

impl Scope {
    fn label(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Module => "module",
        }
    }

    fn limits(self) -> (usize, usize) {
        match self {
            Self::File => (FILE_AIM, FILE_LIMIT),
            Self::Module => (MODULE_AIM, MODULE_LIMIT),
        }
    }
}

fn add_finding(
    findings: &mut Vec<Finding>,
    file: PathBuf,
    scope: Scope,
    duplicated: usize,
    total: usize,
    solver: bool,
) {
    if total == 0 {
        return;
    }
    let (aim, limit) = scope.limits();
    let over_limit = duplicated * 100 > limit * total;
    let severity = if over_limit {
        if solver {
            Severity::Error
        } else {
            Severity::Warning
        }
    } else if duplicated * 100 > aim * total {
        Severity::Warning
    } else {
        return;
    };
    let applied = if over_limit { limit } else { aim };
    let percentage = 100.0 * duplicated as f64 / total as f64;
    findings.push(Finding {
        rule: RULE,
        severity,
        file,
        line: 1,
        message: format!(
            "{} duplication {percentage:.1}% ({duplicated}/{total} tokens, limit {applied}%)",
            scope.label()
        ),
    });
}

fn module_and_submodule(path: &Path) -> (String, String) {
    let text = path.to_string_lossy().replace('\\', "/");
    let parts: Vec<&str> = text.split('/').collect();
    let root = match parts.as_slice() {
        [first, ..] if *first == "src" || *first == "tests" => 1,
        [first, second, ..] if *first == "xtask" && *second == "src" => 2,
        [first, _, third, ..]
            if (*first == "crates" || *first == "dev")
                && (*third == "src" || *third == "tests") =>
        {
            3
        }
        _ => 0,
    };
    let stem = parts
        .last()
        .and_then(|name| name.strip_suffix(".rs"))
        .unwrap_or_default();
    if root == 0 || parts.len() == root + 1 {
        let end = if root == 0 {
            parts.len().saturating_sub(1)
        } else {
            root
        };
        return (parts[..end].join("/"), stem.to_owned());
    }
    let module = parts[..=root].join("/");
    let submodule = if parts.len() >= root + 3 {
        parts[root + 1].to_owned()
    } else {
        stem.to_owned()
    };
    (module, submodule)
}

fn is_configuration(syntax: Option<&syn::File>) -> bool {
    let Some(syntax) = syntax else {
        return false;
    };
    syntax
        .items
        .iter()
        .filter(|item| !is_cfg_test_item(item))
        .all(|item| {
            matches!(
                item,
                syn::Item::Const(_) | syn::Item::Static(_) | syn::Item::Type(_) | syn::Item::Use(_)
            ) || matches!(item, syn::Item::Mod(node) if node.content.is_none())
        })
}

fn is_cfg_test_item(item: &syn::Item) -> bool {
    let attrs = match item {
        syn::Item::Const(node) => &node.attrs,
        syn::Item::Enum(node) => &node.attrs,
        syn::Item::Fn(node) => &node.attrs,
        syn::Item::Impl(node) => &node.attrs,
        syn::Item::Macro(node) => &node.attrs,
        syn::Item::Mod(node) => &node.attrs,
        syn::Item::Static(node) => &node.attrs,
        syn::Item::Struct(node) => &node.attrs,
        syn::Item::Trait(node) => &node.attrs,
        syn::Item::Type(node) => &node.attrs,
        syn::Item::Use(node) => &node.attrs,
        _ => return false,
    };
    attrs.iter().any(|attr| match &attr.meta {
        syn::Meta::List(list) if list.path.is_ident("cfg") => {
            list.tokens.to_string().trim() == "test"
        }
        _ => false,
    })
}

#[cfg(test)]
#[path = "duplication/tests.rs"]
mod tests;
