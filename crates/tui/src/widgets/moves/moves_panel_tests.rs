//! The side panels at narrow widths: whole titles with their keys, wrapped texts and the rows
//! below them, checked through the layout linter.

use oxysol_core::{DrawCount, PyramidRules, Variant};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::action::BoardCommand;
use crate::caps::TerminalCaps;
use crate::headless::lint::LintCode;
use crate::headless::{Headless, HeadlessConfig};
use crate::i18n::{Locale, set_locale};
use crate::input::{Input, primary_key};
use crate::layout::{InterfaceSize, chrome_panels_for};
use crate::settings::Settings;
use crate::test_support::{PLAIN, TRUE_COLOR};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::Three);
const PYRAMID: Variant = Variant::Pyramid(PyramidRules::Relaxed);

/// Languages whose possible moves labels stay shortened at the narrow S panel width because every
/// row of the panel is taken by an entry.
const SHORTENED_LABEL_LOCALES_S: [Locale; 11] = [
    Locale::CsCz,
    Locale::DeDe,
    Locale::EsEs,
    Locale::FrFr,
    Locale::IdId,
    Locale::ItIt,
    Locale::PlPl,
    Locale::PtBr,
    Locale::RoRo,
    Locale::SvSe,
    Locale::TrTr,
];

fn session(
    variant: Variant,
    size: (u16, u16),
    locale: Locale,
    interface: InterfaceSize,
    caps: TerminalCaps,
) -> std::io::Result<Headless> {
    session_with_seed(variant, size, locale, interface, caps, 12345)
}

fn session_with_seed(
    variant: Variant,
    (cols, rows): (u16, u16),
    locale: Locale,
    size: InterfaceSize,
    caps: TerminalCaps,
    seed: u64,
) -> std::io::Result<Headless> {
    let settings = Settings {
        locale,
        interface_size: size,
        guide_panel: true,
        moves_panel: true,
        ..Settings::for_caps(&caps)
    };
    let mut h = Headless::new(HeadlessConfig {
        cols,
        rows,
        caps,
        settings: Some(settings),
        ..HeadlessConfig::default()
    })?;
    h.start_game(variant, Some(seed), true);
    Ok(h)
}

fn panel_cuts(h: &Headless) -> Vec<String> {
    h.warnings()
        .iter()
        .filter(|warning| warning.code == LintCode::RectClipOrOverflow)
        .map(|warning| warning.message.clone())
        .collect()
}

fn scenes() -> Vec<(&'static str, Variant, (u16, u16), InterfaceSize)> {
    vec![
        ("klondike S 126x40", KLONDIKE, (126, 40), InterfaceSize::S),
        ("klondike S 130x40", KLONDIKE, (130, 40), InterfaceSize::S),
        ("klondike S 160x50", KLONDIKE, (160, 50), InterfaceSize::S),
        ("klondike M 130x40", KLONDIKE, (130, 40), InterfaceSize::M),
        ("klondike M 160x50", KLONDIKE, (160, 50), InterfaceSize::M),
        ("pyramid M 200x60", PYRAMID, (200, 60), InterfaceSize::M),
    ]
}

fn has_shortened_label(scene: &str, locale: Locale) -> bool {
    match scene {
        "klondike S 126x40" | "klondike S 130x40" | "klondike S 160x50" => {
            SHORTENED_LABEL_LOCALES_S.contains(&locale)
        }
        _ => false,
    }
}

fn cell_columns(line: &str, start: u16, end: u16) -> String {
    let mut out = String::new();
    let mut x = 0_u16;
    for ch in line.chars() {
        let w = u16::try_from(crate::text::char_width(ch)).unwrap_or(1);
        if x >= start && x < end {
            out.push(ch);
        }
        x = x.saturating_add(w);
        if x >= end {
            break;
        }
    }
    out
}

#[test]
fn the_side_panels_do_not_cut_text_at_the_named_sizes_in_every_offered_locale() {
    let mut failures = Vec::new();
    for (name, variant, size, interface) in scenes() {
        for locale in Locale::offered() {
            for caps in [TRUE_COLOR, PLAIN] {
                let h = session(variant, size, locale, interface, caps).unwrap();
                let cuts = panel_cuts(&h);
                let shortened = has_shortened_label(name, locale);
                let unexpected: Vec<&String> = if shortened {
                    cuts.iter()
                        .filter(|message| !message.starts_with("Text `moves_panel`"))
                        .collect()
                } else {
                    cuts.iter().collect()
                };
                if !unexpected.is_empty() {
                    failures.push(format!(
                        "{name} {locale:?} unicode={}: {}",
                        caps.unicode,
                        unexpected
                            .iter()
                            .map(|message| message.as_str())
                            .collect::<Vec<_>>()
                            .join("; ")
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_panel_title_keeps_its_key_in_every_offered_locale() {
    for (name, variant, size, interface) in scenes() {
        for locale in Locale::offered() {
            for caps in [TRUE_COLOR, PLAIN] {
                let h = session(variant, size, locale, interface, caps).unwrap();
                let lines = h.lines();
                let screen = ratatui::layout::Rect::new(0, 0, size.0, size.1);
                let chrome = chrome_panels_for(screen, true, true, false, interface);
                let guide = chrome.guide.unwrap_or(screen);
                let moves = chrome.moves.unwrap_or(screen);
                let guide_title = cell_columns(
                    &lines[usize::from(guide.y)],
                    guide.x,
                    guide.x.saturating_add(guide.width),
                );
                let moves_title = cell_columns(
                    &lines[usize::from(moves.y)],
                    moves.x,
                    moves.x.saturating_add(moves.width),
                );
                set_locale(locale);
                let guide_key = primary_key(BoardCommand::Guide).unwrap_or_default();
                let moves_key = primary_key(BoardCommand::Moves).unwrap_or_default();
                assert!(
                    guide_title.contains(&format!("({guide_key}")),
                    "{name} {locale:?}: guide title lacks {guide_key}: {guide_title:?}"
                );
                assert!(
                    moves_title.contains(&format!("({moves_key}")),
                    "{name} {locale:?}: moves title lacks {moves_key}: {moves_title:?}"
                );
            }
        }
    }
    set_locale(Locale::EnUs);
}

fn find_cell(h: &Headless, needle: &str) -> Option<(u16, u16)> {
    h.lines().iter().enumerate().find_map(|(row, line)| {
        let byte = line.find(needle)?;
        let column = crate::text::width(&line[..byte]);
        Some((u16::try_from(column).ok()?, u16::try_from(row).ok()?))
    })
}

/// One move, so that Restart has something to ask about.
fn turn_stock() -> Input {
    Input::Key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE))
}

fn click(x: u16, y: u16) -> Input {
    Input::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    })
}

#[test]
fn a_click_below_a_wrapped_reason_runs_the_entry_there() {
    let mut h = session_with_seed(
        KLONDIKE,
        (126, 60),
        Locale::PlPl,
        InterfaceSize::S,
        TRUE_COLOR,
        12345,
    )
    .unwrap();
    h.step(turn_stock()).unwrap();
    let Some((_, reason_row)) = find_cell(&h, "Wygrana jeszcze nie") else {
        panic!("no wrapped reason in:\n{}", h.text_frame());
    };
    let Some((_, continuation_row)) = find_cell(&h, "pewna") else {
        panic!("the reason has no second row in:\n{}", h.text_frame());
    };
    assert_eq!(continuation_row, reason_row + 1);
    let Some((column, restart_row)) = find_cell(&h, "Od nowa") else {
        panic!(
            "the entry below the reason is not drawn:\n{}",
            h.text_frame()
        );
    };
    assert_eq!(restart_row, reason_row + 2);
    h.step(click(column + 1, restart_row)).unwrap();
    assert!(
        matches!(h.app().modal(), Some(crate::Modal::Text(_))),
        "the click did not run the entry:\n{}",
        h.text_frame()
    );
    crate::i18n::set_locale(Locale::PlPl);
    assert!(
        h.text_frame()
            .contains(crate::i18n::t("board.confirm.restart").as_ref()),
        "another action ran:\n{}",
        h.text_frame()
    );
    crate::i18n::set_locale(Locale::EnUs);
}

#[test]
fn a_wrapped_label_keeps_its_key_and_its_click_place() {
    let mut h = session_with_seed(
        KLONDIKE,
        (126, 60),
        Locale::FrFr,
        InterfaceSize::S,
        TRUE_COLOR,
        12345,
    )
    .unwrap();
    h.step(turn_stock()).unwrap();
    let lines = h.lines();
    let Some((label_row, line)) = lines
        .iter()
        .enumerate()
        .find(|(_, line)| line.contains("Défausse coup"))
    else {
        panic!("no wrapped label in:\n{}", h.text_frame());
    };
    assert!(line.trim_end().ends_with("e │"), "{line:?}");
    assert!(
        lines[label_row + 1].contains("rapide"),
        "the label has no continuation row:\n{}",
        h.text_frame()
    );
    let Some((column, restart_row)) = find_cell(&h, "Recommencer") else {
        panic!(
            "the entry below the label is not drawn:\n{}",
            h.text_frame()
        );
    };
    h.step(click(column + 1, restart_row)).unwrap();
    assert!(
        matches!(h.app().modal(), Some(crate::Modal::Text(_))),
        "the click did not run the entry:\n{}",
        h.text_frame()
    );
    crate::i18n::set_locale(Locale::FrFr);
    assert!(
        h.text_frame()
            .contains(crate::i18n::t("board.confirm.restart").as_ref()),
        "another action ran:\n{}",
        h.text_frame()
    );
    crate::i18n::set_locale(Locale::EnUs);
}
