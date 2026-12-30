//! Presentation state for [`App`](super::App): terminal capabilities, resolved theme and glyphs,
//! frame geometry, pointer coordinates, temporary run overrides, and sound-sample preview state.

use ratatui::crossterm::event::{MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::ascii_run::AsciiRun;
use super::events_state::Events;
use super::saves::Saves;
use super::services::Services;
use crate::audio::{SoundSample, StyleInfo};
use crate::caps::TerminalCaps;
use crate::card_style::CardStyles;
use crate::clock::Instant;
use crate::glyph_mode::GlyphMode;
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale};
use crate::settings::defaults::cards::{BACK_STYLE, FRONT_STYLE};
use crate::settings::defaults::sound::TIMBRE;
use crate::settings::seasons::{Look, SEASONS, follow, lay_over};
use crate::settings::{Settings, SoundField};
use crate::theme::{Theme, ThemeId, UserTheme};
use crate::view::{PlayingPiece, PlayingSample, ViewCtx};
use crate::widgets::too_small::is_too_small;

/// The cell a button is drawn hovered at: only a mouse move or drag sets it. A click, a wheel turn
/// and every key clear it, so a button is never left highlighted after it was used; the next move
/// brings the hover back.
fn hover_cell(event: &MouseEvent) -> Option<(u16, u16)> {
    matches!(event.kind, MouseEventKind::Moved | MouseEventKind::Drag(_))
        .then_some((event.column, event.row))
}

/// Visual state, terminal geometry, pointer state, and run-scoped look overrides owned by `App`.
pub(super) struct View {
    pub(super) caps: TerminalCaps,
    pub(super) sound_styles: Vec<StyleInfo>,
    pub(super) user_theme: UserTheme,
    pub(super) theme: Theme,
    pub(super) glyphs: Glyphs,
    pub(super) sample: Option<(SoundField, SoundSample)>,
    /// The cell of the last mouse event, where the block pointer stands. Unlike `pointer`, a click
    /// or the wheel keeps it; only a key clears it.
    pub(super) mouse_cell: Option<(u16, u16)>,
    area: Option<(u16, u16)>,
    pointer: Option<(u16, u16)>,
    /// The look of the player below the seasons, while one is on.
    own_look: Option<Look>,
    locale_baseline: Option<Locale>,
    ascii_run: Option<AsciiRun>,
    sample_piece: Option<PlayingPiece>,
    /// Whether the background music is held silent for the open player window.
    player_open: bool,
}

impl View {
    pub(super) fn new(
        caps: TerminalCaps,
        sound_styles: Vec<StyleInfo>,
        user_theme: UserTheme,
        settings: &Settings,
    ) -> Self {
        let theme = Theme::for_settings(
            settings.theme,
            user_theme.palette().copied(),
            settings.color_depth(&caps),
        )
        .with_color_vision(settings.color_vision)
        .with_low_vision(settings.low_vision);
        let glyphs = Glyphs::styled(
            settings.drawn_glyph_mode(false),
            &settings.front_style,
            &settings.back_style,
        );
        Self {
            caps,
            sound_styles,
            user_theme,
            theme,
            glyphs,
            sample: None,
            mouse_cell: None,
            area: None,
            pointer: None,
            own_look: None,
            locale_baseline: None,
            ascii_run: None,
            sample_piece: None,
            player_open: false,
        }
    }

    pub(super) fn refresh(&mut self, settings: &Settings, console_shows_card_font: bool) {
        self.theme = Theme::for_settings(
            settings.theme,
            self.user_theme.palette().copied(),
            settings.color_depth(&self.caps),
        )
        .with_color_vision(settings.color_vision)
        .with_low_vision(settings.low_vision);
        self.glyphs = Glyphs::styled(
            settings.drawn_glyph_mode(console_shows_card_font),
            &settings.front_style,
            &settings.back_style,
        );
        i18n::set_locale(settings.locale);
    }

    pub(super) fn area(&self) -> Option<(u16, u16)> {
        self.area
    }

    pub(super) fn set_area(&mut self, width: u16, height: u16) -> bool {
        if self.area == Some((width, height)) {
            return false;
        }
        self.area = Some((width, height));
        true
    }

    pub(super) fn screen_rect(&self) -> Rect {
        self.area.map_or(Rect::default(), |(width, height)| {
            Rect::new(0, 0, width, height)
        })
    }

    pub(super) fn too_small(&self) -> bool {
        self.area
            .is_some_and(|(width, height)| is_too_small(Rect::new(0, 0, width, height)))
    }

    #[cfg(feature = "dev")]
    pub(super) fn pointer(&self) -> Option<(u16, u16)> {
        self.pointer
    }

    #[cfg(feature = "dev")]
    pub(super) fn clear_pointer(&mut self) {
        self.pointer = None;
    }

    pub(super) fn clear_mouse(&mut self) {
        self.pointer = None;
        self.mouse_cell = None;
    }

    pub(super) fn set_mouse(&mut self, event: &MouseEvent) {
        self.pointer = hover_cell(event);
        self.mouse_cell = Some((event.column, event.row));
    }

    pub(super) fn set_sample_piece(&mut self, piece: Option<PlayingPiece>) {
        self.sample_piece = piece;
    }

    pub(super) fn clear_sample(&mut self) {
        self.sample = None;
        self.sample_piece = None;
    }

    pub(super) fn player_open(&self) -> bool {
        self.player_open
    }

    pub(super) fn set_player_open(&mut self, open: bool) {
        self.player_open = open;
    }

    pub(super) fn locale_baseline(&self) -> Option<Locale> {
        self.locale_baseline
    }

    pub(super) fn set_locale_baseline(&mut self, locale: Option<Locale>) {
        self.locale_baseline = locale;
    }

    pub(super) fn has_ascii_run(&self) -> bool {
        self.ascii_run.is_some()
    }

    /// Draws ASCII from now on. The terminal counts as one without Unicode meanwhile, so ASCII is
    /// also the default of the Symbols row: no changed mark, and a reset stays with ASCII.
    pub(super) fn start_ascii_run(&mut self, settings: &mut Settings) {
        self.ascii_run = Some(AsciiRun::new(settings.glyph_mode, self.caps.unicode));
        self.caps.unicode = false;
        settings.glyph_mode = GlyphMode::Ascii;
    }

    /// The player chose the symbols: the choice is stored like any other setting.
    pub(super) fn end_ascii_run(&mut self) {
        if let Some(run) = self.ascii_run.take() {
            self.caps.unicode = run.unicode();
        }
    }

    pub(super) fn stored_glyph_mode(&self) -> Option<GlyphMode> {
        self.ascii_run.as_ref().map(|run| run.stored)
    }

    pub(super) fn take_own_look(&mut self) -> Option<Look> {
        self.own_look.take()
    }

    pub(super) fn own_look(&self) -> Option<&Look> {
        self.own_look.as_ref()
    }

    pub(super) fn follow_seasons(&self, current: &Settings, next: Settings) -> Settings {
        match &self.own_look {
            Some(own) => follow(current, own, next),
            None => next,
        }
    }

    pub(super) fn lay_seasons(&mut self, settings: Settings) -> Settings {
        let (laid, own_look) = lay_over(settings, SEASONS);
        self.own_look = own_look;
        laid
    }

    /// A saved sound style that no longer exists falls back to the default style.
    pub(super) fn fit_sound_style(&self, settings: &mut Settings) {
        let known = self
            .sound_styles
            .iter()
            .any(|style| style.id == settings.sound_style);
        if !known {
            let requested = std::mem::replace(&mut settings.sound_style, TIMBRE.to_owned());
            tracing::warn!(
                requested = %requested,
                fallback = TIMBRE,
                "saved sound style is missing; falling back to default"
            );
        }
    }

    /// A saved front or back style that no longer exists falls back to the default style.
    pub(super) fn fit_card_styles(&self, settings: &mut Settings) {
        let styles = CardStyles::embedded();
        if !styles.has_front(&settings.front_style) {
            let requested = std::mem::replace(&mut settings.front_style, FRONT_STYLE.to_owned());
            tracing::warn!(
                kind = "front",
                requested = %requested,
                fallback = FRONT_STYLE,
                "saved card style is missing; falling back to default"
            );
        }
        if !styles.has_back(&settings.back_style) {
            let requested = std::mem::replace(&mut settings.back_style, BACK_STYLE.to_owned());
            tracing::warn!(
                kind = "back",
                requested = %requested,
                fallback = BACK_STYLE,
                "saved card style is missing; falling back to default"
            );
        }
    }

    /// A saved `Custom` theme falls back to `Dark` when no valid user theme is loaded.
    pub(super) fn fit_theme(&self, settings: &mut Settings) {
        if self.user_theme.palette().is_some() {
            return;
        }
        if settings.theme == ThemeId::Custom {
            settings.theme = ThemeId::Dark;
        }
        if let Some(ref mut backup) = settings.low_vision_saved
            && backup.theme == ThemeId::Custom
        {
            backup.theme = ThemeId::Dark;
        }
    }

    pub(super) fn ctx<'a>(
        &'a self,
        settings: &'a Settings,
        services: &Services,
        saves: &'a Saves,
        events: &'a Events,
        now: Instant,
    ) -> ViewCtx<'a> {
        ViewCtx {
            theme: &self.theme,
            glyphs: &self.glyphs,
            settings,
            caps: &self.caps,
            audio_status: services.audio.status(),
            sound_styles: &self.sound_styles,
            saved: saves.summary(),
            waiting_games: saves.waiting_variants(),
            pointer: self.pointer,
            now,
            font: services.font_facts(),
            notice: events.current_notice(),
            latest_achievement: events.latest_achievement(),
            playing_sample: self.sample.map(|(field, sample)| PlayingSample {
                field,
                sample,
                piece: self.sample_piece.as_ref(),
            }),
            keys_covered: false,
        }
    }
}
