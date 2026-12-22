//! A handle to a sound in a library and one sound cut to a number of frames for an audition.
//! Both the library that loads the sounds and the engine that plays them use these values, so
//! they live apart from both.

/// Compact handle to a logical sound id in a library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SoundKey(pub(crate) u16);

/// One sound and the most frames of it that are rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clip {
    pub sound: SoundKey,
    pub frames: u32,
}
