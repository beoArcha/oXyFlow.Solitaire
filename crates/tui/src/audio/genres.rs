use serde::{Deserialize, Serialize};

/// A music genre in the shared music catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MusicGenre {
    Jazz,
    Pop,
    Electro,
    Calm,
}

impl MusicGenre {
    pub const ALL: [Self; 4] = [Self::Jazz, Self::Pop, Self::Electro, Self::Calm];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Jazz => "jazz",
            Self::Pop => "pop",
            Self::Electro => "electro",
            Self::Calm => "calm",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|genre| genre.id() == id)
    }

    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Jazz => "audio.genre.jazz",
            Self::Pop => "audio.genre.pop",
            Self::Electro => "audio.genre.electro",
            Self::Calm => "audio.genre.calm",
        }
    }
}

/// Which music genres may play. At least one stays enabled; an empty save loads as all genres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "MusicGenresFile")]
pub struct MusicGenres {
    pub jazz: bool,
    pub pop: bool,
    pub electro: bool,
    pub calm: bool,
}

#[derive(Deserialize)]
#[serde(default)]
struct MusicGenresFile {
    jazz: bool,
    pop: bool,
    electro: bool,
    calm: bool,
}

impl Default for MusicGenresFile {
    fn default() -> Self {
        Self {
            jazz: true,
            pop: true,
            electro: true,
            calm: true,
        }
    }
}

impl From<MusicGenresFile> for MusicGenres {
    fn from(file: MusicGenresFile) -> Self {
        let genres = Self {
            jazz: file.jazz,
            pop: file.pop,
            electro: file.electro,
            calm: file.calm,
        };
        if genres.is_empty() { Self::ALL } else { genres }
    }
}

impl MusicGenres {
    pub const ALL: Self = Self {
        jazz: true,
        pop: true,
        electro: true,
        calm: true,
    };
    pub const NONE: Self = Self {
        jazz: false,
        pop: false,
        electro: false,
        calm: false,
    };

    pub const fn contains(self, genre: MusicGenre) -> bool {
        match genre {
            MusicGenre::Jazz => self.jazz,
            MusicGenre::Pop => self.pop,
            MusicGenre::Electro => self.electro,
            MusicGenre::Calm => self.calm,
        }
    }

    pub fn set(&mut self, genre: MusicGenre, enabled: bool) {
        match genre {
            MusicGenre::Jazz => self.jazz = enabled,
            MusicGenre::Pop => self.pop = enabled,
            MusicGenre::Electro => self.electro = enabled,
            MusicGenre::Calm => self.calm = enabled,
        }
    }

    pub const fn is_empty(self) -> bool {
        !(self.jazz || self.pop || self.electro || self.calm)
    }

    /// Toggles one genre, unless that would leave no genre enabled.
    pub fn toggled(mut self, genre: MusicGenre) -> Self {
        let enabled = self.contains(genre);
        if enabled {
            let mut without = self;
            without.set(genre, false);
            if without.is_empty() {
                return self;
            }
        }
        self.set(genre, !enabled);
        self
    }
}

impl Default for MusicGenres {
    fn default() -> Self {
        Self::ALL
    }
}

/// Where background music plays when enabled: `InGameOnly` ("Game only") or `Everywhere`
/// ("Game and main menu").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MusicPlace {
    #[default]
    InGameOnly,
    Everywhere,
}
