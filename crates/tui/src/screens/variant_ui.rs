//! Static presentation metadata for every concrete [`Variant`] (decision T-72).

use oxysol_core::{
    DrawCount, FreeCellRules, PyramidRules, ScorpionRules, SuitCount, Variant, YukonRules,
};

/// Presentation keys and winnability hint flag for one concrete [`Variant`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VariantUi {
    pub label_key: &'static str,
    pub difficulty_key: &'static str,
    pub hint_key: &'static str,
    pub goal_key: &'static str,
    /// Whether the solver proves only a small share of deals winnable, so searching can take long.
    pub slow_to_prove: bool,
}

/// Static presentation entry for one concrete [`Variant`].
pub const fn variant_ui(variant: Variant) -> VariantUi {
    match variant {
        Variant::Klondike(DrawCount::One) => VariantUi {
            label_key: "common.variant.klondike_one",
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.klondike",
            goal_key: "board.guide.goal.klondike",
            slow_to_prove: false,
        },
        Variant::Klondike(DrawCount::Three) => VariantUi {
            label_key: "common.variant.klondike_three",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.klondike",
            goal_key: "board.guide.goal.klondike",
            slow_to_prove: false,
        },
        Variant::Spider(SuitCount::One) => VariantUi {
            label_key: "common.variant.spider_one",
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
            slow_to_prove: false,
        },
        Variant::Spider(SuitCount::Two) => VariantUi {
            label_key: "common.variant.spider_two",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
            slow_to_prove: false,
        },
        Variant::Spider(SuitCount::Four) => VariantUi {
            label_key: "common.variant.spider_four",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.spider",
            goal_key: "board.guide.goal.spider",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::Classic) => VariantUi {
            label_key: "common.variant.free_cell",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.freecell",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::BakersGame) => VariantUi {
            label_key: "common.variant.bakers_game",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.bakers_game",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::EightOff) => VariantUi {
            label_key: "common.variant.eight_off",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.eight_off",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::FreeCell(FreeCellRules::SeahavenTowers) => VariantUi {
            label_key: "common.variant.seahaven_towers",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.seahaven_towers",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Pyramid(PyramidRules::Relaxed) => VariantUi {
            label_key: "common.variant.pyramid_relaxed",
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.pyramid",
            goal_key: "board.guide.goal.pyramid",
            slow_to_prove: false,
        },
        Variant::Pyramid(PyramidRules::Classic) => VariantUi {
            label_key: "common.variant.pyramid_classic",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.pyramid",
            goal_key: "board.guide.goal.pyramid",
            slow_to_prove: true,
        },
        Variant::Yukon(YukonRules::Classic) => VariantUi {
            label_key: "common.variant.yukon_classic",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Yukon(YukonRules::Russian) => VariantUi {
            label_key: "common.variant.yukon_russian",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: true,
        },
        Variant::Yukon(YukonRules::Alaska) => VariantUi {
            label_key: "common.variant.yukon_alaska",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Yukon(YukonRules::Moosehide) => VariantUi {
            label_key: "common.variant.yukon_moosehide",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Yukon(YukonRules::Australian) => VariantUi {
            label_key: "common.variant.yukon_australian",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.yukon",
            goal_key: "board.guide.goal.freecell",
            slow_to_prove: false,
        },
        Variant::Scorpion(ScorpionRules::Classic) => VariantUi {
            label_key: "common.variant.scorpion_classic",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.scorpion",
            goal_key: "rules.scorpion.goal",
            slow_to_prove: false,
        },
        Variant::Scorpion(ScorpionRules::Wasp) => VariantUi {
            label_key: "common.variant.scorpion_wasp",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.wasp",
            goal_key: "rules.scorpion.goal",
            slow_to_prove: false,
        },
        Variant::Scorpion(ScorpionRules::ThreeBlindMice) => VariantUi {
            label_key: "common.variant.scorpion_three_blind_mice",
            difficulty_key: "menu.difficulty.hard",
            hint_key: "menu.game_hint.three_blind_mice",
            goal_key: "rules.scorpion.goal",
            slow_to_prove: false,
        },
        Variant::Golf => VariantUi {
            label_key: "common.variant.golf",
            difficulty_key: "menu.difficulty.medium",
            hint_key: "menu.game_hint.golf",
            goal_key: "rules.golf.goal",
            slow_to_prove: false,
        },
        Variant::TriPeaks => VariantUi {
            label_key: "common.variant.tri_peaks",
            difficulty_key: "menu.difficulty.easy",
            hint_key: "menu.game_hint.tripeaks",
            goal_key: "rules.tripeaks.goal",
            slow_to_prove: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use oxysol_core::GameFamily;

    use super::*;
    use crate::screens::variant_label_key;
    use crate::solver::slow_to_prove;
    use crate::widgets::overlay::Rules;

    const FAMILY_WILDCARDS: [&str; 6] = [
        "Variant::Klondike(_)",
        "Variant::Spider(_)",
        "Variant::FreeCell(_)",
        "Variant::Pyramid(_)",
        "Variant::Yukon(_)",
        "Variant::Scorpion(_)",
    ];

    fn collect_production_sources(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if path.is_dir() && !matches!(name, "tests" | "test_support" | "accessibility_tests") {
                collect_production_sources(&path, out);
            } else if path.is_file() && name.ends_with(".rs") && !name.ends_with("tests.rs") {
                out.push(path);
            }
        }
    }

    fn strip_cfg_test_blocks(source: &str) -> String {
        let mut out = String::with_capacity(source.len());
        let mut cursor = 0;
        while let Some(offset) = source[cursor..].find("#[cfg(test)]") {
            let start = cursor + offset;
            out.push_str(&source[cursor..start]);
            let after = start + "#[cfg(test)]".len();
            let semi = source[after..].find(';').map(|i| after + i + 1);
            let brace = source[after..].find('{').map(|i| after + i);
            cursor = match (semi, brace) {
                (Some(s), Some(b)) if s < b => s,
                (_, Some(b)) => matching_brace(source, b + 1).map_or(source.len(), |e| e + 1),
                (Some(s), None) => s,
                (None, None) => source.len(),
            };
        }
        out.push_str(&source[cursor..]);
        out
    }

    fn find_wildcard_violations(source: &str) -> Vec<String> {
        let mut findings: Vec<String> = FAMILY_WILDCARDS
            .into_iter()
            .filter(|pattern| source.contains(pattern))
            .map(|pattern| format!("wildcard pattern `{pattern}`"))
            .collect();
        let mut cursor = 0;
        while let Some(offset) = source[cursor..].find("match ") {
            let start = cursor + offset;
            let Some(open_rel) = source[start..].find('{') else {
                break;
            };
            let body_start = start + open_rel + 1;
            let Some(body_end) = matching_brace(source, body_start) else {
                break;
            };
            let body = &source[body_start..body_end];
            if (body.contains("Variant::") || body.contains("GameFamily::"))
                && has_top_level_wildcard_arm(body)
            {
                findings.push(format!(
                    "wildcard `_` in `{}`",
                    source[start..body_start].trim()
                ));
            }
            cursor = body_start;
        }
        findings
    }

    fn matching_brace(source: &str, after_open: usize) -> Option<usize> {
        let mut depth = 1usize;
        for (offset, ch) in source[after_open..].char_indices() {
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    return Some(after_open + offset);
                }
            }
        }
        None
    }

    fn has_top_level_wildcard_arm(body: &str) -> bool {
        let mut depth = 0usize;
        let mut prev = ' ';
        for (index, ch) in body.char_indices() {
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth = depth.saturating_sub(1);
            } else if depth == 0 && ch == '_' && !prev.is_ascii_alphanumeric() && prev != '_' {
                let tail = &body[index..];
                if tail.starts_with("_ =>") || tail.starts_with("_ if ") {
                    return true;
                }
            }
            prev = ch;
        }
        false
    }

    #[test]
    fn variant_ui_agrees_with_accessors_and_rules_pages() {
        assert_eq!(GameFamily::ALL.map(Rules::from_family), Rules::ALL);
        for variant in Variant::ALL {
            let ui = variant_ui(variant);
            assert_eq!(variant_label_key(variant), ui.label_key, "{variant:?}");
            assert_eq!(slow_to_prove(variant), ui.slow_to_prove, "{variant:?}");
            let expected_rules = Rules::from_family(variant.family());
            assert_eq!(Rules::of(variant), expected_rules, "{variant:?}");
        }
    }

    #[test]
    fn tui_production_code_has_no_wildcard_arms_on_variant_or_game_family() {
        let mut files = Vec::new();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        collect_production_sources(&src, &mut files);
        assert!(!files.is_empty());
        for file in files {
            let text = fs::read_to_string(&file).unwrap_or_default();
            let violations = find_wildcard_violations(&strip_cfg_test_blocks(&text));
            assert!(violations.is_empty(), "{}: {violations:?}", file.display());
        }
    }

    #[test]
    fn wildcard_scanner_catches_variant_and_family_wildcards() {
        let variant_wild = "match v { Variant::Pyramid(_) => 1, _ => 2 }";
        assert_eq!(find_wildcard_violations(variant_wild).len(), 2);
        let family_wild = "match v.family() {\n    GameFamily::Golf => 1,\n    _ => 2,\n}";
        assert_eq!(find_wildcard_violations(family_wild).len(), 1);
    }
}
