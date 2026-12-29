//! The plain views the windows over the board draw: each holds only what its window shows, so no
//! window needs the board itself.

use super::BoardScreen;
use super::guidance_parts::SEPARATOR_KEY;
use super::header::Answers;
use crate::clock::Instant;
use crate::i18n::t;
use crate::screens::ViewCtx;
use crate::theme::Token;
use crate::widgets::overlay::{GuideContent, QuickBoardView, WinSummary, WinnableAnswers};

impl BoardScreen {
    /// What the guide window shows of the running game; `None` without a game.
    pub(crate) fn guide_content(&self, ctx: &ViewCtx<'_>) -> Option<GuideContent> {
        let (session, facts) = (self.session()?, self.facts(ctx.now, ctx.glyphs)?);
        Some(GuideContent {
            variant: session.variant(),
            options: session.options(),
            usable: self.guidance().map_or_else(Vec::new, |g| g.usable),
            undo_allowed: self.undo_allowed,
            game: facts.lines(ctx.theme.style(Token::Text, Token::Surface)),
            wins: self.win_lines(),
        })
    }

    /// What the quick options show of the running game.
    pub(crate) fn quick_view(&self, ctx: &ViewCtx<'_>) -> QuickBoardView {
        QuickBoardView {
            answers: self.winnable_available().then(|| WinnableAnswers {
                full: joined(self.answers(ctx.glyphs, ctx.now)),
                short: joined(self.short_answers(ctx.glyphs, ctx.now)),
            }),
        }
    }

    /// What the win screen tells about the game at `now`.
    pub(crate) fn win_summary(&self, now: Instant) -> WinSummary {
        let session = self.session();
        WinSummary {
            elapsed: self.elapsed(now),
            moves: session.map_or(0, |session| session.moves_made()),
            variant: session.map(|session| session.variant()),
        }
    }
}

fn joined(answers: Answers) -> String {
    let separator = t(SEPARATOR_KEY);
    match (answers.deal, answers.here) {
        (Some(deal), Some(here)) => format!("{deal}{separator}{here}"),
        (Some(deal), None) => deal,
        (None, Some(here)) => here,
        (None, None) => String::new(),
    }
}
