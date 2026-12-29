use oxysol_core::{FreeCellCells, FreeCellRules, StockPasses};

use super::*;
use crate::i18n::{Locale, set_locale};

#[test]
fn option_facts_show_non_default_freecell_cell_counts() {
    set_locale(Locale::EnUs);
    let variant = Variant::FreeCell(FreeCellRules::Classic);
    assert!(option_facts(variant, GameOptions::DEFAULT).is_empty());
    for (cells, key) in [
        (FreeCellCells::One, "board.header.option.freecell_cells_one"),
        (FreeCellCells::Two, "board.header.option.freecell_cells_two"),
        (
            FreeCellCells::Three,
            "board.header.option.freecell_cells_three",
        ),
    ] {
        let options = GameOptions {
            freecell_cells: cells,
            ..GameOptions::DEFAULT
        };
        assert_eq!(
            option_facts(variant, options),
            vec![t(key).into_owned()],
            "{cells:?}"
        );
    }
}

#[test]
fn an_option_of_another_game_never_appears_in_the_header() {
    set_locale(Locale::EnUs);
    let all_changed = GameOptions {
        klondike_passes: StockPasses::Three,
        klondike_any_empty: true,
        spider_deal_empty: true,
        golf_wrap: true,
        golf_king_stops: true,
        tripeaks_no_wrap: true,
        freecell_cells: FreeCellCells::One,
        canfield_draw_one: true,
        canfield_partial_move: true,
        belle_lucie_merci: true,
        monte_carlo_auto_close: true,
        nestor_reserve_row: true,
    };
    let klondike = Variant::Klondike(oxysol_core::DrawCount::One);
    assert_eq!(
        option_facts(klondike, all_changed),
        vec![
            t("board.header.option.passes_three").into_owned(),
            t("board.header.option.any_empty").into_owned(),
        ]
    );
    let freecell = Variant::FreeCell(FreeCellRules::Classic);
    assert_eq!(
        option_facts(freecell, all_changed),
        vec![t("board.header.option.freecell_cells_one").into_owned()]
    );
    let pyramid_variant = Variant::Pyramid(oxysol_core::PyramidRules::Relaxed);
    assert!(option_facts(pyramid_variant, all_changed).is_empty());
    let eight_off = Variant::FreeCell(FreeCellRules::EightOff);
    assert!(option_facts(eight_off, all_changed).is_empty());
    let monte_carlo = Variant::MonteCarlo(oxysol_core::MonteCarloRules::Classic);
    assert_eq!(
        option_facts(monte_carlo, all_changed),
        vec![t("board.header.option.monte_carlo_auto_close").into_owned()]
    );
    let thirteens = Variant::MonteCarlo(oxysol_core::MonteCarloRules::Thirteens);
    assert_eq!(
        option_facts(thirteens, all_changed),
        vec![t("board.header.option.monte_carlo_auto_close").into_owned()]
    );
    assert_eq!(
        option_facts(Variant::Nestor, all_changed),
        vec![t("board.header.option.nestor_reserve_row").into_owned()]
    );
}

#[test]
fn every_value_of_every_option_shows_its_header_text() {
    set_locale(Locale::EnUs);
    use oxysol_core::OptionId;
    let mut seen: Vec<(Variant, OptionId)> = Vec::new();
    for variant in Variant::ALL {
        for def in variant.rules().options() {
            if seen.iter().any(|(_, id)| *id == def.id) {
                continue;
            }
            seen.push((variant, def.id));
            let ui = option_ui(def.id);
            for index in 0..def.values.as_strs().len() {
                let mut options = GameOptions::DEFAULT;
                assert!(def.apply(&mut options, index), "{variant:?} {:?}", def.id);
                let expected: Vec<String> = ui.header_keys[index]
                    .map(|key| t(key).into_owned())
                    .into_iter()
                    .collect();
                assert_eq!(
                    option_facts(variant, options),
                    expected,
                    "{variant:?} {:?} index {index}",
                    def.id
                );
            }
        }
    }
    assert_eq!(seen.len(), 12, "options pinned: {seen:?}");
}

const DEAL: &str = "This deal: winnable";
const HERE: &str = "From here: winnable";
const FALLEN: &str = "Cards: Small (auto)";
const CHOSEN: &str = "Cards: Medium";

fn crowded(note: &str, fell_back: bool) -> Facts {
    set_locale(Locale::EnUs);
    let session = Session::new(Variant::Klondike(oxysol_core::DrawCount::One), 7);
    Facts::new(
        &session,
        Duration::ZERO,
        false,
        0,
        Answers {
            deal: Some(DEAL.to_owned()),
            here: Some(HERE.to_owned()),
        },
    )
    .with_card_size(Some((note.to_owned(), fell_back)))
}

fn stock_of(facts: &Facts) -> String {
    facts
        .facts
        .iter()
        .find(|fact| fact.contains("recycles"))
        .expect("the Klondike stock counter is a fact")
        .clone()
}

fn width_without(facts: &Facts, dropped: &[&str]) -> usize {
    let kept: Vec<usize> = (0..facts.facts.len())
        .filter(|index| !dropped.contains(&facts.facts[*index].as_str()))
        .collect();
    Facts::joined_width(&facts.shown(&kept))
}

/// Whether the header row with `usable` columns for its facts shows `text`: `shows` keeps one
/// cell at the right edge free, so the row is `usable` plus that cell wide.
fn shows(facts: &Facts, usable: usize, text: &str) -> bool {
    facts.shows(usable + usize::from(RIGHT_EDGE_MARGIN), text)
}

#[test]
fn a_fallen_back_card_note_is_the_last_fact_dropped() {
    let facts = crowded(FALLEN, true);
    let stock = stock_of(&facts);
    let all = width_without(&facts, &[]);
    assert!(shows(&facts, all, FALLEN) && shows(&facts, all, &stock));
    let one_short = all - 1;
    assert!(
        !shows(&facts, one_short, &stock),
        "the stock counter goes first"
    );
    assert!(shows(&facts, one_short, HERE) && shows(&facts, one_short, DEAL));
    assert!(shows(&facts, one_short, FALLEN));
    let without_stock = width_without(&facts, &[&stock]);
    assert!(!shows(&facts, without_stock - 1, HERE));
    assert!(shows(&facts, without_stock - 1, DEAL));
    assert!(shows(&facts, without_stock - 1, FALLEN));
    let without_here = width_without(&facts, &[&stock, HERE]);
    assert!(!shows(&facts, without_here - 1, DEAL));
    assert!(shows(&facts, without_here - 1, FALLEN));
    let without_deal = width_without(&facts, &[&stock, HERE, DEAL]);
    assert!(!shows(&facts, without_deal - 1, FALLEN));
    assert!(!shows(&facts, 0, FALLEN));
    assert!(shows(&facts, 0, "No undo"));
    let _ = facts.row(Rect::new(0, 0, 0, 1), Style::default());
    let _ = facts.row(Rect::new(0, 0, 10, 1), Style::default());
}

#[test]
fn a_card_note_whose_size_is_in_use_still_goes_first() {
    let facts = crowded(CHOSEN, false);
    let stock = stock_of(&facts);
    let all = width_without(&facts, &[]);
    assert!(shows(&facts, all, CHOSEN) && shows(&facts, all, &stock));
    assert!(!shows(&facts, all - 1, CHOSEN));
    assert!(shows(&facts, all - 1, &stock));
    assert!(shows(&facts, all - 1, HERE) && shows(&facts, all - 1, DEAL));
    let without_note = width_without(&facts, &[CHOSEN]);
    assert!(!shows(&facts, without_note - 1, &stock));
    assert!(shows(&facts, without_note - 1, HERE));
}

#[test]
fn the_header_row_keeps_one_cell_free_at_its_right_edge() {
    set_locale(Locale::EnUs);
    let separator = cell_width(&t(super::super::guidance_parts::SEPARATOR_KEY));
    let first = "a".repeat(60);
    let second = "b".repeat(120 - 60 - separator);
    let facts = Facts {
        facts: vec![first, second.clone()],
        droppable: vec![1],
        seed_at: 0,
        seed_len: 0,
        seed_bytes: (0, 0),
        deal_at: None,
        here_at: None,
    };
    assert_eq!(Facts::joined_width(&facts.shown(&[0, 1])), 120);
    assert!(facts.shows(121, &second), "at 121 columns both facts fit");
    assert!(
        !facts.shows(120, &second),
        "at 120 columns the free cell drops the second fact"
    );
    for width in [120, 121] {
        let row = facts.row(Rect::new(0, 0, width, 1), Style::default());
        let end = row.area.x + u16::try_from(row.line.width()).unwrap_or(u16::MAX);
        assert!(
            end < width,
            "the last column of {width} stays free, text ends at {end}"
        );
    }
}

#[test]
fn the_clickable_seed_lies_under_its_text() {
    let facts = crowded(FALLEN, true);
    let area = Rect::new(0, 0, 120, 1);
    let row = facts.row(area, Style::default());
    let mut column = row.area.x;
    let mut underlined = None;
    for span in &row.line.spans {
        let width = u16::try_from(span.width()).unwrap_or(u16::MAX);
        if span.style.add_modifier.contains(Modifier::UNDERLINED) {
            underlined = Some((column, width));
        }
        column += width;
    }
    let (x, width) = underlined.expect("the seed fact is underlined in the header row");
    assert_eq!(row.seed, Rect::new(x, area.y, width, 1).intersection(area));
}
