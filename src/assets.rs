//! A minimal [`gpui::AssetSource`] that serves embedded binary assets.
//!
//! All assets are embedded at compile time via `include_bytes!` — no external
//! files are required at runtime and no extra crate dependency is needed.
//!
//! ## Adding new icons
//!
//! 1. Drop the `.svg` file into `assets/icons/`.
//! 2. Add a match arm below.
//!
//! ## Adding new fonts
//!
//! Fonts are NOT served via this `AssetSource` — gpui loads them through the
//! text system, not by path.  Register new fonts in `main.rs` by passing
//! their bytes to `cx.text_system().add_fonts()`.

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            // ── Icons ───────────────────────────────────────────────────────
            "icons/window-close.svg" => {
                include_bytes!("../assets/icons/window-close.svg")
            }
            "icons/window-maximize.svg" => {
                include_bytes!("../assets/icons/window-maximize.svg")
            }
            "icons/window-minimize.svg" => {
                include_bytes!("../assets/icons/window-minimize.svg")
            }
            "icons/window-restore.svg" => {
                include_bytes!("../assets/icons/window-restore.svg")
            }
            // Unknown path — return None so gpui silently skips it.
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(bytes)))
    }

    fn list(&self, _path: &str) -> anyhow::Result<Vec<SharedString>> {
        // Guaia never lists asset directories.
        Ok(vec![])
    }
}
