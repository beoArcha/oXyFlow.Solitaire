use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;

use super::device::{AudioOpener, AudioStream, PlayerError, RenderCallback};
use super::queue::{CallbackProcessor, CommandSender, QUEUE_CAPACITY, command_channel};
use super::shared::CallbackShared;
use crate::engine::{Engine, PlaylistState};
use crate::library::{Library, LibraryError};

/// Builds a [`Library`] for a given output sample rate.
pub type Loader = Box<dyn FnMut(u32) -> Result<Library, LibraryError> + Send>;

pub(super) struct OpenedOutput<S> {
    pub stream: S,
    pub sample_rate: u32,
    pub library: Arc<Library>,
    pub sender: CommandSender,
    pub shared: Arc<CallbackShared>,
}

pub(super) fn open_with_cache<O: AudioOpener>(
    opener: &mut O,
    load: &mut Loader,
    cached: &mut Option<Arc<Library>>,
    playlist_state: PlaylistState,
) -> Result<OpenedOutput<O::Stream>, PlayerError> {
    let mut prepared: Option<(Arc<Library>, CommandSender, Arc<CallbackShared>)> = None;
    let shared_for_err = Arc::new(CallbackShared::new(playlist_state));
    let err_slot = Arc::clone(&shared_for_err);
    let mut prepare = |sample_rate: u32| -> Result<RenderCallback, PlayerError> {
        let library = load_or_reuse(load, cached, sample_rate)?;
        let (sender, rx) = command_channel(QUEUE_CAPACITY);
        let engine = Engine::with_playlist_state(Arc::clone(&library), playlist_state);
        let mut processor = CallbackProcessor::new(engine, rx, Arc::clone(&shared_for_err));
        prepared = Some((library, sender, Arc::clone(&shared_for_err)));
        Ok(Box::new(move |out| processor.render(out)))
    };
    let on_error = Box::new(move |kind, msg: Option<&str>| err_slot.record_notice(kind, msg));
    let (sample_rate, stream) = opener.open(&mut prepare, on_error)?;
    let (library, sender, shared) = prepared.ok_or(PlayerError::NoDevice)?;
    Ok(OpenedOutput {
        stream,
        sample_rate,
        library,
        sender,
        shared,
    })
}

fn load_or_reuse(
    load: &mut Loader,
    cached: &mut Option<Arc<Library>>,
    sample_rate: u32,
) -> Result<Arc<Library>, PlayerError> {
    if let Some(existing) = cached
        && existing.sample_rate() == sample_rate
    {
        return Ok(Arc::clone(existing));
    }
    let loaded = Arc::new(load(sample_rate)?);
    *cached = Some(Arc::clone(&loaded));
    Ok(loaded)
}

/// Opens outputs on its own thread. The thread is never joined, because a device open can hang and
/// quitting must not wait for it: dropping the handle closes both channels, so the thread ends and
/// drops a late stream itself.
pub(super) enum ReopenPoll<S> {
    Ready(Result<OpenedOutput<S>, PlayerError>),
    Empty,
    Gone,
}

pub(super) struct ReopenWorker<S: AudioStream> {
    req_tx: Sender<PlaylistState>,
    res_rx: Receiver<Result<OpenedOutput<S>, PlayerError>>,
    gone: bool,
}

impl<S: AudioStream + 'static> ReopenWorker<S> {
    pub(super) fn spawn<O: AudioOpener<Stream = S>>(
        mut opener: O,
        mut load: Loader,
        mut cached: Option<Arc<Library>>,
    ) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<PlaylistState>();
        let (res_tx, res_rx) = mpsc::channel::<Result<OpenedOutput<S>, PlayerError>>();
        let spawned = thread::Builder::new()
            .name("oxysol-audio-reopen".to_owned())
            .spawn(move || {
                while let Ok(state) = req_rx.recv() {
                    let result = open_with_cache(&mut opener, &mut load, &mut cached, state);
                    if res_tx.send(result).is_err() {
                        break;
                    }
                }
            });
        let gone = spawned.is_err();
        if let Err(error) = spawned {
            tracing::warn!(
                error = &error as &dyn std::error::Error,
                "cannot spawn audio reopen worker thread"
            );
        }
        Self {
            req_tx,
            res_rx,
            gone,
        }
    }

    fn mark_gone(&mut self) {
        if !self.gone {
            self.gone = true;
            tracing::warn!("the audio reopen worker thread has stopped");
        }
    }

    pub(super) fn is_gone(&self) -> bool {
        self.gone
    }

    pub(super) fn request(&mut self, state: PlaylistState) -> bool {
        if self.gone {
            return false;
        }
        if self.req_tx.send(state).is_err() {
            self.mark_gone();
            return false;
        }
        true
    }

    pub(super) fn try_recv(&mut self) -> ReopenPoll<S> {
        if self.gone {
            return ReopenPoll::Gone;
        }
        match self.res_rx.try_recv() {
            Ok(result) => ReopenPoll::Ready(result),
            Err(TryRecvError::Empty) => ReopenPoll::Empty,
            Err(TryRecvError::Disconnected) => {
                self.mark_gone();
                ReopenPoll::Gone
            }
        }
    }
}
