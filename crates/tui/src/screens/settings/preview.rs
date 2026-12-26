//! The live preview pane of the settings screen: one face-down card and three face-up cards (the
//! focused card, a carried card where there is room, and a drop target), drawn on the table of the theme by the card
//! widget and framed by the aura painter of the board, so every look setting shows at once.

use oxysol_core::{Card, CardId, PileRef, Rank, Suit};
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};

use super::plan::{
    CARDS, PANE_LABEL_ROWS, PANE_TITLE_ROWS, Pane, card_gap, cards_in, content_rows, content_width,
};
use crate::i18n::t;
use crate::layout::{BoardGeometry, CardSize, InterfaceSize, PileGeometry};
use crate::screens::ViewCtx;
use crate::text::take_cells;
use crate::theme::{Token, table_feel};
use crate::widgets::aura;
use crate::widgets::card::{self, Face, Mark};
use crate::widgets::pile::{CardPos, Marks};

const FOCUS_CARD: Card = Card {
    id: CardId(0),
    suit: Suit::Hearts,
    rank: Rank::Queen,
};
const CARRIED_CARD: Card = Card {
    id: CardId(1),
    suit: Suit::Spades,
    rank: Rank::Jack,
};
const TARGET_CARD: Card = Card {
    id: CardId(2),
    suit: Suit::Diamonds,
    rank: Rank::King,
};

const BACK: u8 = 0;
const FOCUS: u8 = 1;
const CARRIED: u8 = 2;
const TARGET: u8 = 3;

/// The cards of a pane that holds `cards` cards, left to right.
const fn slots(cards: u16) -> &'static [u8] {
    if cards < CARDS {
        &[BACK, FOCUS, TARGET]
    } else {
        &[BACK, FOCUS, CARRIED, TARGET]
    }
}

const fn label_key(slot: u8) -> &'static str {
    match slot {
        BACK => "settings.pane.back",
        FOCUS => "settings.pane.focus",
        CARRIED => "settings.pane.carried",
        _ => "settings.pane.target",
    }
}

fn pile(slot: u8) -> PileRef {
    PileRef::Tableau(slot)
}

fn face_and_mark(slot: u8, ctx: &ViewCtx<'_>) -> (Face, Mark) {
    match slot {
        BACK => (Face::Down, Mark::default()),
        FOCUS => (
            Face::Up(FOCUS_CARD),
            Mark {
                focus: true,
                ..Mark::default()
            },
        ),
        CARRIED => (
            Face::Up(CARRIED_CARD),
            Mark {
                selected: true,
                ..Mark::default()
            },
        ),
        _ => (
            Face::Up(TARGET_CARD),
            Mark {
                target: ctx.settings.target_marks,
                ..Mark::default()
            },
        ),
    }
}

/// The largest card size the player's card-size setting allows that the pane holds.
pub(super) fn card_size(area: Rect, rings: u16, ctx: &ViewCtx<'_>) -> CardSize {
    CardSize::largest_fit_within(ctx.settings.card_size.size(), |size| {
        content_width(cards_in(area.width), size, rings) <= area.width
            && content_rows(size, rings) <= area.height
    })
}

/// Every card of the pane with its slot.
fn card_rects(area: Rect, size: CardSize, rings: u16) -> Vec<(u8, Rect)> {
    let cards = cards_in(area.width);
    let gap = card_gap(rings);
    let used_width = content_width(cards, size, rings);
    let used_rows = content_rows(size, rings);
    let left = area.x + area.width.saturating_sub(used_width) / 2 + rings;
    let top = area.y + PANE_TITLE_ROWS + area.height.saturating_sub(used_rows) / 2 + rings;
    slots(cards)
        .iter()
        .zip((left..).step_by(usize::from(size.width + gap)))
        .map(|(slot, x)| (*slot, Rect::new(x, top, size.width, size.height)))
        .collect()
}

fn geometry(rects: &[(u8, Rect)], size: CardSize, scale: InterfaceSize) -> BoardGeometry {
    let piles = rects
        .iter()
        .map(|(slot, rect)| PileGeometry {
            pile: pile(*slot),
            slot: *rect,
            area: *rect,
            cards: vec![*rect],
            collapsed: 0,
        })
        .collect();
    BoardGeometry {
        card: size,
        scale,
        piles,
        redeal: None,
        #[cfg(feature = "dev")]
        whole: Vec::new(),
    }
}

fn marks() -> Marks {
    Marks {
        focus: Some(CardPos {
            pile: pile(FOCUS),
            index: 0,
        }),
        selected: Some(CardPos {
            pile: pile(CARRIED),
            index: 0,
        }),
        targets: vec![pile(TARGET)],
        ..Marks::default()
    }
}

fn truncated(text: &str, width: u16) -> String {
    take_cells(text, usize::from(width)).to_owned()
}

fn draw_labels(
    frame: &mut Frame,
    (area, rects): (Rect, &[(u8, Rect)]),
    rings: u16,
    ctx: &ViewCtx<'_>,
) {
    let style = ctx.theme.style(Token::TableText, Token::Table);
    let slot = rects.first().map_or(0, |(_, rect)| rect.width) + card_gap(rings);
    for (card, rect) in rects {
        let x = (rect.x + rect.width / 2)
            .saturating_sub(slot / 2)
            .max(area.x);
        let width = slot.min(area.right().saturating_sub(x));
        let area = Rect::new(x, rect.bottom() + rings, width, PANE_LABEL_ROWS);
        let text = truncated(&t(label_key(*card)), slot);
        frame.render_widget(
            Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
            area,
        );
    }
}

/// Draws the pane into `area`: its title, the cards with their auras, and a label under each.
pub(super) fn draw(frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
    let vision = ctx.theme.with_color_vision(ctx.settings.color_vision);
    let felt = vision.with_table(ctx.settings.table_colour);
    let view = ViewCtx {
        theme: &felt,
        ..*ctx
    };
    let table = view.theme.style(Token::TableText, Token::Table);
    frame.render_widget(Block::new().style(table), area);
    let title = Line::styled(t("settings.pane.title").into_owned(), table);
    frame.render_widget(
        Paragraph::new(title).alignment(Alignment::Center),
        Rect::new(area.x, area.y, area.width, PANE_TITLE_ROWS),
    );
    table_feel::draw(
        frame.buffer_mut(),
        area,
        view.theme,
        view.settings.table_feel,
        view.glyphs.unicode,
    );
    let rings = view.settings.aura_size.rings();
    let size = card_size(area, rings, &view);
    let rects = card_rects(area, size, rings);
    for (slot, rect) in &rects {
        let (face, mark) = face_and_mark(*slot, &view);
        card::draw(frame.buffer_mut(), *rect, face, mark, None, &view);
    }
    aura::draw(
        frame.buffer_mut(),
        area,
        &geometry(&rects, size, view.settings.interface_size),
        &marks(),
        &view,
    );
    draw_labels(frame, (area, &rects), rings, &view);
}

/// Draws the note that the window is too small for the pane, when `pane` says it is not drawn.
pub(super) fn draw_hidden_note(frame: &mut Frame, area: Rect, pane: Pane, ctx: &ViewCtx<'_>) {
    if pane != Pane::Hidden {
        return;
    }
    let style = ctx.theme.style(Token::TextMuted, Token::Background);
    let text = Line::styled(t("settings.pane.hidden").into_owned(), style);
    frame.render_widget(Paragraph::new(text).alignment(Alignment::Center), area);
}
