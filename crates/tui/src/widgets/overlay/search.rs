//! The dialog of the search for a winnable deal: progress while the solver works, then the choices
//! once the seed cap is reached.

use super::dialog::{Button, Text};
use crate::app::{SearchCommand, SearchProgress};
use crate::i18n::{t, tf};
use crate::screens::variant_label_key;
use crate::solver::slow_to_prove;
use crate::widgets::solver_work::SolverWorkWidget;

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
