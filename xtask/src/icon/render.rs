//! SVG rasterization through the shared `oxysol-snapshot` crate.

use std::fs;
use std::path::Path;

use oxysol_snapshot::{Canvas, SvgTree};

use super::IconError;

const MAX_SMALL_SIZE: u32 = 24;
const MAX_MEDIUM_SIZE: u32 = 40;

/// Which hand-tuned source is used for a pixel size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Small,
    Medium,
    Full,
}

impl Source {
    pub fn for_size(size: u32) -> Self {
        if size <= MAX_SMALL_SIZE {
            Self::Small
        } else if size <= MAX_MEDIUM_SIZE {
            Self::Medium
        } else {
            Self::Full
        }
    }

    fn file_name(self) -> &'static str {
        match self {
            Self::Small => "oxysol-16.svg",
            Self::Medium => "oxysol-32.svg",
            Self::Full => "oxysol.svg",
        }
    }
}

pub struct Sources {
    small: SvgTree,
    medium: SvgTree,
    full: SvgTree,
}

impl Sources {
    pub fn load(dir: &Path) -> Result<Self, IconError> {
        Ok(Self {
            small: load_tree(&dir.join(Source::Small.file_name()))?,
            medium: load_tree(&dir.join(Source::Medium.file_name()))?,
            full: load_tree(&dir.join(Source::Full.file_name()))?,
        })
    }

    pub fn render(&self, size: u32) -> Result<Canvas, IconError> {
        let tree = match Source::for_size(size) {
            Source::Small => &self.small,
            Source::Medium => &self.medium,
            Source::Full => &self.full,
        };
        render_tree(tree, size)
    }
}

fn load_tree(path: &Path) -> Result<SvgTree, IconError> {
    let data = fs::read(path).map_err(|source| IconError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    SvgTree::from_bytes(&data).map_err(|source| IconError::Svg {
        path: path.to_path_buf(),
        source,
    })
}

pub fn render_tree(tree: &SvgTree, size: u32) -> Result<Canvas, IconError> {
    tree.render_size(size, size)
        .map_err(|_| IconError::Canvas { size })
}

pub fn encode(size: u32, canvas: &Canvas) -> Result<Vec<u8>, IconError> {
    canvas
        .encode_png()
        .map_err(|source| IconError::Encode { size, source })
}
