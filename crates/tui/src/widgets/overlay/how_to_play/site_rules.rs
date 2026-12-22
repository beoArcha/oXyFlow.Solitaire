//! The How to play pages, rule options and menu hints as the player-site generator reads them.

use oxysol_core::{GameFamily, GameOptions, OptionDef, Variant};

use super::content::{self, Block};
use crate::i18n::t;
use crate::screens::game_ui::{rules_name_key, variant_label_key};
use crate::screens::option_ui::option_ui;
use crate::screens::variant_ui::variant_ui;
use crate::settings::WasteKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteRulePage {
    pub key: &'static str,
    pub title: String,
    pub blocks: Vec<Block>,
    pub options: Vec<SiteRuleOption>,
    pub summary: SiteRuleSummary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteRuleOption {
    pub label: String,
    pub values: Vec<(String, Vec<String>)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SiteRuleSummary {
    Text(String),
    Variants(Vec<(String, String)>),
}

pub fn site_rule_pages() -> Vec<SiteRulePage> {
    GameFamily::ALL.into_iter().map(page_for).collect()
}

fn page_for(family: GameFamily) -> SiteRulePage {
    let blocks = content::blocks_for_mode(family, GameOptions::DEFAULT, WasteKey::Automatic);
    let default_lines = rule_lines(&blocks);
    let options = family_options(family)
        .into_iter()
        .map(|def| option_for(family, def, &default_lines))
        .collect();
    SiteRulePage {
        key: family.key(),
        title: t(&rules_name_key(family)).into_owned(),
        blocks,
        options,
        summary: summary_for(family),
    }
}

fn rule_lines(blocks: &[Block]) -> Vec<String> {
    blocks
        .iter()
        .take_while(|block| !matches!(block, Block::Controls { .. }))
        .filter_map(|block| match block {
            Block::Paragraph(text) | Block::Bullet(text) => Some(text.clone()),
            Block::Heading(_) | Block::Controls { .. } => None,
        })
        .collect()
}

fn family_options(family: GameFamily) -> Vec<OptionDef> {
    let mut defs = Vec::new();
    for variant in Variant::ALL {
        if variant.family() != family {
            continue;
        }
        for def in variant.rules().options() {
            if !defs.iter().any(|seen: &OptionDef| seen.id == def.id) {
                defs.push(*def);
            }
        }
    }
    defs
}

fn option_for(family: GameFamily, def: OptionDef, default_lines: &[String]) -> SiteRuleOption {
    let ui = option_ui(def.id);
    let mut values = Vec::new();
    for index in 1..def.values.as_strs().len() {
        let mut options = GameOptions::DEFAULT;
        if !def.apply(&mut options, index) {
            continue;
        }
        let Some(key) = ui.value_keys.get(index) else {
            continue;
        };
        let changed_blocks = content::blocks_for_mode(family, options, WasteKey::Automatic);
        let changed = changed_lines(&changed_blocks, default_lines);
        values.push((t(key).into_owned(), changed));
    }
    let label = option_label(def, family);
    SiteRuleOption { label, values }
}

fn option_label(def: OptionDef, family: GameFamily) -> String {
    let label = t(option_ui(def.id).label_key).into_owned();
    let variants: Vec<Variant> = Variant::ALL
        .into_iter()
        .filter(|variant| variant.family() == family)
        .collect();
    let applies: Vec<&Variant> = variants
        .iter()
        .filter(|variant| variant.rules().options().iter().any(|opt| opt.id == def.id))
        .collect();
    if applies.is_empty() || applies.len() == variants.len() {
        return label;
    }
    let names: Vec<String> = applies
        .iter()
        .map(|variant| t(&variant_label_key(**variant)).into_owned())
        .collect();
    format!("{label} ({})", names.join(", "))
}

fn changed_lines(blocks: &[Block], default_lines: &[String]) -> Vec<String> {
    let mut changed = Vec::new();
    for line in rule_lines(blocks) {
        if !default_lines.contains(&line) && !changed.contains(&line) {
            changed.push(line);
        }
    }
    changed
}

fn summary_for(family: GameFamily) -> SiteRuleSummary {
    let variants: Vec<Variant> = Variant::ALL
        .into_iter()
        .filter(|variant| variant.family() == family)
        .collect();
    let Some(first) = variants
        .first()
        .map(|variant| variant_ui(*variant).hint_key)
    else {
        return SiteRuleSummary::Text(String::new());
    };
    if variants
        .iter()
        .all(|variant| variant_ui(*variant).hint_key == first)
    {
        SiteRuleSummary::Text(t(first).into_owned())
    } else {
        SiteRuleSummary::Variants(
            variants
                .iter()
                .map(|variant| {
                    (
                        t(&variant_label_key(*variant)).into_owned(),
                        t(variant_ui(*variant).hint_key).into_owned(),
                    )
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::site_rule_pages;

    #[test]
    fn every_non_default_value_changes_at_least_one_rule_line() {
        for page in site_rule_pages() {
            for option in &page.options {
                assert!(
                    !option.values.is_empty(),
                    "{}: {} has no values",
                    page.key,
                    option.label
                );
                for (value, changed) in &option.values {
                    assert!(
                        !changed.is_empty(),
                        "{}: {} value `{value}` changes no rule line",
                        page.key,
                        option.label
                    );
                }
            }
        }
    }
}
