//! The texts built into every export: the short rules of each game and the guide, from
//! `assets/snapshot/`.

use oxysol_core::Variant;

/// How to read the export: the codes, the fields and the two views.
pub(super) const GUIDE: &str = include_str!("../../assets/snapshot/guide.md");

const KLONDIKE: &str = include_str!("../../assets/snapshot/rules/klondike.md");
const SPIDER: &str = include_str!("../../assets/snapshot/rules/spider.md");
const FREECELL: &str = include_str!("../../assets/snapshot/rules/freecell.md");
const PYRAMID: &str = include_str!("../../assets/snapshot/rules/pyramid.md");
const YUKON: &str = include_str!("../../assets/snapshot/rules/yukon.md");
const SCORPION: &str = include_str!("../../assets/snapshot/rules/scorpion.md");
const GOLF: &str = include_str!("../../assets/snapshot/rules/golf.md");
const TRIPEAKS: &str = include_str!("../../assets/snapshot/rules/tripeaks.md");
const CANFIELD: &str = include_str!("../../assets/snapshot/rules/canfield.md");
const BELLE_LUCIE: &str = include_str!("../../assets/snapshot/rules/la-belle-lucie.md");
const MONTE_CARLO: &str = include_str!("../../assets/snapshot/rules/monte-carlo.md");
const NESTOR: &str = "Nestor: eight columns of six open cards with no rank repeated in a column and four single free cards; remove any two available cards of the same rank.\n";

/// The short rules text of `variant`'s family.
pub(super) fn rules_for(variant: Variant) -> &'static str {
    match variant {
        Variant::Klondike(_) => KLONDIKE,
        Variant::Spider(_) => SPIDER,
        Variant::FreeCell(_) => FREECELL,
        Variant::Pyramid(_) => PYRAMID,
        Variant::Yukon(_) => YUKON,
        Variant::Scorpion(_) => SCORPION,
        Variant::Golf => GOLF,
        Variant::TriPeaks => TRIPEAKS,
        Variant::Canfield => CANFIELD,
        Variant::BelleLucie => BELLE_LUCIE,
        Variant::MonteCarlo(_) => MONTE_CARLO,
        Variant::Nestor => NESTOR,
    }
}
