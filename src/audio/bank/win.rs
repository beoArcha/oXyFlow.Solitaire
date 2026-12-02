//! Shared win celebration sounds loaded from `assets/audio/win/*.mid`.

use std::sync::Arc;

use oxysol_tui::CelebrationId;
use oxysol_tui::celebration::PLACEHOLDER_SOUND_FILE;
use thiserror::Error;

use super::find_win_file;
use crate::audio::sequence::{Sequence, SequenceError};

/// Failure to load the shared win celebration sounds.
#[derive(Debug, Error)]
pub enum WinSoundsError {
    #[error("win celebration placeholder `{file}` is missing")]
    MissingPlaceholder { file: String },
    #[error("win celebration `{id}` file `{file}` is not a Standard MIDI File")]
    Midi {
        id: String,
        file: String,
        #[source]
        source: SequenceError,
    },
}

/// Shared win celebration sequences parsed at the output sample rate.
#[derive(Debug, Clone, Default)]
pub struct WinSounds {
    sequences: [Option<Arc<Sequence>>; CelebrationId::ALL.len()],
}

impl WinSounds {
    /// Loads the embedded win celebration sounds at `sample_rate`.
    pub fn load(sample_rate: u32) -> Result<Self, WinSoundsError> {
        Self::build(find_win_file, sample_rate)
    }

    /// Builds the win sound table from `lookup`, falling back to the placeholder for any
    /// celebration id whose own MIDI file is not yet present.
    pub fn build<'a>(
        lookup: impl Fn(&str) -> Option<&'a [u8]>,
        sample_rate: u32,
    ) -> Result<Self, WinSoundsError> {
        let placeholder_bytes =
            lookup(PLACEHOLDER_SOUND_FILE).ok_or_else(|| WinSoundsError::MissingPlaceholder {
                file: PLACEHOLDER_SOUND_FILE.to_owned(),
            })?;
        let placeholder = Arc::new(Sequence::from_midi(placeholder_bytes, sample_rate).map_err(
            |source| WinSoundsError::Midi {
                id: CelebrationId::Fireworks1.id().to_owned(),
                file: PLACEHOLDER_SOUND_FILE.to_owned(),
                source,
            },
        )?);
        let mut sequences: [Option<Arc<Sequence>>; CelebrationId::ALL.len()] = Default::default();
        for id in CelebrationId::ALL {
            let file = id.sound_file();
            let sequence = match lookup(file) {
                Some(bytes) if file != PLACEHOLDER_SOUND_FILE => {
                    Arc::new(Sequence::from_midi(bytes, sample_rate).map_err(|source| {
                        WinSoundsError::Midi {
                            id: id.id().to_owned(),
                            file: file.to_owned(),
                            source,
                        }
                    })?)
                }
                _ => Arc::clone(&placeholder),
            };
            sequences[id.index()] = Some(sequence);
        }
        Ok(Self { sequences })
    }

    /// Returns the loaded sequence for `id`, if win sounds were loaded.
    pub fn get(&self, id: CelebrationId) -> Option<Arc<Sequence>> {
        self.sequences[id.index()].as_ref().map(Arc::clone)
    }

    /// True when no win sound sequences are loaded.
    pub fn is_empty(&self) -> bool {
        self.sequences.iter().all(Option::is_none)
    }
}
