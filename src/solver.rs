//! The worker threads behind [`oxysol_tui::Solver`]: searches run off the UI thread, one at a time
//! in each of the two lanes (whole deals, and a position in play), in the order they were queued.
//! Cancelling a lane bumps its generation counter, so its queued jobs and the answer of its job in
//! flight are dropped without any shared lock, and the other lane is left alone. At most two
//! searches run at the same time.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use oxysol_tui::{Answer, Lane, Proof, Query, Solver, prove};
use thiserror::Error;

use crate::priority::{Native, SystemPriority, lower_solver_thread};

/// The name of the thread of the deals lane.
const DEALS_THREAD: &str = "oxysol-solver";
/// The name of the thread of the position lane.
const POSITION_THREAD: &str = "oxysol-solver-position";

/// A worker thread could not be started.
#[derive(Debug, Error)]
#[error("the solver thread could not be started")]
pub struct SolverError(#[from] io::Error);

struct Job {
    query: Query,
    generation: u64,
}

fn work(jobs: &Receiver<Job>, answers: &Sender<Answer>, generation: &AtomicU64) {
    while let Ok(job) = jobs.recv() {
        if job.generation != generation.load(Ordering::Acquire) {
            continue;
        }
        let proof = prove(&job.query);
        if job.generation != generation.load(Ordering::Acquire) {
            continue;
        }
        let answer = Answer {
            id: job.query.id,
            proof,
        };
        if answers.send(answer).is_err() {
            return;
        }
    }
}

/// One thread with its queue, its generation counter and its answers.
struct Worker {
    jobs: Sender<Job>,
    answers: Receiver<Answer>,
    generation: Arc<AtomicU64>,
    orphaned: Vec<Answer>,
}

impl Worker {
    /// Starts the thread `name`; it lowers its own priority through `native` before it works.
    fn spawn(name: &str, native: Arc<dyn Native>) -> Result<Self, SolverError> {
        let (job_sender, job_receiver) = channel();
        let (answer_sender, answer_receiver) = channel();
        let generation = Arc::new(AtomicU64::new(0));
        let worker_generation = Arc::clone(&generation);
        thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                lower_solver_thread(native.as_ref());
                work(&job_receiver, &answer_sender, &worker_generation);
            })?;
        Ok(Self {
            jobs: job_sender,
            answers: answer_receiver,
            generation,
            orphaned: Vec::new(),
        })
    }

    #[cfg(test)]
    fn stopped() -> Self {
        let (jobs, _) = channel();
        let (_, answers) = channel();
        Self {
            jobs,
            answers,
            generation: Arc::new(AtomicU64::new(0)),
            orphaned: Vec::new(),
        }
    }

    fn submit(&mut self, query: Query) {
        let generation = self.generation.load(Ordering::Acquire);
        let id = query.id;
        if self.jobs.send(Job { query, generation }).is_err() {
            tracing::warn!("a solver thread has stopped; answering unknown");
            self.orphaned.push(Answer {
                id,
                proof: Proof::Unknown,
            });
        }
    }

    fn cancel(&mut self) {
        self.generation.fetch_add(1, Ordering::AcqRel);
        self.orphaned.clear();
        while self.answers.try_recv().is_ok() {}
    }

    fn poll(&mut self) -> Vec<Answer> {
        let mut answers = std::mem::take(&mut self.orphaned);
        while let Ok(answer) = self.answers.try_recv() {
            answers.push(answer);
        }
        answers
    }
}

/// A [`Solver`] that runs [`prove`], the engine with the default budget of each game, on a thread
/// per lane. When a thread is gone, its queries are answered [`Proof::Unknown`] so that no search
/// waits for ever.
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
        Ok(Self {
            deals: Worker::spawn(DEALS_THREAD, Arc::clone(&native))?,
            position: Worker::spawn(POSITION_THREAD, native)?,
        })
    }

    #[cfg(test)]
    fn without_worker() -> Self {
        Self {
            deals: Worker::stopped(),
            position: Worker::stopped(),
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
