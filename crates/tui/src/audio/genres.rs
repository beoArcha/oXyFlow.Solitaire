use serde::{Deserialize, Serialize};

/// A music genre in the shared music catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MusicGenre {
    Jazz,
    Pop,
    Electro,
    Calm,
    /// Winter holiday carols; a player turns it on, it is never on by default.
    Holiday,
}

impl MusicGenre {
    pub const ALL: [Self; 5] = [
        Self::Jazz,
        Self::Pop,
        Self::Electro,
        Self::Calm,
        Self::Holiday,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Jazz => "jazz",
            Self::Pop => "pop",
            Self::Electro => "electro",
            Self::Calm => "calm",
            Self::Holiday => "holiday",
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
            Self::Holiday => "audio.genre.holiday",
        }
    }
}

/// Which music genres may play. At least one stays enabled; a save that enables none loads as
/// [`MusicGenres::DEFAULT`], and a save without a genre takes that genre's default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "MusicGenresFile")]
pub struct MusicGenres {
    pub jazz: bool,
    pub pop: bool,
    pub electro: bool,
    pub calm: bool,
    pub holiday: bool,
}

#[derive(Deserialize)]
#[serde(default)]
struct MusicGenresFile {
    jazz: bool,
    pop: bool,
    electro: bool,
    calm: bool,
    holiday: bool,
}

impl Default for MusicGenresFile {
    fn default() -> Self {
        let MusicGenres {
            jazz,
            pop,
            electro,
            calm,
            holiday,
        } = MusicGenres::DEFAULT;
        Self {
            jazz,
            pop,
            electro,
            calm,
            holiday,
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
            holiday: file.holiday,
        };
        if genres.is_empty() {
            Self::DEFAULT
        } else {
            genres
        }
    }
}

impl MusicGenres {
    pub const ALL: Self = Self {
        jazz: true,
        pop: true,
        electro: true,
        calm: true,
        holiday: true,
    };
    pub const NONE: Self = Self {
        jazz: false,
        pop: false,
        electro: false,
        calm: false,
        holiday: false,
    };
    /// Every genre except the holiday carols, which play only when a player asks for them.
    pub const DEFAULT: Self = Self {
        holiday: false,
        ..Self::ALL
    };

    pub const fn contains(self, genre: MusicGenre) -> bool {
        match genre {
            MusicGenre::Jazz => self.jazz,
            MusicGenre::Pop => self.pop,
            MusicGenre::Electro => self.electro,
            MusicGenre::Calm => self.calm,
            MusicGenre::Holiday => self.holiday,
        }
    }

    pub fn set(&mut self, genre: MusicGenre, enabled: bool) {
        match genre {
            MusicGenre::Jazz => self.jazz = enabled,
            MusicGenre::Pop => self.pop = enabled,
            MusicGenre::Electro => self.electro = enabled,
            MusicGenre::Calm => self.calm = enabled,
            MusicGenre::Holiday => self.holiday = enabled,
        }
    }

    pub const fn is_empty(self) -> bool {
        !(self.jazz || self.pop || self.electro || self.calm || self.holiday)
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
        Self::DEFAULT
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
