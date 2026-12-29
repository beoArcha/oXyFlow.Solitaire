//! The grouped sections, family headings and game-aware descriptions of the Rules tab.

use oxysol_core::{GameFamily, OptionId, Variant};

use super::options::Field;
use super::tab_fields::Section;
use super::tab_lines::{Heading, TabLines};
use crate::game_ui::option_ui::option_ui;
use crate::game_ui::{rules_name_key, variant_label_key};
use crate::i18n::{t, tf};

/// Heading above the rows that apply to every game on the Rules tab.
pub(super) const ALL_GAMES_HEADING: &str = "settings.heading.all_games";
/// Separator between variant names in a Rules tab description (variant names may contain commas).
const VARIANT_SEPARATOR: &str = "; ";

/// The heading text for a game family on the Rules tab, marking the running or saved game.
pub(super) fn family_heading(family: GameFamily, current: bool) -> String {
    let key = rules_name_key(family);
    let name = t(&key);
    if current {
        tf("settings.heading.current_family", &[("family", &name)])
    } else {
        name.into_owned()
    }
}

/// Every family that has at least one rule option, in [`Variant::ALL`] order, with each option
/// once under its family.
pub(super) fn family_options() -> Vec<(GameFamily, Vec<OptionId>)> {
    let mut groups: Vec<(GameFamily, Vec<OptionId>)> = Vec::new();
    for variant in Variant::ALL {
        let options = variant.rules().options();
        if options.is_empty() {
            continue;
        }
        let family = variant.rules().family();
        let entry = match groups.iter_mut().find(|(seen, _)| *seen == family) {
            Some(entry) => entry,
            None => {
                groups.push((family, Vec::new()));
                let last = groups.len() - 1;
                &mut groups[last]
            }
        };
        for def in options {
            if !entry.1.contains(&def.id) {
                entry.1.push(def.id);
            }
        }
    }
    groups
}

/// The sections of the Rules tab: the all-games section first, then one section per family with
/// options. When `current` is given and has options, that family stands first and is marked.
pub(super) fn sections(current: Option<GameFamily>) -> Vec<Section> {
    let mut groups = family_options();
    if let Some(active) = current
        && let Some(pos) = groups.iter().position(|(family, _)| *family == active)
    {
        let group = groups.remove(pos);
        groups.insert(0, group);
    }
    let mut result = vec![Section {
        heading: Some(Heading::Text(ALL_GAMES_HEADING)),
        fields: vec![Field::WinnableOnly],
    }];
    for (family, options) in groups {
        result.push(Section {
            heading: Some(Heading::Family {
                family,
                current: current == Some(family),
            }),
            fields: options.into_iter().map(Field::GameOption).collect(),
        });
    }
    result
}

/// The drawn lines of the Rules tab: one blank gap after `All games`, and none between family
/// sections so all families fit at 100 by 30 without scrolling.
pub(super) fn lines(current: Option<GameFamily>) -> TabLines {
    TabLines::with_gap_after_first(sections(current))
}

fn join_variant_names(variants: &[Variant]) -> String {
    variants
        .iter()
        .map(|variant| t(&variant_label_key(*variant)).into_owned())
        .collect::<Vec<_>>()
        .join(VARIANT_SEPARATOR)
}

/// Variants in [`Variant::ALL`] order that carry `option`.
pub(super) fn variants_with_option(option: OptionId) -> Vec<Variant> {
    Variant::ALL
        .into_iter()
        .filter(|variant| variant.rules().options().iter().any(|def| def.id == option))
        .collect()
}

/// Whether `variants` span more than one family or cover only part of their family, so the
/// description should name them explicitly.
pub(super) fn needs_variant_list(variants: &[Variant]) -> bool {
    let Some(first) = variants.first() else {
        return false;
    };
    let family = first.rules().family();
    if variants
        .iter()
        .any(|variant| variant.rules().family() != family)
    {
        return true;
    }
    let family_count = Variant::ALL
        .into_iter()
        .filter(|variant| variant.rules().family() == family)
        .count();
    variants.len() < family_count
}

/// Description of a game option row, appending every matching variant from [`Variant::ALL`] when
/// the row does not apply to every variant of a single family.
pub(super) fn option_description(option: OptionId) -> String {
    let base = t(option_ui(option).description_key);
    let variants = variants_with_option(option);
    if !needs_variant_list(&variants) {
        return base.into_owned();
    }
    let games = join_variant_names(&variants);
    tf(
        "settings.desc.applies_to",
        &[("desc", &base), ("games", &games)],
    )
}

/// Description of the winnable-deals switch, naming from [`Variant::ALL`] which games lack a
/// solver (or which have one, when fewer than half do).
pub(super) fn winnable_description() -> String {
    let base = t("settings.desc.winnable_only");
    let (with_solver, without_solver): (Vec<Variant>, Vec<Variant>) = Variant::ALL
        .into_iter()
        .partition(|variant| variant.rules().solver().is_some());
    if without_solver.is_empty() {
        return base.into_owned();
    }
    let (key, variants) = if without_solver.len() <= with_solver.len() {
        ("settings.desc.winnable_only_except", without_solver)
    } else {
        ("settings.desc.winnable_only_only", with_solver)
    };
    let games = join_variant_names(&variants);
    tf(key, &[("desc", &base), ("games", &games)])
}
