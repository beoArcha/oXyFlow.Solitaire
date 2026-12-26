//! Board panels at 130 x 40 with both panels open: the guide and possible moves panels must keep
//! every section and entry whole in every offered locale.

use oxysol_core::Variant;
use ratatui::layout::Rect;

use super::*;
use crate::i18n::{Locale, set_locale};
use crate::settings::Settings;
use crate::test_support::{TRUE_COLOR, both_panels, slice_cells};

const AREA: Rect = Rect::new(0, 0, 100, 30);

fn game(variant: Variant, locale: Locale, settings: Settings, size: (u16, u16)) -> Harness {
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, size.0, size.1);
    set_locale(locale);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(5),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn panel_lines(lines: &[String], rect: Rect) -> Vec<String> {
    lines
        .iter()
        .skip(usize::from(rect.y))
        .take(usize::from(rect.height))
        .map(|line| {
            slice_cells(
                line,
                usize::from(rect.x),
                usize::from(rect.x.saturating_add(rect.width)),
            )
        })
        .collect()
}

#[test]
fn the_guide_and_moves_panels_have_no_cut_section_text_at_130_by_40_in_every_offered_locale() {
    let mut failures = Vec::new();
    for locale in Locale::offered() {
        for variant in Variant::ALL {
            let settings = Settings {
                locale,
                ..both_panels()
            };
            let mut h = game(variant, locale, settings, (130, 40));
            set_locale(locale);
            let lines = h.lines();
            let chrome = board(&h).chrome();
            let guide = chrome.guide.unwrap_or(AREA);
            let moves = chrome.moves.unwrap_or(AREA);
            let guide_rows = panel_lines(&lines, guide);
            let moves_rows = panel_lines(&lines, moves);
            let context = format!("{locale:?} {variant:?} panels");
            let moves_text = moves_rows.join("\n");
            if moves_text.contains("...") || moves_text.contains('…') {
                failures.push(format!("{context}: moves panel cut: {moves_text}"));
            }
            let rule = guide_rows.iter().position(|row| row.contains('├'));
            let Some(rule) = rule else {
                failures.push(format!("{context}: guide panel has no rule"));
                continue;
            };
            let guide_text = guide_rows[rule + 1..].join("\n");
            if guide_text.contains("...") || guide_text.contains('…') {
                failures.push(format!("{context}: guide panel cut: {guide_text}"));
            }
        }
    }
    set_locale(Locale::EnUs);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
