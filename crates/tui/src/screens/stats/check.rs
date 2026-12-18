//! The winnability checks started from the statistics screen: `w` checks the selected game, `W`
//! every game without a proof (both are buttons too). The screen keeps the checks in flight and
//! counts their answers; `App` submits the queries, stores each proof on its history row and
//! reports the answers back here.

use std::time::Instant;

use oxysol_core::{GameOptions, Variant};

use super::{Notice, StatsScreen};
use crate::action::WorkCommand;
use crate::input::primary_key;
use crate::screens::Effect;
use crate::solver::{Answer, solver_covers};
use crate::storage::{GameId, GameRecord};
use crate::widgets::solver_work::{SolverWorkWidget, with_stop_hint};

/// A game the statistics screen asks the solver about: its history row and its deal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub game: GameId,
    pub variant: Variant,
    pub seed: u64,
    pub options: GameOptions,
}

impl Target {
    fn of(record: &GameRecord) -> Self {
        Self {
            game: record.id,
            variant: record.variant,
            seed: record.seed,
            options: record.options,
        }
    }
}

/// The checks in flight: one job per query, as `(query id, game)`. Query ids grow in submission
/// order, so the jobs stay sorted by id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    jobs: Vec<(u64, GameId)>,
    answered: usize,
    started: Option<Instant>,
    frame: usize,
    seconds: Option<u64>,
    unicode: bool,
    reduced_motion: bool,
}

impl Run {
    fn total(&self) -> usize {
        self.jobs.len()
    }

    fn finished(&self) -> bool {
        self.answered >= self.jobs.len()
    }

    fn answer(&mut self, id: u64) -> Option<GameId> {
        let index = self.jobs.binary_search_by_key(&id, |(job, _)| *job).ok()?;
        self.answered += 1;
        Some(self.jobs[index].1)
    }
}

impl StatsScreen {
    /// The effect of `w` (`all` false) or `W` (`all` true): the games to check, which are the
    /// selected game or every game, without the ones already checked and the ones played with rule
    /// options the solver does not model (T-53). Nothing starts while a check runs.
    pub(super) fn check(&mut self, all: bool) -> Effect {
        if self.run.is_some() || self.records.is_empty() {
            return self.refuse();
        }
        let picked: Vec<&GameRecord> = if all {
            self.records.iter().collect()
        } else {
            self.selected().into_iter().collect()
        };
        let targets: Vec<Target> = picked
            .into_iter()
            .filter(|record| {
                record.proof.is_none() && solver_covers(record.variant, record.options)
            })
            .map(Target::of)
            .collect();
        if targets.is_empty() {
            self.notice = Some(if all {
                Notice::NothingToCheck
            } else {
                Notice::AlreadyChecked
            });
            return self.refuse();
        }
        self.notice = None;
        Effect::CheckWinnable(targets)
    }

    /// Starts the checks whose queries `App` submitted; `jobs` pairs each query id with its game
    /// and `now` is when the solver was asked.
    pub fn begin_run(&mut self, jobs: Vec<(u64, GameId)>, now: Instant) {
        self.notice = None;
        self.stop_requested = false;
        self.run = Some(Run {
            jobs,
            answered: 0,
            started: Some(now),
            frame: 0,
            seconds: None,
            unicode: true,
            reduced_motion: false,
        });
    }

    /// Counts an answer of the running checks and sets the proof of its game in the list. Returns
    /// the game, so that `App` can store the proof; `None` for every other answer.
    pub fn record_answer(&mut self, answer: &Answer) -> Option<GameId> {
        if answer.stopped {
            return None;
        }
        let run = self.run.as_mut()?;
        let game = run.answer(answer.id)?;
        let (total, finished) = (run.total(), run.finished());
        if let Some(record) = self.records.iter_mut().find(|record| record.id == game) {
            record.proof = Some(answer.proof);
        }
        if finished {
            self.run = None;
            self.notice = Some(Notice::Finished(total));
        }
        Some(game)
    }

    /// Stops the running checks; returns whether there were any, so that `App` can drop the
    /// queries still queued in the solver.
    pub fn end_run(&mut self) -> bool {
        self.progress_rect = None;
        self.run.take().is_some()
    }

    /// Whether a check is running.
    pub fn running(&self) -> bool {
        self.run.is_some()
    }

    /// Whether a click asked to stop the running check; reading it forgets the request.
    pub fn take_stop_request(&mut self) -> bool {
        std::mem::take(&mut self.stop_requested)
    }

    /// Keeps the solver work animation of a running check at `now`.
    pub(super) fn sync_work(&mut self, now: Instant, unicode: bool, reduced_motion: bool) {
        let Some(run) = self.run.as_mut() else {
            return;
        };
        run.unicode = unicode;
        run.reduced_motion = reduced_motion;
        let started = *run.started.get_or_insert(now);
        run.frame = SolverWorkWidget::frame_at(now, started);
        run.seconds = SolverWorkWidget::stop_seconds(now, started);
    }

    /// The progress line shown while the checks run.
    pub(super) fn progress_text(&self) -> Option<String> {
        let run = self.run.as_ref()?;
        let answered = run.answered.to_string();
        let total = run.total().to_string();
        let text = SolverWorkWidget::new(run.frame, run.reduced_motion, "stats.check.running")
            .text_with(run.unicode, &[("done", &answered), ("total", &total)]);
        let key = primary_key(WorkCommand::Stop).unwrap_or_default();
        Some(with_stop_hint(
            text,
            "stats.check.work_stop",
            run.seconds,
            &key,
        ))
    }
}
