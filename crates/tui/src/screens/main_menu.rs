//! The main menu: Resume (when a save exists), the new-game entries, Statistics, Settings, How to play, Help and Quit,
//! and the language selector in the top-left corner (first in the Tab order, before the items).
//! "New game from seed" chooses the game first, then its seed on the seed screen (typed, or one of the
//! curated levels); the menu keeps that flow to itself and returns the chosen seed in `Effect::Start`.
//! `--seed` opens the games dealt from that seed directly (`Stage::Games` with `Purpose::Play`).

mod banner;
mod items;
mod resume;
mod seed;
mod seed_levels;
mod seed_played;
mod seed_screen;
mod stages;

#[cfg(feature = "dev")]
use oxysol_core::Variant;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use self::banner::{Banner, BannerButton};
use self::items::{Activation, Entry, entries};
use self::seed_played::Played;
use self::seed_screen::SeedScreen;
use super::focus::tab_forward;
use super::game_select::GameSelect;
#[cfg(feature = "dev")]
use super::game_select::Purpose;
use super::{Effect, ViewCtx};
use crate::action::Action;
use crate::app::{Modal, Screen, Zone};
use crate::i18n::{Locale, t, tf};
use crate::mouse::wheel_action;
#[cfg(feature = "dev")]
use crate::settings::GameGroup;
use crate::settings::Settings;
use crate::storage::{GameRecord, StorageError};
use crate::theme::Token;
use crate::widgets::footer::{self, FooterMap, KeyHint};

use crate::widgets::language_picker::{LanguagePicker, Pointed};
use crate::widgets::logo::logo;
use crate::widgets::menu_list::{Highlight, MenuList, Row};

/// Empty columns kept on each side of the footer row, so that the version label and the key line
/// do not touch a docked help window beside the menu.
const FOOTER_MARGIN: u16 = 1;

/// The key line of the item list. Esc asks whether to quit.
pub(crate) const FOOTER: [KeyHint; 4] = [
    (Action::Select, "menu.footer.open"),
    (Action::FocusNext, "menu.footer.language"),
    (Action::Back, "help.action.quit"),
    (Action::Help, "help.action.help"),
];

/// Where the keyboard focus is on the item page: the language selector, the item list, or one of
/// the buttons of the low-vision banner.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum MenuFocus {
    /// The language selector of the top-left corner, the first stop of the Tab order.
    Language,
    #[default]
    Items,
    Banner(BannerButton),
}

/// Where the menu is: its items, the game picker, or the seed screen of the chosen game. The
/// picker says what a start means (`Purpose`): the games of "New game from seed" open their seed
/// screen first, the games of a command-line seed start at once.
#[derive(Debug, Default)]
enum Stage {
    #[default]
    Items,
    Games(GameSelect),
    Seed(SeedScreen),
}

/// State of the main menu.
#[derive(Debug, Default)]
pub struct MainMenu {
    list: MenuList,
    stage: Stage,
    focus: MenuFocus,
    footer: FooterMap,
    picker: LanguagePicker,
    banner: Banner,
    played: Played,
    other_pane_focused: bool,
    version: &'static str,
}

impl MainMenu {
    /// A menu focused on its first item, or one that opens on the games dealt from `seed`, as if
    /// the seed had just been submitted. `version` is the effective version shown in the footer.
    pub fn start(seed: Option<u64>, version: &'static str) -> Self {
        let menu = Self {
            version,
            ..Self::default()
        };
        match seed {
            Some(seed) => menu.for_seed(seed),
            None => menu,
        }
    }

    fn for_seed(self, seed: u64) -> Self {
        Self {
            stage: Stage::Games(GameSelect::for_seed(seed)),
            ..self
        }
    }

    /// Hands the menu the game history and the pick source of the random replay. The seed screens of
    /// "New game from seed" read it when they open, so the app calls this whenever the menu shows.
    pub fn set_history(
        &mut self,
        history: Result<Vec<GameRecord>, StorageError>,
        zone: Zone,
        fresh_seed: u64,
    ) {
        self.played = Played::read(history, zone, fresh_seed);
    }

    /// Records whether the focus of the application is in another pane, such as a docked help
    /// window, so that the menu mutes its selection while it keeps its marker.
    pub fn set_other_pane_focused(&mut self, focused: bool) {
        self.other_pane_focused = focused;
    }

    fn highlight(&self) -> Highlight {
        match self.focus {
            MenuFocus::Language | MenuFocus::Banner(BannerButton::Yes | BannerButton::NotNow) => {
                Highlight::Off
            }
            MenuFocus::Items if self.other_pane_focused => Highlight::Muted,
            MenuFocus::Items => Highlight::Focused,
        }
    }

    /// Clears the selector's tooltip, hover and keyboard focus when a window opens over the menu.
    pub fn window_opened(&mut self) {
        self.picker.forget_hover();
        self.focus = MenuFocus::Items;
    }

    /// Whether the seed field has the focus, so that typed characters are text.
    pub fn captures_text(&self) -> bool {
        match &self.stage {
            Stage::Items => false,
            Stage::Games(picker) => picker.captures_text(),
            Stage::Seed(screen) => screen.captures_text(),
        }
    }

    pub(crate) fn searching_games(&self) -> bool {
        match &self.stage {
            Stage::Games(picker) => picker.searching(),
            Stage::Items | Stage::Seed(_) => false,
        }
    }

    /// Handles a key press mapped to `action`.
    pub fn handle(&mut self, key: &KeyEvent, action: Option<Action>, ctx: &ViewCtx<'_>) -> Effect {
        match &mut self.stage {
            Stage::Items => self.handle_items(action, ctx),
            Stage::Games(picker) => {
                let purpose = picker.purpose();
                let effect = picker.handle(key, action, ctx);
                self.after_games(purpose, effect)
            }
            Stage::Seed(screen) => {
                let outcome = if action == Some(Action::Back) {
                    screen.back()
                } else {
                    screen.handle(key, action, ctx.settings.game_options)
                };
                self.after_seed(outcome, ctx)
            }
        }
    }

    /// Handles a mouse event: the wheel moves focus, a click activates an item or a button.
    pub fn handle_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Effect {
        match &mut self.stage {
            Stage::Items => self.handle_items_mouse(event, ctx),
            Stage::Games(picker) => {
                let purpose = picker.purpose();
                let effect = picker.handle_mouse(event, ctx);
                self.after_games(purpose, effect)
            }
            Stage::Seed(screen) => {
                let outcome = screen.handle_mouse(event, ctx.settings.game_options);
                self.after_seed(outcome, ctx)
            }
        }
    }

    /// The key-table scope that applies to the current main-menu stage.
    pub(crate) fn scope(&self) -> Screen {
        match &self.stage {
            Stage::Games(_) => Screen::GameSelect,
            Stage::Items | Stage::Seed(_) => Screen::MainMenu,
        }
    }

    /// The footer button under `cell`: the menu's own key line, or the one of the current game or
    /// seed screen.
    pub fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        match &self.stage {
            Stage::Items => self.footer.action_at(cell),
            Stage::Games(picker) => picker.footer_action_at(cell),
            Stage::Seed(screen) => screen.footer_action_at(cell),
        }
    }

    #[cfg(feature = "dev")]
    pub(crate) fn dev_state(
        &self,
        saved: bool,
        favs: &[Variant],
        folded: &[GameGroup],
    ) -> crate::app::snapshot::DevMainMenu {
        use crate::app::snapshot::DevMainMenu;
        match &self.stage {
            Stage::Items => DevMainMenu::items(
                (
                    self.picker.is_open(),
                    self.focus == MenuFocus::Language,
                    self.banner_focus()
                        .map(|button| button == BannerButton::Yes),
                ),
                self.list.focus(),
                entries(saved)
                    .get(self.list.focus())
                    .map(|entry| entry.label_key),
                self.picker
                    .dev_tooltip_visible(self.focus == MenuFocus::Language),
            ),
            Stage::Games(picker) => {
                let mode = match picker.purpose() {
                    Purpose::BeforeSeed => "new_game_from_seed_game",
                    Purpose::Play => "seed_variants",
                };
                DevMainMenu::game(mode, picker.dev_state(favs, folded))
            }
            Stage::Seed(screen) => DevMainMenu::seed(screen.dev_state()),
        }
    }

    fn handle_items(&mut self, action: Option<Action>, ctx: &ViewCtx<'_>) -> Effect {
        let entries = entries(ctx.saved.is_some());
        let Some(action) = action else {
            return Effect::None;
        };
        if self.picker.is_open() {
            let chosen = self.picker.on_action(action, ctx.settings.locale);
            return language_effect(chosen, ctx.settings);
        }
        if action == Action::Back {
            return Effect::Open(Modal::confirm("board.confirm.quit", Effect::Quit));
        }
        if ctx.settings.low_vision_offered {
            self.clear_banner_focus();
        }
        if let Some(effect) = self.banner_input(action, ctx) {
            return effect;
        }
        if self.focus == MenuFocus::Language {
            return self.handle_selector(action, entries.len(), ctx);
        }
        if !ctx.settings.low_vision_offered && matches!(action, Action::Left | Action::Right) {
            self.focus = MenuFocus::Banner(BannerButton::Yes);
            return Effect::None;
        }
        if action == Action::Up && self.list.focus() == 0 {
            self.focus = MenuFocus::Language;
            return Effect::None;
        }
        if let Some(forward) = tab_forward(action)
            && self.leaves_list(forward, entries.len())
        {
            self.focus = MenuFocus::Language;
            return Effect::None;
        }
        match self.list.on_action(action, entries.len()) {
            Some(index) => entries
                .get(index)
                .map_or(Effect::None, |entry| self.activate(entry)),
            None => Effect::None,
        }
    }

    fn leaves_list(&self, forward: bool, len: usize) -> bool {
        if forward {
            self.list.focus() + 1 >= len
        } else {
            self.list.focus() == 0
        }
    }

    fn handle_selector(&mut self, action: Action, len: usize, ctx: &ViewCtx<'_>) -> Effect {
        let to_last = tab_forward(action)
            .map(|forward| !forward)
            .or_else(|| (action == Action::Up).then_some(true))
            .or_else(|| (action == Action::Down).then_some(false));
        if let Some(last) = to_last {
            self.focus = MenuFocus::Items;
            self.list = MenuList::new();
            if last {
                self.list.on_action(Action::Up, len);
            }
            return Effect::None;
        }
        let chosen = self.picker.on_action(action, ctx.settings.locale);
        language_effect(chosen, ctx.settings)
    }

    fn handle_items_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Effect {
        match self.picker.on_mouse(event, ctx.settings.locale) {
            Pointed::Handled => return Effect::None,
            Pointed::Focus => {
                self.focus = MenuFocus::Language;
                return Effect::None;
            }
            Pointed::Choose(locale) => {
                self.focus = MenuFocus::Language;
                return language_effect(Some(locale), ctx.settings);
            }
            Pointed::Ignored => {}
        }
        if !ctx.settings.low_vision_offered
            && let Some(button) = self.banner.hit(event)
        {
            self.focus = MenuFocus::Items;
            return banner::effect(button == BannerButton::Yes, ctx);
        }
        let entries = entries(ctx.saved.is_some());
        let clicked = self.list.on_mouse(event, entries.len());
        if clicked.is_some() || wheel_action(event).is_some() {
            self.focus = MenuFocus::Items;
        }
        match clicked.and_then(|index| entries.get(index)) {
            Some(entry) => self.activate(entry),
            None => Effect::None,
        }
    }

    fn activate(&mut self, entry: &Entry) -> Effect {
        match &entry.activation {
            Activation::Effect(effect) => effect.clone(),
            Activation::GamesBeforeSeed => {
                self.stage = Stage::Games(GameSelect::before_seed());
                Effect::None
            }
        }
    }

    /// The button of the banner that has the focus, if one does.
    fn banner_focus(&self) -> Option<BannerButton> {
        match self.focus {
            MenuFocus::Banner(button) => Some(button),
            MenuFocus::Items | MenuFocus::Language => None,
        }
    }

    /// Forgets a banner focus left behind after the banner was answered or taken away.
    fn clear_banner_focus(&mut self) {
        if self.banner_focus().is_some() {
            self.focus = MenuFocus::Items;
        }
    }

    /// The banner's own input while it holds the focus. A key the banner does not use leaves the
    /// focus where it is; a key that closes the banner returns the focus to the items.
    fn banner_input(&mut self, action: Action, ctx: &ViewCtx<'_>) -> Option<Effect> {
        let current = self.banner_focus()?;
        let mut focused = Some(current);
        let effect = banner::handle_action(&mut focused, action, ctx);
        if effect.is_some() {
            self.focus = match focused {
                Some(button) => MenuFocus::Banner(button),
                None => MenuFocus::Items,
            };
        }
        effect
    }

    /// Draws the current stage: the logo and items, the game picker, or the seed screen.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        match &mut self.stage {
            Stage::Items => self.draw_items(frame, area, ctx),
            Stage::Games(picker) => picker.draw(frame, area, ctx),
            Stage::Seed(screen) => screen.draw(frame, area, ctx),
        }
    }

    fn draw_items(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let rows = logo(ctx.glyphs.unicode);
        let entries = entries(ctx.saved.is_some());
        let list_rows: Vec<Row> = entries
            .iter()
            .map(|entry| {
                if entry.resumes
                    && let Some(saved) = ctx.saved
                {
                    resume::row(saved, area.width)
                } else {
                    Row::new(t(entry.label_key).into_owned())
                }
            })
            .collect();
        let logo_height = u16::try_from(rows.len()).unwrap_or(0);
        let list_height = MenuList::height(&list_rows);
        let mut constraints = vec![
            Constraint::Fill(1),
            Constraint::Length(logo_height),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(list_height),
        ];
        if !ctx.settings.low_vision_offered {
            constraints.extend([
                Constraint::Length(1),
                Constraint::Length(banner::HEIGHT),
                Constraint::Fill(1),
                Constraint::Length(1),
            ]);
        } else {
            constraints.extend([Constraint::Fill(2), Constraint::Length(1)]);
        }
        let rows_layout = Layout::vertical(constraints).split(area);
        let (logo_area, tagline_area, list_area) = (rows_layout[1], rows_layout[2], rows_layout[4]);
        let banner_area = (!ctx.settings.low_vision_offered).then(|| rows_layout[6]);
        let footer_row = rows_layout[rows_layout.len() - 1];
        let footer_area = footer_row.inner(Margin::new(FOOTER_MARGIN, 0));
        let lines: Vec<Line> = rows
            .iter()
            .map(|row| Line::styled(*row, ctx.theme.style(Token::Accent, Token::Background)))
            .collect();
        frame.render_widget(
            Paragraph::new(lines).alignment(Alignment::Center),
            logo_area,
        );
        let tagline = Line::styled(
            t("common.app.tagline").into_owned(),
            ctx.theme.style(Token::TextMuted, Token::Background),
        );
        frame.render_widget(
            Paragraph::new(tagline).alignment(Alignment::Center),
            tagline_area,
        );
        self.list
            .draw(frame, list_area, &list_rows, ctx, self.highlight());
        if let Some(banner_area) = banner_area {
            self.banner
                .draw(frame, banner_area, self.banner_focus(), ctx);
        } else {
            self.banner.clear();
        }
        let segments = footer::key_segments(&FOOTER);
        let (keys_w, align, right_line) = match ctx.notice {
            Some(notice) => {
                let kw: usize = segments.iter().map(|s| s.text.chars().count()).sum();
                let (shown, area_w, centered) =
                    notice.fit_right(footer_area.width, kw, ctx.glyphs.unicode);
                let align = if centered {
                    Alignment::Center
                } else {
                    Alignment::Left
                };
                let style = ctx.theme.style(Token::Success, Token::Background);
                (area_w, align, Line::styled(shown, style))
            }
            None => {
                let ver = tf("menu.version", &[("version", self.version)]);
                let style = ctx.theme.style(Token::TextMuted, Token::Background);
                (
                    footer_area.width,
                    Alignment::Center,
                    Line::styled(ver, style),
                )
            }
        };
        let keys_area = Rect {
            width: keys_w,
            ..footer_area
        };
        self.footer = footer::draw(
            frame,
            keys_area,
            &segments,
            align,
            footer::key_style(ctx),
            ctx,
        );
        frame.render_widget(
            Paragraph::new(right_line).alignment(Alignment::Right),
            footer_area,
        );
        self.picker.draw(
            frame,
            area,
            ctx.settings.locale,
            self.focus == MenuFocus::Language,
            ctx,
        );
    }
}

/// The effect of choosing `locale` in the selector: the same settings with the new language, which
/// the application applies and saves at once.
fn language_effect(locale: Option<Locale>, settings: &Settings) -> Effect {
    match locale.filter(|locale| *locale != settings.locale) {
        Some(locale) => Effect::Apply(Settings {
            locale,
            ..settings.clone()
        }),
        None => Effect::None,
    }
}

#[cfg(test)]
mod banner_tests;
#[cfg(test)]
mod dock_focus_tests;
#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod footer_margin_tests;
#[cfg(test)]
mod language_tests;
#[cfg(test)]
mod resume_tests;
#[cfg(test)]
mod seed_flow_tests;
#[cfg(test)]
mod seed_history_flow_tests;
#[cfg(test)]
mod seed_levels_tests;
#[cfg(test)]
mod seed_played_tests;
#[cfg(test)]
mod seed_screen_tests;
#[cfg(test)]
mod seed_winnable_tests;
#[cfg(test)]
mod tests;
