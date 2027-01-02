//! The controls strip under the board: two rows as wide as the board. `Now:` says what is focused,
//! carried or hinted, with the last event (or an active notice when there is no event)
//! right-aligned at its right end in the Success or Error token; `Do:` lists the actions of this
//! exact state with their keys, with clickable parts as mouse buttons. `Now:` holds no buttons:
//! when `Do:` is narrow, its hints with the least priority are dropped (see `priority.rs`), never
//! moved to the `Now:` row.

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};

use super::guidance::Guidance;
use super::status::{Event, Tone, fit_notice};
use crate::action::Action;
use crate::i18n::tf;
use crate::layout::text_row;
use crate::text::{clip, clip_start, columns_of, width as text_width};
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::footer::{self, FooterMap};

/// Longest event text (including the 2-cell status sign), in columns.
const EVENT_WIDTH: usize = 42;

/// The buttons of the controls strip as drawn last: only the `Do:` row has any. The event text
/// is a click target while it names active solver work.
#[derive(Debug, Default)]
pub(super) struct Buttons {
    pub do_row: FooterMap,
    pub event: Option<Rect>,
}

impl Buttons {
    /// The action of the button under `cell`, if any.
    pub(super) fn action_at(&self, cell: (u16, u16)) -> Option<Action> {
        self.do_row.action_at(cell)
    }
}

/// Smallest part of the file name kept when even the date tail does not fit.
const MIN_FILE_TAIL: usize = 6;

fn clip_export(event: &Event, room: usize, unicode: bool) -> String {
    let text = &event.text;
    if text_width(text) <= room {
        return text.to_owned();
    }
    let Some(span) = event.path.as_ref() else {
        return clip_start(text, room, unicode);
    };
    let (Some(prefix), Some(path), Some(suffix)) = (
        text.get(..span.start),
        text.get(span.clone()),
        text.get(span.end..),
    ) else {
        return clip_start(text, room, unicode);
    };
    if let Some(folder_text) = &event.folder_text
        && text_width(folder_text) <= room
    {
        return folder_text.clone();
    }
    let Some((folder, file)) = path.rsplit_once('/') else {
        return clip_start(text, room, unicode);
    };
    let ellipsis = if unicode { "\u{2026}" } else { "..." };
    let last = folder.rsplit('/').next().unwrap_or(folder);
    let folded = if folder == last {
        format!("{folder}/")
    } else if folder.starts_with("~/") {
        format!("~/{ellipsis}/{last}/")
    } else {
        format!("{ellipsis}/{last}/")
    };
    let prefix_fixed = text_width(prefix) + text_width(&folded) + text_width(suffix);
    let bare_fixed = text_width(&folded) + text_width(suffix);
    let prefix_budget = room.saturating_sub(prefix_fixed);
    let bare_budget = room.saturating_sub(bare_fixed);
    let (head, budget) = if prefix_budget >= MIN_FILE_TAIL {
        (prefix, prefix_budget)
    } else if bare_budget >= MIN_FILE_TAIL {
        ("", bare_budget)
    } else {
        return clip_start(text, room, unicode);
    };
    format!(
        "{head}{folded}{}{suffix}",
        clip_start(file, budget, unicode)
    )
}

fn event_token(tone: Tone) -> Token {
    match tone {
        Tone::Success => Token::Success,
        Tone::Error => Token::Error,
    }
}

fn event_sign(tone: Tone, unicode: bool) -> &'static str {
    match (tone, unicode) {
        (Tone::Success, true) => "√ ",
        (Tone::Success, false) => "+ ",
        (Tone::Error, true) => "× ",
        (Tone::Error, false) => "x ",
    }
}

fn fit_event_text(event: &Event, room: usize, unicode: bool) -> String {
    if event.from_end {
        return clip_export(event, room, unicode);
    }
    if text_width(&event.text) <= room {
        return event.text.clone();
    }
    for candidate in &event.shorter {
        if text_width(candidate) <= room {
            return candidate.clone();
        }
    }
    clip(&event.text, room)
}

fn draw_now(
    frame: &mut Frame,
    area: Rect,
    guidance: &Guidance,
    event: Option<&Event>,
    ctx: &ViewCtx<'_>,
) -> Option<Rect> {
    let width = usize::from(area.width);
    let base_budget = EVENT_WIDTH.min(width / 2);
    let budget = if event.is_some_and(|event| event.path.is_some() || !event.shorter.is_empty()) {
        width
            .saturating_sub(text_width(&guidance.now_line(width)))
            .saturating_sub(1)
            .max(base_budget)
    } else {
        base_budget
    };
    let shortest_body = guidance.shorter.last().unwrap_or(&guidance.now);
    let min_now = text_width(&tf(
        super::guidance_parts::NOW_KEY,
        &[("text", shortest_body)],
    ));
    let shown = event
        .map(|event| {
            let sign = event_sign(event.tone, ctx.glyphs.unicode);
            let room = budget.saturating_sub(text_width(sign));
            let body = fit_event_text(event, room, ctx.glyphs.unicode);
            (format!("{sign}{body}"), event.tone)
        })
        .or_else(|| {
            ctx.notice
                .and_then(|notice| fit_notice(width, budget, min_now, notice, ctx.glyphs.unicode))
                .map(|text| (text, Tone::Success))
        });
    let event_width = shown.as_ref().map_or(0, |(text, _)| text_width(text) + 2);
    let now = guidance.now_line(width.saturating_sub(event_width).saturating_sub(1));
    let theme = ctx.theme;
    frame.render_widget(
        Paragraph::new(Line::styled(now, theme.style(Token::Text, Token::Surface))),
        area,
    );
    let mut event_rect = None;
    if let Some((text, tone)) = shown {
        let columns = columns_of(&text).min(area.width);
        let x = area
            .x
            .saturating_add(area.width.saturating_sub(columns + 1));
        event_rect = Some(Rect::new(x, area.y, columns, 1));
        let style = theme.style(event_token(tone), Token::Surface);
        let padded = Rect {
            width: area.width.saturating_sub(1),
            ..area
        };
        frame.render_widget(
            Paragraph::new(Line::styled(text, style)).alignment(Alignment::Right),
            padded,
        );
    }
    #[cfg(feature = "dev")]
    crate::trace::record(
        crate::trace::TraceEntry::new(
            crate::trace::TraceRole::Status,
            area,
            u16::try_from(min_now.saturating_add(event_width)).unwrap_or(u16::MAX),
            false,
        )
        .with_tag("now_row"),
    );
    event_rect
}

/// Draws the `Do:` row as buttons and returns them. The entries that fit are the ones the row
/// shows; the rest are dropped by [`Guidance::do_segments`]. Beside a panel at its right the text
/// keeps the last cell of the row free; at the edge of the screen it may use the whole row. Under a
/// window that takes the keys the row stays empty.
fn draw_do(buf: &mut Buffer, area: Rect, guidance: &Guidance, ctx: &ViewCtx<'_>) -> FooterMap {
    if ctx.keys_covered {
        return FooterMap::default();
    }
    let gap = u16::from(area.right() < buf.area.right());
    let text_area = Rect {
        width: area.width.saturating_sub(gap),
        ..area
    };
    let segments = guidance.do_segments(usize::from(text_area.width));
    let surface = ctx.theme.style(Token::Text, Token::Surface);
    footer::draw_to(buf, text_area, &segments, Alignment::Left, surface, ctx)
}

/// Draws the two rows and returns their buttons. Their background fills them from edge to edge,
/// their text keeps free the cells [`text_row`] names and the last cell before a panel. Without
/// guidance (no game, or the board is covered) they stay empty.
pub(super) fn draw(
    frame: &mut Frame,
    now: Rect,
    possible: Rect,
    guidance: Option<&Guidance>,
    event: Option<&Event>,
    ctx: &ViewCtx<'_>,
) -> Buttons {
    let surface = ctx.theme.style(Token::Text, Token::Surface);
    frame.render_widget(Block::new().style(surface), now);
    frame.render_widget(Block::new().style(surface), possible);
    let Some(guidance) = guidance else {
        return Buttons::default();
    };
    let event_rect = draw_now(frame, text_row(now), guidance, event, ctx);
    let do_row = draw_do(frame.buffer_mut(), text_row(possible), guidance, ctx);
    Buttons {
        do_row,
        event: event_rect,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_signs_are_present_in_unicode_and_ascii() {
        assert_eq!(event_sign(Tone::Success, true), "√ ");
        assert_eq!(event_sign(Tone::Error, true), "× ");
        assert_eq!(event_sign(Tone::Success, false), "+ ");
        assert_eq!(event_sign(Tone::Error, false), "x ");
    }

    fn exported(text: &str, path: &str, folder_text: Option<&str>) -> Event {
        let start = text.find(path).unwrap_or_default();
        Event {
            text: text.to_owned(),
            shorter: Vec::new(),
            tone: Tone::Success,
            from_end: true,
            path: Some(start..start + path.len()),
            folder_text: folder_text.map(str::to_owned),
        }
    }

    #[test]
    fn move_event_falls_back_to_shorter_pile_names_when_narrow() {
        let event = Event {
            text: "Moved: seven of hearts (Tableau 4 -> Tableau 1)".to_owned(),
            shorter: vec!["Moved: seven of hearts (T4 -> T1)".to_owned()],
            tone: Tone::Success,
            from_end: false,
            path: None,
            folder_text: None,
        };
        assert_eq!(fit_event_text(&event, 60, true), event.text);
        assert_eq!(
            fit_event_text(&event, 40, true),
            "Moved: seven of hearts (T4 -> T1)"
        );
    }

    #[test]
    fn an_export_path_keeps_the_full_path_then_the_whole_folder_then_folds_it() {
        let path = "~/AppData/Roaming/oXyFlow/oXySol/snapshots/klondike_one-20261212-101530.json";
        let text = format!("Saved {path}");
        let folder = "Saved in ~/AppData/Roaming/oXyFlow/oXySol/snapshots";
        let event = exported(&text, path, Some(folder));
        assert_eq!(clip_export(&event, 90, true), text);
        assert_eq!(clip_export(&event, 60, true), folder);
        let folded = clip_export(&event, 40, true);
        assert!(
            folded.starts_with("Saved ~/\u{2026}/snapshots/"),
            "{folded}"
        );
        assert!(folded.contains('\u{2026}'), "{folded}");
        assert!(folded.chars().count() <= 40, "{folded}");
        let ascii = clip_export(&event, 40, false);
        assert!(ascii.starts_with("Saved ~/.../snapshots/"), "{ascii}");
        assert!(ascii.contains("..."), "{ascii}");
        assert!(ascii.is_ascii(), "{ascii}");
    }
}
