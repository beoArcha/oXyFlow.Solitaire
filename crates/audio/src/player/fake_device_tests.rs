use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex, PoisonError};

use crate::player::device::{
    AudioOpener, AudioStream, ErrorCallback, RenderCallback, StreamOpError,
};
use crate::player::shared::NoticeKind;
use crate::player::{Loader, PlayerError};
use crate::test_support::TestBundle;

#[derive(Clone)]
pub(super) struct FakeHandle {
    render: Arc<Mutex<RenderCallback>>,
    on_error: Arc<ErrorCallback>,
    paused: Arc<AtomicBool>,
    dropped: Arc<AtomicBool>,
    play_count: Arc<AtomicUsize>,
    pause_count: Arc<AtomicUsize>,
}

impl FakeHandle {
    pub(super) fn pull(&self, samples: usize) -> Vec<f32> {
        let mut out = vec![0.0_f32; samples];
        let mut cb = self.render.lock().unwrap_or_else(PoisonError::into_inner);
        cb(&mut out);
        out
    }

    pub(super) fn emit_error(&self, kind: NoticeKind, message: Option<&str>) {
        (self.on_error)(kind, message);
    }

    pub(super) fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    pub(super) fn is_dropped(&self) -> bool {
        self.dropped.load(Ordering::Relaxed)
    }

    pub(super) fn play_count(&self) -> usize {
        self.play_count.load(Ordering::Relaxed)
    }

    pub(super) fn pause_count(&self) -> usize {
        self.pause_count.load(Ordering::Relaxed)
    }
}

pub(super) struct FakeStream {
    paused: Arc<AtomicBool>,
    dropped: Arc<AtomicBool>,
    dropped_count: Arc<AtomicUsize>,
    play_count: Arc<AtomicUsize>,
    pause_count: Arc<AtomicUsize>,
    unsupported_pause: Arc<AtomicBool>,
    play_errors: Arc<Mutex<VecDeque<StreamOpError>>>,
}

impl Drop for FakeStream {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::Relaxed);
        self.dropped_count.fetch_add(1, Ordering::Relaxed);
    }
}

impl AudioStream for FakeStream {
    fn play(&self) -> Result<(), StreamOpError> {
        if let Some(err) = self
            .play_errors
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
        {
            return Err(err);
        }
        self.play_count.fetch_add(1, Ordering::Relaxed);
        self.paused.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn pause(&self) -> Result<(), StreamOpError> {
        if self.unsupported_pause.load(Ordering::Relaxed) {
            return Err(StreamOpError::Unsupported);
        }
        self.pause_count.fetch_add(1, Ordering::Relaxed);
        self.paused.store(true, Ordering::Relaxed);
        Ok(())
    }
}

#[derive(Clone, Default)]
pub(super) struct FakeScript {
    results: Arc<Mutex<VecDeque<Result<u32, ()>>>>,
    attempts: Arc<AtomicUsize>,
    dropped_count: Arc<AtomicUsize>,
    handles: Arc<Mutex<Vec<FakeHandle>>>,
    gate: Arc<Mutex<Option<Arc<Barrier>>>>,
    play_errors: Arc<Mutex<VecDeque<StreamOpError>>>,
    pub(super) unsupported_pause: Arc<AtomicBool>,
}

impl FakeScript {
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

    pub(super) fn push_play_error(&self, err: StreamOpError) {
        self.play_errors
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(err);
    }

    pub(super) fn set_gate(&self, barrier: Arc<Barrier>) {
        *self.gate.lock().unwrap_or_else(PoisonError::into_inner) = Some(barrier);
    }

    pub(super) fn attempts(&self) -> usize {
        self.attempts.load(Ordering::Relaxed)
    }

    pub(super) fn dropped_count(&self) -> usize {
        self.dropped_count.load(Ordering::Relaxed)
    }

    pub(super) fn handle(&self, index: usize) -> FakeHandle {
        self.handles.lock().unwrap_or_else(PoisonError::into_inner)[index].clone()
    }
}

pub(super) struct ScriptOpener(pub(super) FakeScript);

impl AudioOpener for ScriptOpener {
    type Stream = FakeStream;

    fn open(
        &mut self,
        prepare: &mut dyn FnMut(u32) -> Result<RenderCallback, PlayerError>,
        on_error: ErrorCallback,
    ) -> Result<(u32, Self::Stream), PlayerError> {
        self.0.attempts.fetch_add(1, Ordering::Relaxed);
        if let Some(barrier) = self
            .0
            .gate
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            barrier.wait();
        }
        let next = self
            .0
            .results
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
            .unwrap_or(Err(()));
        let Ok(sample_rate) = next else {
            return Err(PlayerError::NoDevice);
        };
        let render = prepare(sample_rate)?;
        let render_arc = Arc::new(Mutex::new(render));
        let on_error_arc = Arc::new(on_error);
        let paused = Arc::new(AtomicBool::new(true));
        let dropped = Arc::new(AtomicBool::new(false));
        let play_count = Arc::new(AtomicUsize::new(0));
        let pause_count = Arc::new(AtomicUsize::new(0));
        let handle = FakeHandle {
            render: Arc::clone(&render_arc),
            on_error: Arc::clone(&on_error_arc),
            paused: Arc::clone(&paused),
            dropped: Arc::clone(&dropped),
            play_count: Arc::clone(&play_count),
            pause_count: Arc::clone(&pause_count),
        };
        self.0
            .handles
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(handle);
        Ok((
            sample_rate,
            FakeStream {
                paused,
                dropped,
                dropped_count: Arc::clone(&self.0.dropped_count),
                play_count,
                pause_count,
                unsupported_pause: Arc::clone(&self.0.unsupported_pause),
                play_errors: Arc::clone(&self.0.play_errors),
            },
        ))
    }
}

pub(super) fn bundle_loader(calls: Arc<Mutex<Vec<u32>>>) -> Loader {
    let bundle = TestBundle::new();
    Box::new(move |sample_rate| {
        calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(sample_rate);
        let styles = bundle.styles();
        let files = bundle.files();
        crate::Library::load(
            &crate::Assets {
                manifest: crate::test_support::sample_manifest(),
                styles: &styles,
                files: &files,
            },
            sample_rate,
        )
    })
}

pub(super) fn broken_loader(calls: Arc<Mutex<Vec<u32>>>) -> Loader {
    Box::new(move |sample_rate| {
        calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(sample_rate);
        crate::Library::load(
            &crate::Assets {
                manifest: "not valid toml = [",
                styles: &[],
                files: &[],
            },
            sample_rate,
        )
    })
}
