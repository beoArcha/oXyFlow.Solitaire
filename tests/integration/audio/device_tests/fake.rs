//! A fake sound device: an opener that scripts the sample rate or the failure of each open, and a
//! handle that renders blocks and reports a lost device.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use oxysol_audio::PlayerError;
use oxysol_audio::player::device::{
    AudioOpener, AudioStream, ErrorCallback, RenderCallback, StreamOpError,
};
use oxysol_audio::player::shared::NoticeKind;

#[derive(Clone)]
pub(super) struct FakeHandle {
    render: Arc<Mutex<RenderCallback>>,
    on_error: Arc<ErrorCallback>,
    dropped: Arc<AtomicBool>,
}

impl FakeHandle {
    pub(super) fn fill(&self, out: &mut [f32]) {
        (self.render.lock().unwrap_or_else(PoisonError::into_inner))(out);
    }

    pub(super) fn pull(&self, samples: usize) -> Vec<f32> {
        let mut out = vec![0.0_f32; samples];
        self.fill(&mut out);
        out
    }

    pub(super) fn fail(&self) {
        (self.on_error)(NoticeKind::DeviceNotAvailable, Some("device lost"));
    }

    pub(super) fn is_dropped(&self) -> bool {
        self.dropped.load(Ordering::Relaxed)
    }
}

pub(super) struct FakeStream {
    dropped: Arc<AtomicBool>,
    started: Arc<AtomicUsize>,
}

impl Drop for FakeStream {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::Relaxed);
    }
}

impl AudioStream for FakeStream {
    fn play(&self) -> Result<(), StreamOpError> {
        self.started.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    fn pause(&self) -> Result<(), StreamOpError> {
        Ok(())
    }
}

/// The script of a test: one result per open, in order, and the counters and handles of the opens
/// that succeeded.
#[derive(Clone, Default)]
pub(super) struct FakeScript {
    results: Arc<Mutex<VecDeque<Result<u32, ()>>>>,
    attempts: Arc<AtomicUsize>,
    failed: Arc<AtomicUsize>,
    started: Arc<AtomicUsize>,
    handles: Arc<Mutex<Vec<FakeHandle>>>,
}

impl FakeScript {
    pub(super) fn opener(&self) -> ScriptOpener {
        ScriptOpener(self.clone())
    }

    pub(super) fn push_ok(&self, rate: u32) {
        self.results
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(Ok(rate));
    }

    pub(super) fn push_err(&self) {
        self.results
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(Err(()));
    }

    pub(super) fn attempts(&self) -> usize {
        self.attempts.load(Ordering::Relaxed)
    }

    pub(super) fn failed(&self) -> usize {
        self.failed.load(Ordering::Relaxed)
    }

    pub(super) fn started(&self) -> usize {
        self.started.load(Ordering::Relaxed)
    }

    pub(super) fn handle(&self, i: usize) -> FakeHandle {
        self.handles.lock().unwrap_or_else(PoisonError::into_inner)[i].clone()
    }
}

pub(super) struct ScriptOpener(FakeScript);

impl AudioOpener for ScriptOpener {
    type Stream = FakeStream;

    fn open(
        &mut self,
        prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
        on_error: ErrorCallback,
    ) -> Result<(u32, Self::Stream), PlayerError> {
        self.0.attempts.fetch_add(1, Ordering::Relaxed);
        let next = self
            .0
            .results
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
            .unwrap_or(Err(()));
        let Ok(rate) = next else {
            self.0.failed.fetch_add(1, Ordering::Relaxed);
            return Err(PlayerError::NoDevice);
        };
        let render = prepare(rate)?;
        let dropped = Arc::new(AtomicBool::new(false));
        self.0
            .handles
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(FakeHandle {
                render: Arc::new(Mutex::new(render)),
                on_error: Arc::new(on_error),
                dropped: Arc::clone(&dropped),
            });
        let started = Arc::clone(&self.0.started);
        Ok((rate, FakeStream { dropped, started }))
    }
}
