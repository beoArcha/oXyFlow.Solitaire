use super::audition::{Audition, SeekAudition};
use super::listen::Listen;
use crate::library::{Mix, SoundKey, Tag};

/// Copy-only control command processed by [`super::Engine::apply`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "Command must stay Copy for allocation-free real-time delivery; boxing Mix would allocate"
)]
pub enum Command {
    Configure(Mix),
    Scene(Option<Tag>),
    HoldMusic(bool),
    Play(SoundKey),
    Stop(Tag),
    Audition(Audition),
    SeekAudition(SeekAudition),
    AuditionSpeed(u8),
    Listen(Listen),
    EndAudition,
}
