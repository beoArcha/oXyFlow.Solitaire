//! What the menu offers in the box under its list, one thing at a time: low vision on the first
//! start, then a season that begins or is over. The box itself is in `banner.rs`.

use super::banner::{BannerButton, BannerText};
use super::season_art::PICTURE_GAP;
use super::{MainMenu, MenuFocus, Stage};
use crate::action::MenuCommand;
use crate::card_style::SeasonPictures;
use crate::effect::Effect;
use crate::glyphs::GlyphMode;
use crate::i18n::{t, tf};
use crate::input::KeySpec;
use crate::screens::settings::{changes_text, last_day_text};
use crate::settings::seasons::{SeasonDue, SeasonMoment};
use crate::settings::{Settings, TerminalKind};
use crate::theme::ThemeId;
use crate::view::ViewCtx;
use crate::widgets::controls::button::Button;

const NOT_NOW_KEY: &str = "menu.low_vision.not_now";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Offer {
    LowVision,
    Season(SeasonDue),
}

impl Offer {
    pub(super) fn text(self, mode: GlyphMode) -> BannerText {
        match self {
            Offer::LowVision => BannerText {
                title_strip: None,
                prompt: t("menu.low_vision.prompt").into_owned(),
                detail: None,
                yes: Button::with_own_key(KeySpec::ch('y'), t("menu.low_vision.yes")),
                not_now: Button::with_own_key(KeySpec::ch('n'), t(NOT_NOW_KEY)),
            },
            Offer::Season(due) => season_text(due, mode),
        }
    }

    /// The effect of the answer of the player.
    pub(super) fn effect(self, agreed: bool, ctx: &ViewCtx<'_>) -> Effect {
        match self {
            Offer::LowVision => low_vision_effect(agreed, ctx),
            Offer::Season(due) => Effect::AnswerSeason { due, agreed },
        }
    }
}

fn season_text(due: SeasonDue, mode: GlyphMode) -> BannerText {
    let (prompt, detail, yes, not_now) = match due.moment {
        SeasonMoment::Begins => (
            "menu.season.begins",
            changes_text(due.season),
            "menu.season.turn_on",
            NOT_NOW_KEY,
        ),
        SeasonMoment::Ends => (
            "menu.season.ends",
            t("menu.season.own_look").into_owned(),
            "menu.season.turn_off",
            "menu.season.keep",
        ),
    };
    let strip = SeasonPictures::embedded().strip(due.season.pictures, mode, PICTURE_GAP);
    let title_strip = (!strip.is_empty()).then(|| format!(" {strip} "));
    BannerText {
        title_strip,
        prompt: tf(
            prompt,
            &[
                ("season", &t(due.season.name_key)),
                ("last", &last_day_text(due.season)),
            ],
        ),
        detail: Some(detail),
        yes: Button::with_key(MenuCommand::AcceptSeason, t(yes)),
        not_now: Button::new(t(not_now)),
    }
}

/// Settings with the answer applied and the offer marked as answered, which the application applies
/// and saves.
fn low_vision_effect(agreed: bool, ctx: &ViewCtx<'_>) -> Effect {
    let classic_console = ctx.font.terminal == TerminalKind::ClassicConsole && ctx.font.owns_window;
    let mut next = if agreed {
        ctx.settings.with_low_vision(true, classic_console)
    } else {
        ctx.settings.clone()
    };
    next.low_vision_offered = true;
    Effect::Apply(next)
}

impl MainMenu {
    /// What the box under the list offers now, if anything. A theme that is High Contrast
    /// already needs no low-vision offer.
    pub(super) fn offer(&self, settings: &Settings) -> Option<Offer> {
        if !settings.low_vision_offered && settings.theme != ThemeId::HighContrast {
            Some(Offer::LowVision)
        } else {
            self.season.map(Offer::Season)
        }
    }

    pub(crate) fn shows_items(&self) -> bool {
        matches!(self.stage, Stage::Items)
    }

    /// The question about a season that the application handed over last.
    pub(crate) fn season_question(&self) -> Option<SeasonDue> {
        self.season
    }

    /// Asks `question` from now on, or nothing. A focus on the box does not move over to a new
    /// question, so a key press never answers one that the player has not read.
    pub(crate) fn ask_about_season(&mut self, question: Option<SeasonDue>) {
        if self.season != question {
            self.season = question;
            self.clear_banner_focus();
        }
    }

    /// The question about a season that is on the screen: the items show, and nothing is offered
    /// before it.
    pub(crate) fn season_asked(&self, settings: &Settings) -> Option<SeasonDue> {
        if !self.shows_items() || self.picker.is_open() {
            return None;
        }
        match self.offer(settings)? {
            Offer::LowVision => None,
            Offer::Season(due) => Some(due),
        }
    }

    /// Forgets a banner focus left behind after the banner was answered or taken away.
    pub(super) fn clear_banner_focus(&mut self) {
        if self.banner_focus().is_some() {
            self.focus = MenuFocus::Items;
        }
    }

    /// The button of the banner that has the focus, if one does.
    pub(super) fn banner_focus(&self) -> Option<BannerButton> {
        match self.focus {
            MenuFocus::Banner(button) => Some(button),
            MenuFocus::Items | MenuFocus::Language => None,
        }
    }
}
