//! Seasonal pictures beside the main-menu logo while a season is active. When two seasons are on at
//! once, the last one turned on supplies the pictures, matching the theme and card back rule.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::card_style::SeasonPictures;
use crate::glyphs::GlyphMode;
use crate::screens::ViewCtx;
use crate::settings::seasons::{SEASONS, Season, Seasons};
use crate::text::columns_of;
use crate::theme::Token;

/// Empty columns between two neighbouring season pictures in a strip.
pub(super) const PICTURE_GAP: &str = "  ";
/// Empty columns between the logo and each flanking picture strip.
const LOGO_SIDE_GAP: u16 = 4;
/// Minimum empty columns kept between a flanking strip and the outer screen edge.
const OUTER_EDGE_MARGIN: u16 = 1;
/// Rows reserved at the top-left corner for the closed language picker.
const PICKER_ROWS: u16 = 2;

/// The left and right picture strips to draw beside the logo for `seasons`, taking the season
/// turned on last.
pub(super) fn logo_flanks(
    seasons: &Seasons,
    list: &[Season],
    mode: GlyphMode,
) -> Option<(String, String)> {
    let season = seasons.active_last(list)?;
    let store = SeasonPictures::embedded();
    let pics: Vec<&str> = season
        .pictures
        .iter()
        .filter_map(|key| store.get(key, mode))
        .collect();
    if pics.is_empty() {
        return None;
    }
    let split = pics.len() / 2;
    let left = if split == 0 {
        pics[0].to_owned()
    } else {
        pics[..split].join(PICTURE_GAP)
    };
    let right = pics[split..].join(PICTURE_GAP);
    Some((left, right))
}

/// Draws the active season's pictures on the middle row of `logo_area`, symmetrically to the left
/// and right of the centred logo of width `logo_width`, when they fit without touching the edges or
/// the language picker.
pub(super) fn draw_beside_logo(
    frame: &mut Frame,
    area: Rect,
    logo_area: Rect,
    logo_width: u16,
    ctx: &ViewCtx<'_>,
) {
    let Some((left, right)) = logo_flanks(&ctx.settings.seasons, SEASONS, ctx.glyphs.mode()) else {
        return;
    };
    let row_y = logo_area.y.saturating_add(logo_area.height / 2);
    if row_y < area.y.saturating_add(PICKER_ROWS) || row_y >= area.bottom() {
        return;
    }
    let logo_left = logo_area
        .x
        .saturating_add(logo_area.width.saturating_sub(logo_width) / 2);
    let logo_right = logo_left.saturating_add(logo_width);
    let left_w = columns_of(&left);
    let right_w = columns_of(&right);
    let left_x = logo_left.saturating_sub(LOGO_SIDE_GAP.saturating_add(left_w));
    let right_x = logo_right.saturating_add(LOGO_SIDE_GAP);
    let left_fits = left_w > 0
        && logo_left
            >= area
                .x
                .saturating_add(OUTER_EDGE_MARGIN + LOGO_SIDE_GAP + left_w);
    let right_fits =
        right_w > 0 && right_x.saturating_add(right_w + OUTER_EDGE_MARGIN) <= area.right();
    if !(left_fits && right_fits) {
        return;
    }
    let style = ctx.theme.style(Token::Accent, Token::Background);
    frame.render_widget(
        Paragraph::new(Line::styled(left, style)),
        Rect::new(left_x, row_y, left_w, 1),
    );
    frame.render_widget(
        Paragraph::new(Line::styled(right, style)),
        Rect::new(right_x, row_y, right_w, 1),
    );
}
