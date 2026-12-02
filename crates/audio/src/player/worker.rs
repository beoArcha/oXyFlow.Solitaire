use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::{self, JoinHandle};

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
        let (sender, rx, mailbox) = command_channel(QUEUE_CAPACITY, 1);
        let engine = Engine::with_playlist_state(Arc::clone(&library), playlist_state);
        let mut processor = CallbackProcessor::new(
            engine,
            rx,
            Arc::clone(&mailbox),
            Arc::clone(&shared_for_err),
        );
        prepared = Some((library, sender, Arc::clone(&shared_for_err)));
        Ok(Box::new(move |out| processor.render(out)))
    };
    let on_error = Box::new(move |kind| err_slot.record_notice(kind));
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

pub(super) struct ReopenWorker<S: AudioStream> {
    req_tx: Option<Sender<PlaylistState>>,
    res_rx: Receiver<Result<OpenedOutput<S>, PlayerError>>,
    handle: Option<JoinHandle<()>>,
}

impl<S: AudioStream + 'static> ReopenWorker<S> {
    pub(super) fn spawn<O: AudioOpener<Stream = S>>(
        mut opener: O,
        mut load: Loader,
        mut cached: Option<Arc<Library>>,
    ) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<PlaylistState>();
        let (res_tx, res_rx) = mpsc::channel::<Result<OpenedOutput<S>, PlayerError>>();
        let handle = thread::Builder::new()
            .name("oxysol-audio-reopen".to_owned())
            .spawn(move || {
                while let Ok(state) = req_rx.recv() {
                    let result = open_with_cache(&mut opener, &mut load, &mut cached, state);
                    if res_tx.send(result).is_err() {
                        break;
                    }
                }
            });
        let handle = match handle {
            Ok(join) => Some(join),
            Err(error) => {
                tracing::warn!(%error, "cannot spawn audio reopen worker thread");
                None
            }
        };
        Self {
            req_tx: Some(req_tx),
            res_rx,
            handle,
        }
    }

    pub(super) fn request(&self, state: PlaylistState) -> bool {
        let Some(tx) = &self.req_tx else {
            return false;
        };
        if self.handle.is_none() {
            return false;
        }
        tx.send(state).is_ok()
    }

    pub(super) fn try_recv(&self) -> Option<Result<OpenedOutput<S>, PlayerError>> {
        match self.res_rx.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => None,
        }
    }
}

impl<S: AudioStream> Drop for ReopenWorker<S> {
    fn drop(&mut self) {
        drop(self.req_tx.take());
        if let Some(handle) = self.handle.take()
            && let Err(panic) = handle.join()
        {
            tracing::warn!(?panic, "audio reopen worker thread panicked");
        }
    }
}
