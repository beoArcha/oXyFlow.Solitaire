//! The dialog of the search for a winnable deal: progress while the solver works, then the choices
//! once the seed cap is reached.

use oxysol_core::Variant;

use super::dialog::{Button, Text};
use crate::action::SearchCommand;
use crate::game_ui::variant_label_key;
use crate::i18n::{t, tf};
use crate::solver::slow_to_prove;
use crate::widgets::solver_work::SolverWorkWidget;

/// What the search dialog shows: progress while it runs, the choices once the cap is reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchProgress {
    pub variant: Variant,
    pub tried: u32,
    pub cap: u32,
    pub capped: bool,
    pub can_play_unproven: bool,
    pub focus: usize,
    pub frame: usize,
    /// Whole seconds the search has worked once the stop hint is shown.
    pub seconds: Option<u64>,
}

impl SearchProgress {
    /// The buttons of the dialog, in order.
    pub fn choices(&self) -> Vec<SearchCommand> {
        match (self.capped, self.can_play_unproven) {
            (false, _) => vec![SearchCommand::Cancel],
            (true, true) => vec![
                SearchCommand::PlayUnproven,
                SearchCommand::More,
                SearchCommand::Cancel,
            ],
            (true, false) => vec![SearchCommand::More, SearchCommand::Cancel],
        }
    }

    /// Moves the focus to the next or the previous button, wrapping.
    pub fn step_focus(&mut self, forward: bool) {
        let count = self.choices().len();
        self.focus = if forward {
            (self.focus + 1) % count
        } else {
            (self.focus + count - 1) % count
        };
    }
}

fn label_key(command: SearchCommand) -> &'static str {
    match command {
        SearchCommand::More => "common.search.more",
        SearchCommand::PlayUnproven => "common.search.play_unproven",
        SearchCommand::Cancel => "common.search.cancel",
    }
}

fn lines(progress: &SearchProgress, unicode: bool, reduced_motion: bool) -> Vec<String> {
    let cap = progress.cap.to_string();
    let key = variant_label_key(progress.variant);
    let variant = t(&key);
    if progress.capped {
        let found = tf("common.search.capped", &[("cap", &cap)]);
        let offer = if progress.can_play_unproven {
            t("common.search.capped_offer")
        } else {
            t("common.search.capped_offer_none")
        };
        return vec![found, offer.into_owned()];
    }
    let running = SolverWorkWidget::new(progress.frame, reduced_motion, "common.search.running")
        .text_with(unicode, &[("variant", &variant)]);
    let mut lines = vec![
        running,
        tf(
            "common.search.progress",
            &[("tried", &progress.tried.to_string()), ("cap", &cap)],
        ),
    ];
    if let Some(seconds) = progress.seconds {
        let seconds = seconds.to_string();
        let esc = t("help.key.esc");
        lines.insert(
            1,
            tf(
                "common.search.work_stop",
                &[("seconds", &seconds), ("key", &esc)],
            ),
        );
    }
    if slow_to_prove(progress.variant) {
        lines.push(t("common.search.slow").into_owned());
    }
    lines.push(t("common.search.escape").into_owned());
    lines
}

pub(super) fn text(progress: &SearchProgress, unicode: bool, reduced_motion: bool) -> Text {
    let buttons = progress
        .choices()
        .into_iter()
        .enumerate()
        .map(|(index, command)| Button {
            label: t(label_key(command)).into_owned(),
            focused: index == progress.focus,
        })
        .collect();
    Text {
        title: t("common.search.title").into_owned(),
        lines: lines(progress, unicode, reduced_motion),
        buttons,
    }
}

/// The command of button `index`; a stale index presses the last button, which always cancels.
pub(super) fn command_at(progress: &SearchProgress, index: usize) -> SearchCommand {
    let choices = progress.choices();
    choices
        .get(index)
        .or(choices.last())
        .copied()
        .unwrap_or(SearchCommand::Cancel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_focus_wraps_both_ways() {
        let mut progress = SearchProgress {
            variant: Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            tried: 40,
            cap: 40,
            capped: true,
            can_play_unproven: true,
            focus: 0,
            frame: 0,
            seconds: None,
        };
        progress.step_focus(false);
        assert_eq!(progress.focus, 2);
        progress.step_focus(true);
        assert_eq!(progress.focus, 0);
    }
}
