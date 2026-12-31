//! Drawing of the game selection screen: the title, the search field, the grouped variants, the
//! two toggles and the key hints.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::list::Content;
use super::rows::{self, FocusItem, Row};
use super::{
    CHROME_ROWS, FOOTER_ROWS, Focus, GAP_ROWS, GameSelect, HINT_ROWS, LEGEND_ROWS, NOTE_ROWS,
    Purpose, SEARCH_ROWS, TITLE_ROWS, TOGGLE_ROWS, hints, label_of, search, toggles,
};
use crate::action::{GameSelectCommand, Nav};
use crate::i18n::{t, tf};
use crate::solver::solver_covers;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::Ground;
use crate::widgets::controls::heading::draw_screen_title;
use crate::widgets::controls::keys::{CHANGE_KEY, CHOOSE_KEY, KeyLine, NEXT_FIELD_KEY, TOGGLE_KEY};
use oxysol_core::Variant;

fn focused_heading_is_folded(rows: &[Row], focused: Option<FocusItem>) -> bool {
    let Some(FocusItem::Heading(target)) = focused else {
        return false;
    };
    rows.iter().any(|row| {
        matches!(
            row,
            Row::Heading {
                heading,
                folded: true,
                ..
            } if *heading == target
        )
    })
}

fn select_label_key(
    purpose: Purpose,
    focus: Focus,
    rows: &[Row],
    focused: Option<FocusItem>,
    filtering: bool,
    waiting: &[Variant],
) -> Option<&'static str> {
    if focus != Focus::List {
        return Some(TOGGLE_KEY);
    }
    if rows.is_empty() {
        return None;
    }
    match focused {
        Some(FocusItem::Variant(variant)) => Some(match purpose {
            Purpose::Play if waiting.contains(&variant) => crate::screens::main_menu::RESUME_KEY,
            Purpose::Play => crate::screens::main_menu::PLAY_KEY,
            Purpose::BeforeSeed => "menu.footer.seed_options",
        }),
        Some(FocusItem::Heading(_)) if filtering => None,
        Some(FocusItem::Heading(_)) => Some(if focused_heading_is_folded(rows, focused) {
            "menu.footer.unfold"
        } else {
            "menu.footer.fold"
        }),
        None => None,
    }
}

impl GameSelect {
    fn title(&self) -> String {
        match (self.seed, self.purpose) {
            (Some(seed), _) => tf("menu.select_seed", &[("seed", &seed.to_string())]),
            (None, Purpose::BeforeSeed) => t("menu.seed.choose_game").into_owned(),
            (None, Purpose::Play) => t("common.select.title").into_owned(),
        }
    }

    fn hint_line(&self, rows: &[Row], ctx: &ViewCtx<'_>) -> String {
        if self.focus != Focus::List {
            return String::new();
        }
        match self.list.focused_item(rows, &ctx.settings.favourites) {
            Some(FocusItem::Variant(variant)) => hints::hint_text(variant),
            Some(FocusItem::Heading(_)) if !self.captures_text() && !ctx.keys_covered => {
                t("menu.heading_hint").into_owned()
            }
            Some(FocusItem::Heading(_)) | None => String::new(),
        }
    }

    /// The keys that no button and no switch names.
    fn key_line(&self, rows: &[Row], filtering: bool, ctx: &ViewCtx<'_>) -> KeyLine {
        let focused = self.list.focused_item(rows, &ctx.settings.favourites);
        let on_list = self.focus == Focus::List;
        let mut line = KeyLine::default();
        if !on_list {
            line = line.several(&[Nav::Left, Nav::Right], &t(CHANGE_KEY));
        } else if rows.iter().filter(|row| row.is_focusable()).count() > 1 {
            line = line.several(&[Nav::Up, Nav::Down], &t(CHOOSE_KEY));
        }
        line = line.may_drop().one(Nav::FocusNext, &t(NEXT_FIELD_KEY));
        if let Some(label) = select_label_key(
            self.purpose,
            self.focus,
            rows,
            focused,
            filtering,
            ctx.waiting_games,
        ) {
            line = line.one(Nav::Select, &t(label));
        }
        let typing = self.captures_text();
        if on_list && matches!(focused, Some(FocusItem::Variant(_))) {
            let favourite = GameSelectCommand::ToggleFavourite;
            let label = t("menu.footer.favorite");
            line = if typing {
                line.one_beside_text(favourite, &label)
            } else {
                line.one(favourite, &label)
            };
        }
        let back = if self.searching() {
            "menu.footer.clear"
        } else {
            Nav::Back.label_key()
        };
        let line = line.one(Nav::Back, &t(back));
        let help = t(Nav::Help.label_key());
        if typing {
            line.one_beside_text(Nav::Help, &help)
        } else {
            line.one(Nav::Help, &help)
        }
    }

    fn draw_list(&mut self, frame: &mut Frame, area: Rect, rows: &[Row], ctx: &ViewCtx<'_>) {
        if rows.is_empty() {
            self.list.clear_layout();
            search::draw_no_match(frame, area, self.query(), ctx);
            return;
        }
        let winnable = self.offers_winnable() && ctx.settings.winnable_only;
        let options = ctx.settings.game_options;
        let label = |variant: Variant| label_of(variant, winnable, options);
        let content = Content {
            rows,
            favourites: &ctx.settings.favourites,
            waiting: ctx.waiting_games,
            label_of: &label,
        };
        self.list
            .draw(frame, area, &content, self.stop_highlight(Focus::List), ctx);
    }

    /// Draws the title, the search field, the grouped variants, the two toggles and the key hints.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let filtering = !self.query().trim().is_empty();
        let rows = rows::build(
            self.catalog,
            &ctx.settings.favourites,
            &ctx.settings.folded_families,
            self.query(),
        );
        let room = area.height.saturating_sub(CHROME_ROWS).max(1);
        let layout_rows = if filtering {
            rows::layout_len(
                self.catalog,
                &ctx.settings.favourites,
                &ctx.settings.folded_families,
            )
        } else {
            rows.len()
        };
        let list_height = u16::try_from(layout_rows)
            .unwrap_or(u16::MAX)
            .clamp(1, room);
        let [
            title_area,
            _,
            _,
            search_area,
            legend_area,
            _,
            list_area,
            _,
            hint_area,
            _,
            undo_area,
            winnable_area,
            note_area,
            _,
            footer_area,
        ] = Layout::vertical([
            Constraint::Length(TITLE_ROWS),
            Constraint::Length(GAP_ROWS),
            Constraint::Fill(1),
            Constraint::Length(SEARCH_ROWS),
            Constraint::Length(LEGEND_ROWS),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(list_height),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(HINT_ROWS),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(TOGGLE_ROWS),
            Constraint::Length(TOGGLE_ROWS),
            Constraint::Length(NOTE_ROWS),
            Constraint::Fill(2),
            Constraint::Length(FOOTER_ROWS),
        ])
        .areas(area);
        draw_screen_title(frame, title_area, &self.title(), ctx);
        self.search_area = search::draw_field(
            frame,
            search_area,
            self.search.as_deref(),
            self.captures_text(),
            ctx,
        );
        search::draw_legend(frame, legend_area, ctx);
        self.draw_list(frame, list_area, &rows, ctx);
        let hint = Line::styled(
            self.hint_line(&rows, ctx),
            ctx.theme.style(Token::TextMuted, Token::Background),
        );
        frame.render_widget(Paragraph::new(hint).alignment(Alignment::Center), hint_area);
        let offers_winnable = self.offers_winnable();
        self.toggle = toggles::draw_undo(
            frame,
            undo_area,
            self.stop_highlight(Focus::Undo),
            self.captures_text(),
            ctx,
        );
        self.winnable = if offers_winnable {
            toggles::draw_winnable(
                frame,
                winnable_area,
                self.stop_highlight(Focus::Winnable),
                self.captures_text(),
                ctx,
            )
        } else {
            toggles::SwitchHits::default()
        };
        let focused_variant = match self.list.focused_item(&rows, &ctx.settings.favourites) {
            Some(FocusItem::Variant(variant)) => Some(variant),
            Some(FocusItem::Heading(_)) | None => None,
        };
        let note = if offers_winnable
            && ctx.settings.winnable_only
            && focused_variant
                .is_some_and(|variant| !solver_covers(variant, ctx.settings.game_options))
        {
            t("menu.winnable.no_search_hint").into_owned()
        } else {
            String::new()
        };
        let muted = ctx.theme.style(Token::TextMuted, Token::Background);
        frame.render_widget(
            Paragraph::new(Line::styled(note, muted)).alignment(Alignment::Center),
            note_area,
        );
        self.footer =
            self.key_line(&rows, filtering, ctx)
                .draw(frame, footer_area, Ground::Screen, ctx);
        #[cfg(feature = "dev")]
        crate::trace::record(
            crate::trace::TraceEntry::new(
                crate::trace::TraceRole::Pane,
                area,
                area.width,
                !self.other_pane_focused
                    && (self.focus != Focus::List
                        || self.search.is_some()
                        || !rows.is_empty()
                        || self
                            .list
                            .focused_item(&rows, &ctx.settings.favourites)
                            .is_some()),
            )
            .with_tag("game_select"),
        );
    }
}
