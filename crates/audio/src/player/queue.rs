use std::collections::VecDeque;
use std::ops::RangeBounds;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};

use super::shared::CallbackShared;
use crate::engine::{Command, Engine, SeekAudition};
use crate::library::Tag;

/// Commands the callback may fall behind by before further ones wait on the interface thread.
pub(super) const QUEUE_CAPACITY: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ChannelDisconnected;

/// The interface thread's end of the command queue. What does not fit waits here, so the callback
/// needs no lock: a `Play` is dropped, and a newer `Configure`, `Scene` or `Stop` of the same tag
/// replaces the older one, as does a newer `HoldMusic`, and the newest start or end of an audition
/// does. An audition starts with the mix before it, so a `Configure` ahead of a waiting one stays
/// there. That keeps the backlog bounded: at most two `Configure`, one `Scene`, one `HoldMusic`,
/// one `Stop` per tag, one audition command, one `SeekAudition` and one `AuditionSpeed`.
pub(super) struct CommandSender {
    tx: SyncSender<Command>,
    backlog: VecDeque<Command>,
}

impl CommandSender {
    #[must_use = "a closed command channel must not be ignored"]
    pub(super) fn send(&mut self, cmd: Command) -> Result<(), ChannelDisconnected> {
        self.flush()?;
        if !self.backlog.is_empty() {
            self.push_backlog(cmd);
            return Ok(());
        }
        match self.tx.try_send(cmd) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(rejected)) => {
                self.push_backlog(rejected);
                Ok(())
            }
            Err(TrySendError::Disconnected(_)) => {
                self.backlog.clear();
                Err(ChannelDisconnected)
            }
        }
    }

    #[must_use = "a closed command channel must not be ignored"]
    pub(super) fn flush(&mut self) -> Result<(), ChannelDisconnected> {
        while let Some(&cmd) = self.backlog.front() {
            match self.tx.try_send(cmd) {
                Ok(()) => {
                    self.backlog.pop_front();
                }
                Err(TrySendError::Full(_)) => return Ok(()),
                Err(TrySendError::Disconnected(_)) => {
                    self.backlog.clear();
                    return Err(ChannelDisconnected);
                }
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn backlog_len(&self) -> usize {
        self.backlog.len()
    }

    fn push_backlog(&mut self, cmd: Command) {
        match cmd {
            Command::Play(_) => {}
            Command::Configure(_) => {
                let audition = self.backlog.iter().position(is_audition);
                self.drop_configures(audition.unwrap_or(0)..);
                self.backlog.push_back(cmd);
            }
            Command::Scene(_) => {
                self.backlog
                    .retain(|queued| !matches!(queued, Command::Scene(_)));
                self.backlog.push_back(cmd);
            }
            Command::HoldMusic(_) => {
                self.backlog
                    .retain(|queued| !matches!(queued, Command::HoldMusic(_)));
                self.backlog.push_back(cmd);
            }
            Command::Stop(tag) => {
                self.backlog.retain(|queued| !same_stop(queued, tag));
                self.backlog.push_back(cmd);
            }
            Command::SeekAudition(_) => {
                self.backlog
                    .retain(|queued| !matches!(queued, Command::SeekAudition(_)));
                self.backlog.push_back(cmd);
            }
            Command::AuditionSpeed(_) => {
                self.backlog
                    .retain(|queued| !matches!(queued, Command::AuditionSpeed(_)));
                self.backlog.push_back(cmd);
            }
            Command::Audition(_) | Command::Listen(_) | Command::EndAudition => {
                self.backlog.retain(|queued| {
                    !is_audition(queued) && !matches!(queued, Command::SeekAudition(_))
                });
                let newest = self.backlog.iter().rposition(is_configure);
                self.drop_configures(..newest.unwrap_or(0));
                self.backlog.push_back(cmd);
            }
        }
    }

    fn drop_configures(&mut self, places: impl RangeBounds<usize>) {
        let mut place = 0;
        self.backlog.retain(|queued| {
            let dropped = places.contains(&place) && is_configure(queued);
            place += 1;
            !dropped
        });
    }
}

fn same_stop(queued: &Command, tag: Tag) -> bool {
    matches!(queued, Command::Stop(existing) if *existing == tag)
}

fn is_configure(queued: &Command) -> bool {
    matches!(queued, Command::Configure(_))
}

fn is_audition(queued: &Command) -> bool {
    matches!(
        queued,
        Command::Audition(_) | Command::Listen(_) | Command::EndAudition
    )
}

pub(super) fn command_channel(capacity: usize) -> (CommandSender, Receiver<Command>) {
    let (tx, rx) = mpsc::sync_channel(capacity);
    let sender = CommandSender {
        tx,
        backlog: VecDeque::new(),
    };
    (sender, rx)
}

pub(super) struct CallbackProcessor {
    engine: Engine,
    rx: Receiver<Command>,
    shared: Arc<CallbackShared>,
    last_playlist_epoch: u64,
}

impl CallbackProcessor {
    pub(super) fn new(engine: Engine, rx: Receiver<Command>, shared: Arc<CallbackShared>) -> Self {
        let last_playlist_epoch = engine.playlist_epoch();
        Self {
            engine,
            rx,
            shared,
            last_playlist_epoch,
        }
    }

    pub(super) fn render(&mut self, out: &mut [f32]) {
        self.process_commands();
        self.engine.fill(out);
        self.shared.set_silent(self.engine.is_silent());
        self.shared
            .set_finished_audition(self.engine.finished_audition());
        let epoch = self.engine.playlist_epoch();
        if epoch != self.last_playlist_epoch {
            self.shared.sync_playlist(self.engine.playlist_state());
            self.last_playlist_epoch = epoch;
        }
    }

    pub(super) fn process_commands(&mut self) {
        let mut pending_seek: Option<SeekAudition> = None;
        while let Ok(command) = self.rx.try_recv() {
            match command {
                Command::SeekAudition(seek) => pending_seek = Some(seek),
                other => {
                    if is_audition(&other) {
                        pending_seek = None;
                    } else if let Some(seek) = pending_seek.take() {
                        self.engine.apply(Command::SeekAudition(seek));
                    }
                    self.engine.apply(other);
                }
            }
        }
        if let Some(seek) = pending_seek {
            self.engine.apply(Command::SeekAudition(seek));
        }
    }

    #[cfg(test)]
    pub(super) fn engine(&self) -> &Engine {
        &self.engine
    }
}
