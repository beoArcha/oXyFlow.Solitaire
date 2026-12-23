//! The framed title of a side panel: the whole title while it fits, else the bare name with the
//! key alone, shortened only in the name when even that needs too much room.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::symbols::border;
use ratatui::text::Line;
use ratatui::widgets::{Block, Widget};

use super::{ASCII_BORDER, SIDE};
use crate::screens::ViewCtx;
use crate::theme::Token;
use crate::widgets::text::{clip, width};

fn border_set(ctx: &ViewCtx<'_>) -> border::Set<'static> {
    if ctx.glyphs.unicode {
        border::PLAIN
    } else {
        ASCII_BORDER
    }
}

fn short_title(name: &str, key: &str) -> String {
    format!("{name} ({key})")
}

/// Columns the title needs to keep its name and key whole in `columns` cells.
#[cfg(feature = "dev")]
fn wanted_columns(full: &str, name: &str, key: &str, columns: usize) -> u16 {
    if width(full) <= columns {
        crate::widgets::text::columns_of(full)
    } else {
        crate::widgets::text::columns_of(&short_title(name, key))
    }
}

fn title_text(full: &str, name: &str, key: &str, columns: usize) -> String {
    if width(full) <= columns {
        return full.to_owned();
    }
    let suffix = format!(" ({key})");
    if width(&suffix) > columns {
        return if width(key) <= columns {
            key.to_owned()
        } else {
            String::new()
        };
    }
    let short = short_title(name, key);
    if width(&short) <= columns {
        return short;
    }
    let room = columns.saturating_sub(width(&suffix));
    format!("{}{suffix}", clip(name, room))
}

/// Draws the frame of a side panel with its title in the top border.
pub(in crate::widgets) fn draw_titled_frame(
    buf: &mut Buffer,
    area: Rect,
    full: &str,
    name: &str,
    key: &str,
    ctx: &ViewCtx<'_>,
) {
    let columns = usize::from(area.width.saturating_sub(SIDE * 2));
    let title = title_text(full, name, key, columns);
    #[cfg(feature = "dev")]
    crate::headless::trace::record_text(
        "panel_title",
        Rect::new(
            area.x + SIDE,
            area.y,
            area.width.saturating_sub(SIDE * 2),
            1,
        ),
        wanted_columns(full, name, key, columns),
    );
    Block::bordered()
        .border_set(border_set(ctx))
        .border_style(ctx.theme.style(Token::Border, Token::Surface))
        .title(Line::styled(
            format!(" {title} "),
            ctx.theme
                .style(Token::Accent, Token::Surface)
                .add_modifier(Modifier::BOLD),
        ))
        .style(ctx.theme.style(Token::Text, Token::Surface))
        .render(area, buf);
}

#[cfg(test)]
mod tests {
    use super::title_text;

    #[test]
    fn a_title_keeps_its_whole_text_while_it_fits() {
        assert_eq!(
            title_text("Possible moves (v: hide)", "Possible moves", "v", 24),
            "Possible moves (v: hide)"
        );
    }

    #[test]
    fn a_narrow_title_shows_the_name_and_the_key_alone() {
        assert_eq!(
            title_text("Possible moves (v: hide)", "Possible moves", "v", 22),
            "Possible moves (v)"
        );
    }

    #[cfg(feature = "dev")]
    #[test]
    fn a_shortened_name_wants_more_columns_than_the_title_has() {
        let wanted = |columns| {
            super::wanted_columns("Possible moves (v: hide)", "Possible moves", "v", columns)
        };

        assert_eq!([wanted(24), wanted(22), wanted(12)], [24, 18, 18]);
    }

    #[test]
    fn a_title_that_still_does_not_fit_shortens_only_the_name() {
        assert_eq!(
            title_text("Possible moves (v: hide)", "Possible moves", "v", 12),
            "Possi... (v)"
        );
    }
}
