//! The game information of the board, in the one place the screen shows it: variant, seed, playing
//! time, moves, the stock counter, in a game without undo the "No undo" badge and, once it has been
//! restarted, the restart count, every rule option that differs from the default, what the solver
//! answered about the deal and, once asked, about the position, and the chosen card size note. A
//! screen without a guide panel draws the facts in one header row; otherwise they fill the `Game`
//! box of the side panel. The seed is a click target that copies it, so it is underlined in both
//! places; winnability answers are also click targets while checking so the player can stop them.

use std::time::{Duration, Instant};

use oxysol_core::{GameOptions, Session, Variant};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::{BoardScreen, counters};
use crate::clock::format_elapsed;
use crate::glyphs::Glyphs;
use crate::i18n::{t, tf};
use crate::screens::option_ui::option_ui;
use crate::screens::variant_label_key;
use crate::widgets::text::{width as cell_width, wrap_tokens};

fn work_wrap(text: &str, width: usize) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut words = text.split_whitespace();
    while let Some(word) = words.next() {
        if word.chars().all(|c| c.is_ascii_digit())
            && let Some(unit) = words.next()
        {
            tokens.push(format!("{word} {unit}"));
        } else {
            tokens.push(word.to_owned());
        }
    }
    wrap_tokens(tokens.iter().map(String::as_str), width)
}

/// Index of the seed among the facts, and so the row of it in the `Game` box.
pub(super) const SEED_ROW: u16 = 1;

/// The facts of the game, each one a short text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Facts {
    facts: Vec<String>,
    droppable: Vec<usize>,
    seed_at: usize,
    seed_len: usize,
    seed_bytes: (usize, usize),
    deal_at: Option<usize>,
    here_at: Option<usize>,
}

/// One line of the `Game` box and the fact it belongs to, when it is one.
pub(super) struct BoxLine {
    pub fact: Option<usize>,
    pub line: Line<'static>,
}

/// What the solver answered, as the texts of the two facts about winnability.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Answers {
    pub deal: Option<String>,
    pub here: Option<String>,
}

/// The header row: where it is drawn, what is drawn and the cells of the seed and winnability
/// answers.
pub(super) struct Row {
    pub area: Rect,
    pub line: Line<'static>,
    pub seed: Rect,
    pub deal: Option<Rect>,
    pub here: Option<Rect>,
}

fn cells(text: &str) -> usize {
    cell_width(text)
}

/// One fact for every rule option of `variant` that differs from the default, as words.
fn option_facts(variant: Variant, options: GameOptions) -> Vec<String> {
    variant
        .rules()
        .options()
        .iter()
        .filter_map(|def| {
            option_ui(def.id)
                .header_keys
                .get(def.index(&options))
                .copied()
                .flatten()
        })
        .map(|key| t(key).into_owned())
        .collect()
}

impl Facts {
    pub(super) fn new(
        session: &Session,
        elapsed: Duration,
        undo_allowed: bool,
        restarts: u32,
        answers: Answers,
    ) -> Self {
        let seed = session.seed().to_string();
        let seed_fact = tf("board.header.seed", &[("seed", &seed)]);
        let (seed_at, seed_bytes) = match seed_fact.find(&seed) {
            Some(byte) => (cells(&seed_fact[..byte]), (byte, byte + seed.len())),
            None => (0, (0, 0)),
        };
        let mut facts = vec![
            t(&variant_label_key(session.variant())).into_owned(),
            seed_fact,
            tf("board.header.time", &[("time", &format_elapsed(elapsed))]),
            tf(
                "board.header.moves",
                &[("moves", &session.moves_made().to_string())],
            ),
        ];
        let mut droppable = Vec::new();
        if let Some(text) = counters::stock_text(session) {
            droppable.push(facts.len());
            facts.push(text);
        } else if let Some(text) = counters::redeal_text(session) {
            droppable.push(facts.len());
            facts.push(text);
        }
        if !undo_allowed {
            facts.push(t("board.header.no_undo").into_owned());
            if restarts > 0 {
                let count = restarts.to_string();
                facts.push(tf("board.header.restarts", &[("count", &count)]));
            }
        }
        facts.extend(option_facts(session.variant(), session.options()));
        let first_answer = facts.len();
        let mut deal_at = None;
        let mut here_at = None;
        if let Some(text) = answers.deal {
            deal_at = Some(facts.len());
            facts.push(text);
        }
        if let Some(text) = answers.here {
            here_at = Some(facts.len());
            facts.push(text);
        }
        if first_answer < facts.len() {
            droppable.extend((first_answer..facts.len()).rev());
        }
        Self {
            facts,
            droppable,
            seed_at,
            seed_len: cells(&seed),
            seed_bytes,
            deal_at,
            here_at,
        }
    }

    fn joined_width(facts: &[&String]) -> usize {
        let separator = cells(&t(super::guidance_parts::SEPARATOR_KEY));
        facts.iter().map(|fact| cells(fact)).sum::<usize>()
            + separator * facts.len().saturating_sub(1)
    }

    fn shown(&self, indices: &[usize]) -> Vec<&String> {
        indices
            .iter()
            .filter_map(|index| self.facts.get(*index))
            .collect()
    }

    /// Adds the card size note, when there is one to show: a size that is in use goes first when
    /// the row is narrow, a fallen-back size goes last, after the stock counter and the winnable
    /// answers, so the player sees that a smaller size is shown.
    pub(super) fn with_card_size(mut self, note: Option<(String, bool)>) -> Self {
        if let Some((text, fell_back)) = note {
            if fell_back {
                self.droppable.push(self.facts.len());
            } else {
                self.droppable.insert(0, self.facts.len());
            }
            self.facts.push(text);
        }
        self
    }

    /// The facts that fit `width`: dropped first are the card size note when the chosen size is
    /// in use, then the stock counter, the answer for the position and the one for the deal; a
    /// fallen-back card size note goes last, so that the no-undo badge and the restart count
    /// stay.
    fn fitting(&self, width: usize) -> Vec<usize> {
        let mut kept: Vec<usize> = (0..self.facts.len()).collect();
        for dropped in &self.droppable {
            if Self::joined_width(&self.shown(&kept)) <= width {
                break;
            }
            kept.retain(|index| index != dropped);
        }
        kept
    }

    /// Whether `text` is among the facts the header row of `width` columns shows.
    pub(super) fn shows(&self, width: usize, text: &str) -> bool {
        self.fitting(width)
            .into_iter()
            .filter_map(|index| self.facts.get(index))
            .any(|fact| fact.as_str() == text)
    }

    /// The header row for `area`: the facts that fit, centered, the seed underlined.
    pub(super) fn row(&self, area: Rect, style: Style) -> Row {
        let width = usize::from(area.width);
        let kept = self.fitting(width);
        let shown = self.shown(&kept);
        let separator = t(super::guidance_parts::SEPARATOR_KEY);
        let total = Self::joined_width(&shown).min(width);
        let left = (width / 2).saturating_sub(total / 2);
        let mut spans = Vec::new();
        let mut offset = 0;
        let mut seed = Rect::new(area.x, area.y, 0, 1);
        let mut deal = None;
        let mut here = None;
        for (position, (fact, index)) in shown.iter().zip(&kept).enumerate() {
            if position > 0 {
                spans.push(Span::styled(separator.to_string(), style));
                offset += cells(&separator);
            }
            let rect = Rect::new(
                area.x
                    .saturating_add(u16::try_from(left + offset).unwrap_or(u16::MAX)),
                area.y,
                u16::try_from(cells(fact)).unwrap_or(u16::MAX),
                1,
            )
            .intersection(area);
            if Some(*index) == self.deal_at {
                deal = Some(rect);
            }
            if Some(*index) == self.here_at {
                here = Some(rect);
            }
            if *index == usize::from(SEED_ROW) {
                let start = u16::try_from(left + offset + self.seed_at).unwrap_or(0);
                let len = u16::try_from(self.seed_len).unwrap_or(0);
                seed = Rect::new(area.x + start, area.y, len, 1).intersection(area);
            }
            spans.extend(self.spans(*index, fact, style));
            offset += cells(fact);
        }
        let x = area.x + u16::try_from(left).unwrap_or(0);
        let rest = area.width.saturating_sub(x - area.x);
        Row {
            area: Rect::new(x, area.y, rest, 1),
            line: Line::from(spans),
            seed,
            deal,
            here,
        }
    }

    fn spans(&self, index: usize, fact: &str, style: Style) -> Vec<Span<'static>> {
        if index != usize::from(SEED_ROW) {
            return vec![Span::styled(fact.to_owned(), style)];
        }
        let (start, end) = self.seed_bytes;
        if start <= end
            && end <= fact.len()
            && fact.is_char_boundary(start)
            && fact.is_char_boundary(end)
        {
            vec![
                Span::styled(fact[..start].to_owned(), style),
                Span::styled(
                    fact[start..end].to_owned(),
                    style.add_modifier(Modifier::UNDERLINED),
                ),
                Span::styled(fact[end..].to_owned(), style),
            ]
        } else {
            vec![Span::styled(fact.to_owned(), style)]
        }
    }

    /// The facts as the lines of the `Game` box, one per fact, the seed underlined.
    pub(super) fn lines(&self, style: Style) -> Vec<Line<'static>> {
        self.facts
            .iter()
            .enumerate()
            .map(|(index, fact)| Line::from(self.spans(index, fact, style)))
            .collect()
    }

    /// The index of the chosen-deal fact and of the position fact among the facts.
    pub(super) fn answer_indices(&self) -> (Option<usize>, Option<usize>) {
        (self.deal_at, self.here_at)
    }

    /// The lines of the `Game` box of `width` columns: a work answer that does not fit wraps
    /// rather than loses its time and stop text, so the box shows all of it.
    pub(super) fn box_lines(&self, width: usize, style: Style) -> Vec<BoxLine> {
        let mut lines = Vec::new();
        for (index, fact) in self.facts.iter().enumerate() {
            let work = Some(index) == self.deal_at || Some(index) == self.here_at;
            if work && cells(fact) > width {
                for row in work_wrap(fact, width) {
                    lines.push(BoxLine {
                        fact: Some(index),
                        line: Line::styled(row, style),
                    });
                }
                continue;
            }
            lines.push(BoxLine {
                fact: Some(index),
                line: Line::from(self.spans(index, fact, style)),
            });
        }
        lines
    }

    /// The cells of the seed when the facts are the lines of a box whose text starts at `inner`.
    pub(super) fn seed_in_box(&self, inner: Rect) -> Rect {
        let start = u16::try_from(self.seed_at).unwrap_or(0);
        let len = u16::try_from(self.seed_len).unwrap_or(0);
        Rect::new(inner.x + start, inner.y + SEED_ROW, len, 1).intersection(inner)
    }
}

impl BoardScreen {
    /// The facts of the running game at `now`, with the card size note; `None` without a game.
    pub(super) fn facts(&self, now: Instant, glyphs: &Glyphs) -> Option<Facts> {
        let session = self.session.as_ref()?;
        let facts = Facts::new(
            session,
            self.elapsed(now),
            self.undo_allowed,
            self.restarts,
            self.answers(glyphs, now),
        );
        Some(facts.with_card_size(self.card_size_note()))
    }
}

#[cfg(test)]
mod tests {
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
        assert_eq!(seen.len(), 10, "options pinned: {seen:?}");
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

    #[test]
    fn a_fallen_back_card_note_is_the_last_fact_dropped() {
        let facts = crowded(FALLEN, true);
        let stock = stock_of(&facts);
        let all = width_without(&facts, &[]);
        assert!(facts.shows(all, FALLEN) && facts.shows(all, &stock));
        let one_short = all - 1;
        assert!(
            !facts.shows(one_short, &stock),
            "the stock counter goes first"
        );
        assert!(facts.shows(one_short, HERE) && facts.shows(one_short, DEAL));
        assert!(facts.shows(one_short, FALLEN));
        let without_stock = width_without(&facts, &[&stock]);
        assert!(!facts.shows(without_stock - 1, HERE));
        assert!(facts.shows(without_stock - 1, DEAL));
        assert!(facts.shows(without_stock - 1, FALLEN));
        let without_here = width_without(&facts, &[&stock, HERE]);
        assert!(!facts.shows(without_here - 1, DEAL));
        assert!(facts.shows(without_here - 1, FALLEN));
        let without_deal = width_without(&facts, &[&stock, HERE, DEAL]);
        assert!(!facts.shows(without_deal - 1, FALLEN));
        assert!(!facts.shows(0, FALLEN));
        assert!(facts.shows(0, "No undo"));
        let _ = facts.row(Rect::new(0, 0, 0, 1), Style::default());
        let _ = facts.row(Rect::new(0, 0, 10, 1), Style::default());
    }

    #[test]
    fn a_card_note_whose_size_is_in_use_still_goes_first() {
        let facts = crowded(CHOSEN, false);
        let stock = stock_of(&facts);
        let all = width_without(&facts, &[]);
        assert!(facts.shows(all, CHOSEN) && facts.shows(all, &stock));
        assert!(!facts.shows(all - 1, CHOSEN));
        assert!(facts.shows(all - 1, &stock));
        assert!(facts.shows(all - 1, HERE) && facts.shows(all - 1, DEAL));
        let without_note = width_without(&facts, &[CHOSEN]);
        assert!(!facts.shows(without_note - 1, &stock));
        assert!(facts.shows(without_note - 1, HERE));
    }
}
