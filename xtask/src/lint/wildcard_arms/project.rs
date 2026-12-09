//! The index of project enums: every `enum` declared in a crate's `src`.

use std::collections::HashSet;
use std::path::{Component, Path};

use syn::visit::Visit;

use super::ProjectEnums;

/// Every project enum declared in the workspace crates.
pub fn project_enums_from_asts<'a>(
    files: impl IntoIterator<Item = (&'a Path, &'a syn::File)>,
) -> ProjectEnums {
    let crate_sources: Vec<&'a syn::File> = files
        .into_iter()
        .filter(|(path, _)| is_crate_source(path))
        .map(|(_, syntax)| syntax)
        .collect();
    let mut enums = ProjectEnums::default();
    for file in &crate_sources {
        EnumNames {
            names: &mut enums.names,
        }
        .visit_file(file);
    }
    for file in &crate_sources {
        PayloadVariants {
            names: &enums.names,
            payloads: &mut enums.payloads,
        }
        .visit_file(file);
    }
    enums
}

fn is_crate_source(path: &Path) -> bool {
    let mut components = path.components();
    matches!(
        (components.next(), components.next(), components.next()),
        (
            Some(Component::Normal(crates)),
            Some(_),
            Some(Component::Normal(src))
        ) if crates == "crates" && src == "src"
    )
}

struct EnumNames<'a> {
    names: &'a mut HashSet<String>,
}

impl<'ast> Visit<'ast> for EnumNames<'_> {
    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.names.insert(node.ident.to_string());
    }
}

struct PayloadVariants<'a> {
    names: &'a HashSet<String>,
    payloads: &'a mut HashSet<(String, String)>,
}

impl<'ast> Visit<'ast> for PayloadVariants<'_> {
    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        for variant in &node.variants {
            let syn::Fields::Unnamed(fields) = &variant.fields else {
                continue;
            };
            let mut fields = fields.unnamed.iter();
            if let (Some(field), None) = (fields.next(), fields.next())
                && holds_project_enum(&field.ty, self.names)
            {
                self.payloads
                    .insert((node.ident.to_string(), variant.ident.to_string()));
            }
        }
    }
}

fn holds_project_enum(ty: &syn::Type, names: &HashSet<String>) -> bool {
    match ty {
        syn::Type::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| names.contains(&segment.ident.to_string())),
        _ => false,
    }
}
