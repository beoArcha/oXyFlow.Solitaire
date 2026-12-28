//! The index of project enums: every `enum` declared in a crate's `src`.

use std::collections::HashSet;
use std::path::{Component, Path};

use syn::parse::Parse;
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

    fn visit_item_macro(&mut self, node: &'ast syn::ItemMacro) {
        if is_game_list(&node.mac) {
            self.names.insert("GameFamily".to_owned());
            self.names.insert("Variant".to_owned());
        }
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

    fn visit_item_macro(&mut self, node: &'ast syn::ItemMacro) {
        if !is_game_list(&node.mac) {
            return;
        }
        let Ok(entries) = syn::parse::Parser::parse2(parse_game_list, node.mac.tokens.clone())
        else {
            return;
        };
        for (family, payload) in entries {
            if payload.is_some_and(|ty| self.names.contains(&ty)) {
                self.payloads.insert(("Variant".to_owned(), family));
            }
        }
    }
}

fn is_game_list(mac: &syn::Macro) -> bool {
    mac.path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "game_list")
}

fn parse_game_list(
    input: syn::parse::ParseStream<'_>,
) -> syn::Result<Vec<(String, Option<String>)>> {
    let mut entries = Vec::new();
    while !input.is_empty() {
        let first: syn::Ident = input.parse()?;
        let family = if first == "hidden" || first == "hidden_variant" {
            input.parse()?
        } else {
            first
        };
        let payload = if input.peek(syn::token::Paren) {
            let rules_ty;
            syn::parenthesized!(rules_ty in input);
            let ty: syn::Type = rules_ty.parse()?;
            let members;
            syn::bracketed!(members in input);
            members.parse_terminated(syn::Ident::parse, syn::Token![,])?;
            last_type_ident(&ty)
        } else {
            input.parse::<syn::Token![=]>()?;
            let _: syn::Ident = input.parse()?;
            None
        };
        input.parse::<syn::Token![;]>()?;
        entries.push((family.to_string(), payload));
    }
    Ok(entries)
}

fn last_type_ident(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(path) => path
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string()),
        _ => None,
    }
}

fn holds_project_enum(ty: &syn::Type, names: &HashSet<String>) -> bool {
    last_type_ident(ty).is_some_and(|name| names.contains(&name))
}
