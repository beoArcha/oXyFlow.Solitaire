//! The worker threads behind [`oxysol_tui::Solver`]: searches run off the UI thread, one at a time
//! in each of the two lanes (whole deals, and a position in play), in the order they were queued.
//! Cancelling a lane bumps its generation counter, so queued jobs are skipped and any search in
//! flight stops within one poll of [`oxysol_core::solver::STOP_POLL_NODES`]. At most one heavy
//! search runs at a time, so the two lanes together stay within their memory limit; a heavy
//! position query stops a heavy deals search and lets the deals lane re-ask it afterwards.

use std::io;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use oxysol_tui::{Answer, Lane, Query, Solver, solve_query};
use thiserror::Error;

use crate::priority::{Native, SystemPriority, lower_solver_thread};

/// The name of the thread of the deals lane.
const DEALS_THREAD: &str = "oxysol-solver";
/// The name of the thread of the position lane.
const POSITION_THREAD: &str = "oxysol-solver-position";
/// Elapsed time above which a single solver query is logged as slow. The solver aims for at most
/// 3 seconds on 90% of deals and at most 10 seconds in the worst case, so warnings fire only
/// beyond that ceiling.
const SLOW_SOLVE_WARN_MS: u64 = 10_000;

/// A worker thread could not be started.
#[derive(Debug, Error)]
#[error("the solver thread could not be started")]
pub struct SolverError(#[from] io::Error);

struct Job {
    query: Query,
    generation: u64,
}

#[derive(Default)]
struct HeavyState {
    active_deals: bool,
    active_position: bool,
    position_waiting: bool,
}

#[derive(Default)]
struct HeavyGate {
    state: Mutex<HeavyState>,
    changed: Condvar,
    preempt_deals: AtomicBool,
}

fn lock_gate(mutex: &Mutex<HeavyState>) -> std::sync::MutexGuard<'_, HeavyState> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn wait_gate<'a>(
    condvar: &Condvar,
    guard: std::sync::MutexGuard<'a, HeavyState>,
) -> std::sync::MutexGuard<'a, HeavyState> {
    condvar.wait(guard).unwrap_or_else(PoisonError::into_inner)
}

impl HeavyGate {
    fn wake_all(&self) {
        let _guard = lock_gate(&self.state);
        self.changed.notify_all();
    }

    fn deals_must_stop(&self) -> bool {
        self.preempt_deals.load(Ordering::Acquire)
    }

    fn acquire_deals(&self, cancelled: &dyn Fn() -> bool) -> Option<HeavyPermit<'_>> {
        let mut state = lock_gate(&self.state);
        while (state.active_position || state.position_waiting || state.active_deals)
            && !cancelled()
        {
            state = wait_gate(&self.changed, state);
        }
        if cancelled() {
            return None;
        }
        state.active_deals = true;
        Some(HeavyPermit {
            lane: Lane::Deals,
            gate: self,
        })
    }

    fn acquire_position(&self, cancelled: &dyn Fn() -> bool) -> Option<HeavyPermit<'_>> {
        let mut state = lock_gate(&self.state);
        if cancelled() {
            return None;
        }
        state.position_waiting = true;
        self.preempt_deals.store(true, Ordering::Release);
        while state.active_deals && !cancelled() {
            state = wait_gate(&self.changed, state);
        }
        state.position_waiting = false;
        if cancelled() {
            self.preempt_deals
                .store(state.active_position, Ordering::Release);
            self.changed.notify_all();
            return None;
        }
        state.active_position = true;
        Some(HeavyPermit {
            lane: Lane::Position,
            gate: self,
        })
    }

    fn release(&self, lane: Lane) {
        let mut state = lock_gate(&self.state);
        match lane {
            Lane::Deals => state.active_deals = false,
            Lane::Position => {
                state.active_position = false;
                self.preempt_deals
                    .store(state.position_waiting, Ordering::Release);
            }
        }
        self.changed.notify_all();
    }
}

struct HeavyPermit<'a> {
    lane: Lane,
    gate: &'a HeavyGate,
}

impl Drop for HeavyPermit<'_> {
    fn drop(&mut self) {
        self.gate.release(self.lane);
    }
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WorkEvent {
    Started(Lane, u64),
    Finished { lane: Lane, id: u64, stopped: bool },
}

#[cfg(test)]
type TestSolve = dyn Fn(&Query, &dyn Fn() -> bool) -> Answer + Send + Sync;

struct WorkerContext {
    lane: Lane,
    generation: Arc<AtomicU64>,
    gate: Arc<HeavyGate>,
    #[cfg(test)]
    events: Option<Sender<WorkEvent>>,
    #[cfg(test)]
    solve: Option<Arc<TestSolve>>,
}

impl WorkerContext {
    fn is_cancelled(&self, generation: u64) -> bool {
        generation != self.generation.load(Ordering::Acquire)
    }

    fn must_stop(&self, generation: u64, heavy: bool) -> bool {
        self.is_cancelled(generation)
            || (self.lane == Lane::Deals && heavy && self.gate.deals_must_stop())
    }

    fn solve(&self, job: &Job, heavy: bool) -> Answer {
        let stop = || self.must_stop(job.generation, heavy);
        #[cfg(test)]
        if let Some(solve) = &self.solve {
            return solve(&job.query, &stop);
        }
        solve_query(&job.query, &stop)
    }

    fn acquire_heavy(&self, generation: u64, heavy: bool) -> Option<Option<HeavyPermit<'_>>> {
        if !heavy {
            return Some(None);
        }
        let cancelled = || self.is_cancelled(generation);
        let permit = match self.lane {
            Lane::Deals => self.gate.acquire_deals(&cancelled)?,
            Lane::Position => self.gate.acquire_position(&cancelled)?,
        };
        Some(Some(permit))
    }

    #[cfg(test)]
    fn notify(&self, event: WorkEvent) {
        if let Some(events) = &self.events
            && let Err(error) = events.send(event)
        {
            tracing::debug!(
                error = &error as &dyn std::error::Error,
                "test observer channel closed"
            );
        }
    }
}

enum JobOutcome {
    Done(Answer),
    Cancelled,
    Retry,
}

fn log_solve(lane: Lane, query: &Query, answer: &Answer, elapsed: Duration) {
    let elapsed_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
    let (id, variant, seed) = (query.id, query.variant, query.seed);
    let (proof, nodes, stopped) = (answer.proof, answer.nodes, answer.stopped);
    if elapsed_ms >= SLOW_SOLVE_WARN_MS {
        tracing::warn!(
            ?lane,
            id,
            ?variant,
            seed,
            elapsed_ms,
            ?proof,
            nodes,
            stopped,
            "solver query took unusually long"
        );
    } else {
        tracing::debug!(
            ?lane,
            id,
            ?variant,
            seed,
            elapsed_ms,
            ?proof,
            nodes,
            stopped,
            "solver query finished"
        );
    }
}

fn run_once(ctx: &WorkerContext, job: &Job) -> JobOutcome {
    if ctx.is_cancelled(job.generation) {
        return JobOutcome::Cancelled;
    }
    let heavy = job.query.is_heavy();
    let Some(permit) = ctx.acquire_heavy(job.generation, heavy) else {
        return JobOutcome::Cancelled;
    };
    #[cfg(test)]
    ctx.notify(WorkEvent::Started(ctx.lane, job.query.id));
    let started = tracing::enabled!(tracing::Level::WARN).then(Instant::now);
    let answer = ctx.solve(job, heavy);
    if let Some(started) = started {
        log_solve(ctx.lane, &job.query, &answer, started.elapsed());
    }
    #[cfg(test)]
    ctx.notify(WorkEvent::Finished {
        lane: ctx.lane,
        id: job.query.id,
        stopped: answer.stopped,
    });
    drop(permit);
    if ctx.is_cancelled(job.generation) {
        JobOutcome::Cancelled
    } else if answer.stopped {
        JobOutcome::Retry
    } else {
        JobOutcome::Done(answer)
    }
}

fn work(ctx: &WorkerContext, jobs: &Receiver<Job>, answers: &Sender<Answer>) {
    while let Ok(job) = jobs.recv() {
        loop {
            match run_once(ctx, &job) {
                JobOutcome::Done(answer) => {
                    if answers.send(answer).is_err() {
                        return;
                    }
                    break;
                }
                JobOutcome::Cancelled => break,
                JobOutcome::Retry => {}
            }
        }
    }
}

/// One thread with its queue, its generation counter and its answers.
struct Worker {
    jobs: Sender<Job>,
    answers: Receiver<Answer>,
    generation: Arc<AtomicU64>,
    gate: Arc<HeavyGate>,
    orphaned: Vec<Answer>,
    in_flight: Vec<(u64, u64)>,
    dead_warned: bool,
}

impl Worker {
    /// Starts the thread `name`; it lowers its own priority through `native` before it works.
    fn spawn(
        lane: Lane,
        name: &str,
        native: Arc<dyn Native>,
        gate: Arc<HeavyGate>,
        #[cfg(test)] events: Option<Sender<WorkEvent>>,
        #[cfg(test)] solve: Option<Arc<TestSolve>>,
    ) -> Result<Self, SolverError> {
        let (job_sender, job_receiver) = channel();
        let (answer_sender, answer_receiver) = channel();
        let generation = Arc::new(AtomicU64::new(0));
        let ctx = WorkerContext {
            lane,
            generation: Arc::clone(&generation),
            gate: Arc::clone(&gate),
            #[cfg(test)]
            events,
            #[cfg(test)]
            solve,
        };
        thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                lower_solver_thread(native.as_ref());
                work(&ctx, &job_receiver, &answer_sender);
            })?;
        Ok(Self {
            jobs: job_sender,
            answers: answer_receiver,
            generation,
            gate,
            orphaned: Vec::new(),
            in_flight: Vec::new(),
            dead_warned: false,
        })
    }

    #[cfg(test)]
    fn stopped(gate: Arc<HeavyGate>) -> Self {
        let (jobs, _) = channel();
        let (_, answers) = channel();
        Self {
            jobs,
            answers,
            generation: Arc::new(AtomicU64::new(0)),
            gate,
            orphaned: Vec::new(),
            in_flight: Vec::new(),
            dead_warned: false,
        }
    }

    fn warn_dead(&mut self) {
        if !self.dead_warned {
            self.dead_warned = true;
            tracing::warn!("a solver thread has stopped; answering unknown");
        }
    }

    fn submit(&mut self, query: Query) {
        let generation = self.generation.load(Ordering::Acquire);
        let id = query.id;
        if self.jobs.send(Job { query, generation }).is_ok() {
            self.in_flight.push((id, generation));
        } else {
            self.warn_dead();
            self.orphaned.push(Answer::unknown(id));
        }
    }

    fn cancel(&mut self) {
        self.generation.fetch_add(1, Ordering::AcqRel);
        self.gate.wake_all();
        self.orphaned.clear();
        self.in_flight.clear();
        while self.answers.try_recv().is_ok() {}
    }

    fn answer_in_flight(&mut self, answers: &mut Vec<Answer>) {
        self.warn_dead();
        let generation = self.generation.load(Ordering::Acquire);
        for (id, asked_at) in std::mem::take(&mut self.in_flight) {
            if asked_at == generation {
                answers.push(Answer::unknown(id));
            }
        }
    }

    fn poll(&mut self) -> Vec<Answer> {
        let mut answers = std::mem::take(&mut self.orphaned);
        loop {
            match self.answers.try_recv() {
                Ok(answer) => {
                    let id = answer.id;
                    self.in_flight
                        .retain(|(in_flight_id, _)| *in_flight_id != id);
                    answers.push(answer);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.answer_in_flight(&mut answers);
                    break;
                }
            }
        }
        answers
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.generation.fetch_add(1, Ordering::AcqRel);
        self.gate.wake_all();
    }
}

/// A [`Solver`] that runs [`solve_query`], the engine with the default budget of each game, on a
/// thread per lane while allowing at most one heavy search at a time. When a thread is gone, its
/// queries are answered [`Proof::Unknown`](oxysol_tui::Proof::Unknown) so that no search waits for
/// ever.
pub struct ThreadSolver {
    deals: Worker,
    position: Worker,
}

impl ThreadSolver {
    /// Starts the worker threads below the UI thread.
    pub fn spawn() -> Result<Self, SolverError> {
        Self::spawn_with(Arc::new(SystemPriority))
    }

    /// Starts the worker threads; each lowers its own priority through `native` before it works.
    pub fn spawn_with(native: Arc<dyn Native>) -> Result<Self, SolverError> {
        Self::spawn_inner(
            native,
            #[cfg(test)]
            None,
            #[cfg(test)]
            None,
        )
    }

    fn spawn_inner(
        native: Arc<dyn Native>,
        #[cfg(test)] events: Option<Sender<WorkEvent>>,
        #[cfg(test)] solve: Option<Arc<TestSolve>>,
    ) -> Result<Self, SolverError> {
        let gate = Arc::new(HeavyGate::default());
        Ok(Self {
            deals: Worker::spawn(
                Lane::Deals,
                DEALS_THREAD,
                Arc::clone(&native),
                Arc::clone(&gate),
                #[cfg(test)]
                events.clone(),
                #[cfg(test)]
                solve,
            )?,
            position: Worker::spawn(
                Lane::Position,
                POSITION_THREAD,
                native,
                gate,
                #[cfg(test)]
                events,
                #[cfg(test)]
                None,
            )?,
        })
    }

    #[cfg(test)]
    fn without_worker() -> Self {
        let gate = Arc::new(HeavyGate::default());
        Self {
            deals: Worker::stopped(Arc::clone(&gate)),
            position: Worker::stopped(gate),
        }
    }

    fn worker(&mut self, lane: Lane) -> &mut Worker {
        match lane {
            Lane::Deals => &mut self.deals,
            Lane::Position => &mut self.position,
        }
    }
}

impl Solver for ThreadSolver {
    fn submit(&mut self, query: Query) {
        self.worker(query.lane()).submit(query);
    }

    fn cancel(&mut self, lane: Lane) {
        self.worker(lane).cancel();
    }

    fn poll(&mut self) -> Vec<Answer> {
        let mut answers = self.deals.poll();
        answers.extend(self.position.poll());
        answers
    }
}

#[cfg(test)]
mod tests;
