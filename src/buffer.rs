//! Per-document metadata: where it lives on disk, how it was encoded,
//! whether it has unsaved changes.
//!
//! Text storage and cursor state live inside
//! `gpui_component::input::InputState`; this struct is *only* metadata.
//! See `SPEC.md §4`.

use std::path::PathBuf;

use crate::io::{Encoding, LineEnding, LoadedFile};

#[derive(Debug, Clone)]
pub struct Buffer {
    path: Option<PathBuf>,
    encoding: Encoding,
    line_ending: LineEnding,
    dirty: bool,
}

impl Buffer {
    /// A fresh, untitled buffer with platform-default line endings and
    /// UTF-8 (no BOM) encoding.
    pub fn untitled() -> Self {
        Self {
            path: None,
            encoding: Encoding::Utf8,
            line_ending: LineEnding::platform_default(),
            dirty: false,
        }
    }

    /// Build a buffer from a successful [`LoadedFile`]. The buffer starts
    /// clean — the on-disk version is the in-memory version.
    pub fn from_loaded(path: PathBuf, loaded: &LoadedFile) -> Self {
        Self {
            path: Some(path),
            encoding: loaded.encoding,
            line_ending: loaded.line_ending,
            dirty: false,
        }
    }

    pub fn path(&self) -> Option<&PathBuf> {
        self.path.as_ref()
    }

    pub fn set_path(&mut self, path: PathBuf) {
        self.path = Some(path);
    }

    pub fn encoding(&self) -> Encoding {
        self.encoding
    }

    pub fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }
}

impl Default for Buffer {
    fn default() -> Self {
        Self::untitled()
    }
}
