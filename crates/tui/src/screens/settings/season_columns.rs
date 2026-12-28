//! Where the days, the button and the choice of the season rows stand, how they are written and
//! where a click finds them.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::options::{Field, SeasonField};
use super::season_rows::button_text;
use super::season_text::days_text;
use super::values::ARROWS_FRAMING;
use crate::i18n::t;
use crate::screens::ViewCtx;
use crate::settings::Settings;
use crate::settings::seasons::{Season, SeasonStart};
use crate::text::{columns_of, width as text_width};
use crate::theme::Token;

/// Free columns between the days, the button and the choice.
const GAP: usize = 2;
/// Columns of a focus arrow and the space beside it.
const ARROW_COLUMNS: usize = ARROWS_FRAMING as usize / 2;
const NOW_KEY: &str = "settings.seasons.now";
const BEGINS_KEY: &str = "settings.seasons.begins";

/// The columns of the season rows of a tab, so the days, the buttons and the choices stand one
/// under another.
#[derive(Debug, Clone, Copy)]
pub(super) struct Columns {
    days: usize,
    switch: usize,
    choice: usize,
}

/// The cells of the two controls of a drawn season row.
pub(super) struct Controls {
    pub switch: Rect,
    pub choice: Rect,
}

fn widest(texts: impl Iterator<Item = String>) -> usize {
    texts
        .map(|text| text_width(&text))
        .max()
        .unwrap_or_default()
}

fn padded(text: &str, columns: usize) -> String {
    let free = columns.saturating_sub(text_width(text));
    format!("{text}{}", " ".repeat(free))
}

impl Columns {
    pub(super) fn of(fields: &[Field]) -> Self {
        let days = widest(fields.iter().filter_map(|field| {
            if let Field::Season(SeasonField::One(season)) = field {
                Some(days_text(season))
            } else {
                None
            }
        }));
        let switch = widest([button_text(true), button_text(false), t(NOW_KEY).into()].into_iter());
        let choices = SeasonStart::ALL.map(|start| t(start.label_key()).into_owned());
        let choice = widest(choices.into_iter()) + 2 * ARROW_COLUMNS;
        Self {
            days,
            switch,
            choice: choice.max(ARROW_COLUMNS + text_width(&t(BEGINS_KEY))),
        }
    }

    /// The columns of a whole value: the days, the button and the choice.
    pub(super) fn value_width(self) -> u16 {
        u16::try_from(self.choice_at() + self.choice).unwrap_or(u16::MAX)
    }

    const fn switch_at(self) -> usize {
        self.days + GAP
    }

    const fn choice_at(self) -> usize {
        self.switch_at() + self.switch + GAP
    }

    /// The value of the row of `season`; `arrows` frame the choice of the focused row.
    pub(super) fn value(
        self,
        season: &Season,
        settings: &Settings,
        arrows: Option<(&str, &str)>,
    ) -> String {
        let choice = t(settings.seasons.start(season).label_key());
        let choice = match arrows {
            Some((left, right)) => format!("{left} {choice} {right}"),
            None => format!("{}{choice}", " ".repeat(ARROW_COLUMNS)),
        };
        let gap = " ".repeat(GAP);
        let days = padded(&days_text(season), self.days);
        let button = padded(&button_text(settings.seasons.is_on(season)), self.switch);
        format!("{days}{gap}{button}{gap}{choice}")
    }

    /// The names of the two controls, over a value.
    fn names(self) -> String {
        let before = " ".repeat(self.switch_at());
        let now = padded(&t(NOW_KEY), self.switch + GAP + ARROW_COLUMNS);
        format!("{before}{now}{}", t(BEGINS_KEY))
    }

    /// The controls of `season` in a value drawn in `area`.
    pub(super) fn controls(self, season: &Season, settings: &Settings, area: Rect) -> Controls {
        let place = |at: usize, columns: usize| {
            let at = u16::try_from(at).unwrap_or(u16::MAX);
            let columns = u16::try_from(columns).unwrap_or(u16::MAX);
            Rect::new(area.x.saturating_add(at), area.y, columns, 1).intersection(area)
        };
        let button = button_text(settings.seasons.is_on(season));
        Controls {
            switch: place(self.switch_at(), text_width(&button)),
            choice: place(self.choice_at(), self.choice),
        }
    }
}

/// Draws the names of the two controls in a heading line; `area` begins where the values do.
pub(super) fn draw_names(frame: &mut Frame, area: Rect, fields: &[Field], ctx: &ViewCtx<'_>) {
    let style = ctx.theme.style(Token::TextMuted, Token::Background);
    let names = Columns::of(fields).names();
    let width = columns_of(&names).min(area.width);
    let blank = u16::try_from(names.len() - names.trim_start().len()).unwrap_or(u16::MAX);
    let area = Rect::new(
        area.x.saturating_add(blank),
        area.y,
        width.saturating_sub(blank),
        1,
    );
    frame.render_widget(
        Paragraph::new(Line::styled(names.trim_start().to_owned(), style)),
        area,
    );
}
