use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};

use super::mailbox::Mailbox;
use super::shared::CallbackShared;
use crate::engine::{Command, Engine};
use crate::library::{MAX_TAGS, Mix, Tag};

pub(super) const QUEUE_CAPACITY: usize = 64;
const SEQLOCK_RETRIES: usize = 8;

#[derive(Debug, Clone, Copy)]
pub(super) struct QueuedCommand {
    pub seq: u64,
    pub cmd: Command,
}

pub(super) struct CommandSender {
    tx: SyncSender<QueuedCommand>,
    mailbox: Arc<Mailbox>,
    next_seq: u64,
}

impl CommandSender {
    pub(super) fn send(&mut self, cmd: Command) {
        let seq = self.next_seq;
        self.next_seq += 1;
        if let Err(TrySendError::Full(item)) = self.tx.try_send(QueuedCommand { seq, cmd }) {
            match item.cmd {
                Command::Play(_) => {}
                Command::Configure(mix) => self.mailbox.store_configure(seq, &mix),
                Command::Scene(tag) => self.mailbox.store_scene(seq, tag),
                Command::Stop(tag) => self.mailbox.store_stop(seq, tag),
            }
        }
    }
}

pub(super) fn command_channel(
    capacity: usize,
    initial_seq: u64,
) -> (CommandSender, Receiver<QueuedCommand>, Arc<Mailbox>) {
    let (tx, rx) = mpsc::sync_channel(capacity);
    let mailbox = Arc::new(Mailbox::new());
    let sender = CommandSender {
        tx,
        mailbox: Arc::clone(&mailbox),
        next_seq: initial_seq.max(1),
    };
    (sender, rx, mailbox)
}

pub(super) struct CallbackProcessor {
    engine: Engine,
    rx: Receiver<QueuedCommand>,
    mailbox: Arc<Mailbox>,
    shared: Arc<CallbackShared>,
    applied_mailbox_seq: u64,
    applied_configure_seq: u64,
    applied_scene_seq: u64,
    applied_stop_seq: [u64; MAX_TAGS],
    last_playlist_epoch: u64,
}

enum NextMailboxItem {
    Configure(u64),
    Scene(u64, Option<Tag>),
    Stop(u64, usize),
}

impl CallbackProcessor {
    pub(super) fn new(
        engine: Engine,
        rx: Receiver<QueuedCommand>,
        mailbox: Arc<Mailbox>,
        shared: Arc<CallbackShared>,
    ) -> Self {
        let last_playlist_epoch = engine.playlist_epoch();
        Self {
            engine,
            rx,
            mailbox,
            shared,
            applied_mailbox_seq: 0,
            applied_configure_seq: 0,
            applied_scene_seq: 0,
            applied_stop_seq: [0; MAX_TAGS],
            last_playlist_epoch,
        }
    }

    pub(super) fn render(&mut self, out: &mut [f32]) {
        self.process_commands();
        self.engine.fill(out);
        self.shared.set_silent(self.engine.is_silent());
        let epoch = self.engine.playlist_epoch();
        if epoch != self.last_playlist_epoch {
            self.shared.sync_playlist(self.engine.playlist_state());
            self.last_playlist_epoch = epoch;
        }
    }

    pub(super) fn process_commands(&mut self) {
        while let Ok(item) = self.rx.try_recv() {
            if self.mailbox.latest_seq() > self.applied_mailbox_seq {
                self.flush_mailbox_before(item.seq);
            }
            self.apply_queued(item);
        }
        let latest = self.mailbox.latest_seq();
        if latest > self.applied_mailbox_seq && self.flush_mailbox_before(u64::MAX) {
            self.applied_mailbox_seq = latest;
        }
    }

    fn apply_queued(&mut self, item: QueuedCommand) {
        match item.cmd {
            Command::Configure(_) if item.seq <= self.applied_configure_seq => return,
            Command::Configure(_) => self.applied_configure_seq = item.seq,
            Command::Scene(_) if item.seq <= self.applied_scene_seq => return,
            Command::Scene(_) => self.applied_scene_seq = item.seq,
            Command::Stop(tag) => {
                let slot = usize::from(tag.0);
                if slot < MAX_TAGS {
                    if item.seq <= self.applied_stop_seq[slot] {
                        return;
                    }
                    self.applied_stop_seq[slot] = item.seq;
                }
            }
            Command::Play(_) => {}
        }
        self.engine.apply(item.cmd);
    }

    fn flush_mailbox_before(&mut self, before_seq: u64) -> bool {
        loop {
            let (next, pending_mix, clean) = self.pick_next_mailbox_item(before_seq);
            let Some(item) = next else {
                return clean;
            };
            match item {
                NextMailboxItem::Configure(seq) => {
                    if let Some(mix) = pending_mix {
                        self.applied_configure_seq = seq;
                        self.engine.apply(Command::Configure(mix));
                    }
                }
                NextMailboxItem::Scene(seq, tag) => {
                    self.applied_scene_seq = seq;
                    self.engine.apply(Command::Scene(tag));
                }
                NextMailboxItem::Stop(seq, slot) => {
                    self.applied_stop_seq[slot] = seq;
                    if let Ok(tag_u8) = u8::try_from(slot) {
                        self.engine.apply(Command::Stop(Tag(tag_u8)));
                    }
                }
            }
        }
    }

    fn pick_next_mailbox_item(
        &self,
        before_seq: u64,
    ) -> (Option<NextMailboxItem>, Option<Mix>, bool) {
        let mut clean = true;
        let mut cfg = None;
        if self.mailbox.configure_seq() > self.applied_configure_seq {
            let mut loaded = None;
            for _ in 0..SEQLOCK_RETRIES {
                if let Some(pair) = self.mailbox.try_load_configure(self.applied_configure_seq) {
                    loaded = Some(pair);
                    break;
                }
            }
            if loaded.is_none() {
                clean = false;
            }
            cfg = loaded.filter(|(seq, _)| *seq < before_seq);
        }
        let scene = self
            .mailbox
            .load_scene(self.applied_scene_seq)
            .filter(|(seq, _)| *seq < before_seq);
        let stop = self.mailbox.next_stop(&self.applied_stop_seq, before_seq);
        let (cfg_seq, cfg_mix) = match cfg {
            Some((seq, mix)) => (Some(seq), Some(mix)),
            None => (None, None),
        };
        (earliest_item(cfg_seq, scene, stop), cfg_mix, clean)
    }

    #[cfg(test)]
    pub(super) fn engine(&self) -> &Engine {
        &self.engine
    }
}

fn earliest_item(
    cfg: Option<u64>,
    scene: Option<(u64, Option<Tag>)>,
    stop: Option<(u64, usize)>,
) -> Option<NextMailboxItem> {
    let mut best_seq = u64::MAX;
    let mut best = None;
    if let Some(seq) = cfg
        && seq < best_seq
    {
        best_seq = seq;
        best = Some(NextMailboxItem::Configure(seq));
    }
    if let Some((seq, tag)) = scene
        && seq < best_seq
    {
        best_seq = seq;
        best = Some(NextMailboxItem::Scene(seq, tag));
    }
    if let Some((seq, slot)) = stop
        && seq < best_seq
    {
        best = Some(NextMailboxItem::Stop(seq, slot));
    }
    best
}
