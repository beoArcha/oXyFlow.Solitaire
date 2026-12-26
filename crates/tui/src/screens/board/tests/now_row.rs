//! The `Now:` row at the narrowest board width beside each side panel: no footer text on it, the
//! source column kept while carrying, and the fixed order in which `Do:` hints are dropped.

use oxysol_core::{DrawCount, Move, PileRef, Variant};
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;

use super::*;
use crate::Modal;
use crate::action::{Action, BoardCommand, Nav};
use crate::announce::pile_name;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::primary_key;
use crate::layout::chrome_panels_for;
use crate::screens::Effect;
use crate::settings::{InterfaceSize, Settings};
use crate::text::width as text_width;
use crate::widgets::overlay::TextDialog;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const NARROWEST_SIZES: [(u16, u16); 2] = [(100, 30), (130, 40)];
const PANELS: [(bool, bool); 3] = [(true, false), (false, true), (true, true)];
const SEEDS: [u64; 8] = [5, 6, 7, 8, 9, 10, 11, 12];

fn game_in_with(
    locale: Locale,
    seed: u64,
    (width, height): (u16, u16),
    (guide_panel, moves_panel): (bool, bool),
) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            guide_panel,
            moves_panel,
            ..Settings::default()
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, width, height);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(seed),
        undo_allowed: true,
    });
    set_locale(locale);
    h
}

fn game_in(locale: Locale, seed: u64, size: (u16, u16)) -> Harness {
    let defaults = Settings::default();
    game_in_with(
        locale,
        seed,
        size,
        (defaults.guide_panel, defaults.moves_panel),
    )
}

/// Picks up the `which`-th tableau card that can move and drops it where it cannot go, so that the
/// board carries it with a refusal shown. Returns the source.
fn carry_with_refusal(h: &mut Harness, which: usize) -> Option<PileRef> {
    let sources: Vec<(PileRef, u8)> = legal(h)
        .into_iter()
        .filter_map(|mv| match mv {
            Move::Transfer {
                from: from @ PileRef::Tableau(_),
                count,
                ..
            } => Some((from, count)),
            _ => None,
        })
        .collect();
    let (from, count) = *sources.get(which)?;
    put_cursor(h, from);
    h.press(KeyCode::Enter);
    let refused = (0..7).map(PileRef::Tableau).find(|pile| {
        *pile != from
            && !legal(h).contains(&Move::Transfer {
                from,
                to: *pile,
                count,
            })
    })?;
    put_cursor(h, refused);
    h.press(KeyCode::Enter);
    status(h)
        .is_some_and(|key| key.starts_with("board.error."))
        .then_some(from)
}

/// The `Now:` and `Do:` rows as far as the board reaches, without the side column.
fn controls(h: &mut Harness) -> (String, String) {
    let lines = h.lines();
    let width = usize::from(board(h).chrome().now.width);
    let cut = |line: &String| line.chars().take(width).collect::<String>();
    (cut(&lines[lines.len() - 2]), cut(&lines[lines.len() - 1]))
}

fn hint_text(action: impl Into<Action>, key: &str) -> String {
    tf(key, &[("key", &primary_key(action).unwrap_or_default())])
}

fn short_name(pile: PileRef) -> String {
    let PileRef::Tableau(index) = pile else {
        return pile_name(KLONDIKE, pile);
    };
    tf(
        "board.name.tableau_short",
        &[("number", &(u16::from(index) + 1).to_string())],
    )
}

fn each_case(check: impl Fn(Locale, (u16, u16), (bool, bool), &mut Harness, PileRef, bool)) {
    let mut checked = 0;
    for locale in Locale::offered() {
        for size in NARROWEST_SIZES {
            for panels in PANELS {
                if size.0 < 130 && panels != (true, true) {
                    continue;
                }
                for seed in SEEDS {
                    for which in 0..3 {
                        let mut h = if size.0 >= 130 {
                            game_in_with(locale, seed, size, panels)
                        } else {
                            game_in(locale, seed, size)
                        };
                        if let Some(from) = carry_with_refusal(&mut h, which) {
                            let draw = seed == SEEDS[0] && which == 0;
                            check(locale, size, panels, &mut h, from, draw);
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    set_locale(Locale::EnUs);
    assert!(checked > 100, "only {checked} cases were checked");
}

#[test]
fn the_now_row_keeps_the_source_column_and_holds_no_footer_text_while_carrying_with_a_refusal() {
    each_case(|locale, size, panels, h, from, draw| {
        let now = if draw {
            controls(h).0
        } else {
            let area = Rect::new(0, 0, size.0, size.1);
            let width = usize::from(
                chrome_panels_for(area, panels.0, panels.1, false, InterfaceSize::M)
                    .now
                    .width,
            );
            let Some(guidance) = board(h).guidance() else {
                panic!("{locale:?} {size:?} {panels:?}: no guidance");
            };
            guidance.now_line(width)
        };
        for (action, key) in [
            (Action::Board(BoardCommand::Pause), "board.action.pause"),
            (Action::Board(BoardCommand::Moves), "board.action.moves"),
            (Action::Board(BoardCommand::Options), "board.action.options"),
            (Action::Board(BoardCommand::Restart), "board.action.restart"),
        ] {
            let text = hint_text(action, key);
            assert!(
                !now.contains(&text),
                "{locale:?} {size:?} {panels:?}: {text:?} in {now:?}"
            );
        }
        let long = pile_name(KLONDIKE, from);
        let short = short_name(from);
        assert!(
            now.contains(&long) || now.contains(&short),
            "{locale:?} {size:?} {panels:?}: {long} / {short} not in {now:?}"
        );
    });
}

#[test]
fn a_narrow_now_row_uses_the_compact_column_name_before_it_cuts_anything() {
    let mut h = game_in(Locale::EnUs, 5, (100, 30));
    let Some((from, _, _)) = first_transfer(&h) else {
        panic!("seed 5 has a transfer");
    };
    put_cursor(&mut h, from);
    h.press(KeyCode::Enter);
    let Some(guidance) = board(&h).guidance() else {
        panic!("a carried card has guidance");
    };
    let long = pile_name(KLONDIKE, from);
    let short = short_name(from);
    let full = guidance.now_line(200);
    assert!(full.contains(&long), "{full}");
    let compact = guidance.now_line(full.chars().count() - 1);
    assert!(
        compact.contains(&short) && !compact.contains(&long),
        "{compact}"
    );
    let tightest = guidance.now_line(compact.chars().count() - 1);
    assert!(tightest.contains(&short), "{tightest}");
    assert!(
        tightest.chars().count() < compact.chars().count(),
        "{tightest}"
    );
}

/// The hints of a `Do:` row in the order a narrowing row loses them.
fn drop_sequence(h: &Harness) -> Vec<String> {
    let Some(guidance) = board(h).guidance() else {
        panic!("the board has guidance");
    };
    let parts = |width: usize| -> Vec<String> {
        guidance
            .do_segments(width)
            .into_iter()
            .map(|segment| segment.text)
            .filter(|text| !matches!(text.trim(), "" | "|" | "Do:"))
            .collect()
    };
    let mut sequence = Vec::new();
    let mut shown = parts(300);
    for width in (0..300).rev() {
        let now = parts(width);
        for part in shown.iter().filter(|part| !now.contains(part)) {
            if !sequence.contains(part) {
                sequence.push(part.clone());
            }
        }
        shown = now;
    }
    sequence
}

#[test]
fn the_do_row_drops_its_hints_in_a_fixed_order() {
    let mut h = game_in(Locale::EnUs, 5, (100, 30));
    let Some((from, to, _)) = first_transfer(&h) else {
        panic!("seed 5 has a transfer");
    };
    drag(&mut h, from, to);
    let run_keys = [BoardCommand::RunMore, BoardCommand::RunLess]
        .into_iter()
        .filter_map(primary_key)
        .collect::<Vec<_>>()
        .join("/");
    let expected = vec![
        hint_text(BoardCommand::Winnable, "board.action.winnable"),
        hint_text(BoardCommand::BestMove, "board.action.best_move"),
        hint_text(Nav::Rules, "board.action.rules"),
        t("board.action.move").into_owned(),
        hint_text(BoardCommand::Guide, "board.action.guide"),
        hint_text(BoardCommand::Restart, "board.action.restart"),
        hint_text(BoardCommand::Hint, "board.action.hint"),
        tf("board.action.run", &[("keys", &run_keys)]),
        hint_text(BoardCommand::Undo, "board.action.undo"),
        hint_text(BoardCommand::Stock, "board.action.turn_stock"),
        hint_text(BoardCommand::Options, "board.action.options"),
        hint_text(Nav::Help, "board.action.help"),
        hint_text(BoardCommand::Moves, "board.action.moves"),
        hint_text(BoardCommand::Pause, "board.action.pause"),
        hint_text(Nav::Back, "board.action.menu"),
    ];
    assert_eq!(drop_sequence(&h), expected);
}

#[test]
fn the_do_row_fills_every_width_in_order_and_never_more_than_it() {
    for locale in [Locale::EnUs, Locale::JaJp] {
        let mut h = narrow_state(locale, false);
        h.lines();
        let Some(guidance) = board(&h).guidance() else {
            panic!("a running game has guidance");
        };
        let all: Vec<&str> = guidance
            .possible
            .iter()
            .chain(&guidance.tail)
            .map(|part| part.text.as_str())
            .collect();
        let separator = t("board.action.separator");
        for width in 40..300 {
            let texts: Vec<String> = guidance
                .do_segments(width)
                .into_iter()
                .map(|segment| segment.text)
                .collect();
            let used = text_width(&texts.concat());
            assert!(used <= width, "{locale:?} {width}: {texts:?}");
            let places: Vec<usize> = texts
                .iter()
                .filter_map(|text| all.iter().position(|part| part == text))
                .collect();
            assert!(
                places.is_sorted_by(|earlier, later| earlier < later),
                "{locale:?} {width}: {texts:?}"
            );
            for (_, part) in all
                .iter()
                .enumerate()
                .filter(|(place, _)| !places.contains(place))
            {
                let wider = used + text_width(&separator) + text_width(part);
                assert!(wider > width, "{locale:?} {width}: {part:?} fits {texts:?}");
            }
        }
    }
    set_locale(Locale::EnUs);
}

/// A 100-column board in `locale` after one move, or carrying a card with a refusal shown.
fn narrow_state(locale: Locale, carrying: bool) -> Harness {
    let mut h = game_in(locale, 5, (100, 30));
    if carrying {
        let Some(_) = carry_with_refusal(&mut h, 0) else {
            panic!("seed 5 has a tableau card that can move and a refusing column");
        };
        return h;
    }
    let Some((from, to, _)) = first_transfer(&h) else {
        panic!("seed 5 has a transfer");
    };
    drag(&mut h, from, to);
    h
}

#[test]
fn pause_and_moves_stay_clickable_at_100_columns_after_a_move_and_while_carrying() {
    for locale in Locale::offered() {
        for carrying in [false, true] {
            for (action, key) in [
                (BoardCommand::Pause, "board.action.pause"),
                (BoardCommand::Moves, "board.action.moves"),
            ] {
                let mut h = narrow_state(locale, carrying);
                let (now, possible) = controls(&mut h);
                let text = hint_text(action, key);
                let case = format!("{locale:?} carrying={carrying} {text:?}");
                assert!(possible.contains(&text), "{case}: not in {possible:?}");
                assert!(!now.contains(&text), "{case}: on the Now row {now:?}");
                let Some((column, row)) = h.find(&text) else {
                    panic!("{case}: not drawn");
                };
                h.click(column + 1, row);
                let opened = if action == BoardCommand::Pause {
                    matches!(h.app.modal(), Some(Modal::Text(TextDialog::Pause { .. })))
                } else {
                    matches!(h.app.modal(), Some(Modal::Moves(_)))
                };
                assert!(opened, "{case}: the click did not run {action:?}");
            }
        }
    }
    set_locale(Locale::EnUs);
}
