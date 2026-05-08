//! Build script — embeds the application icon into the Windows binary.
//!
//! Windows reads the icon for Explorer, the taskbar, and Alt+Tab directly
//! from the PE resource section of the `.exe`.  The `winresource` crate
//! compiles a tiny `.rc` resource script and links it in during the build.
//!
//! The icon file must be a proper multi-resolution `.ico` placed at
//! `assets/icons/app.ico`.  If it is absent the build still succeeds (no
//! icon is embedded), so developers without the artwork can still compile.
//!
//! # Recommended ICO contents
//!
//! | Size    | Use                                              |
//! |---------|--------------------------------------------------|
//! | 16×16   | Taskbar (small), Explorer list view              |
//! | 32×32   | Explorer default, dialog title bars              |
//! | 48×48   | Explorer "medium icons" view                     |
//! | 256×256 | Explorer "large / extra-large icons", high-DPI   |
//!
//! All four sizes in a single `.ico` file covers every common scenario on
//! Windows 10/11.  Tools like GIMP, Inkscape (via plug-in), or `magick`
//! (ImageMagick) can produce them.

fn main() {
    // CARGO_CFG_TARGET_OS reflects the *target* platform, not the build host,
    // so this works correctly for cross-compilation too.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let ico = "assets/icons/app.ico";
        if std::path::Path::new(ico).exists() {
            winresource::WindowsResource::new()
                .set_icon(ico)
                .compile()
                .expect("failed to embed app icon into Windows resources");
        } else {
            // Warn but don't fail — useful during initial development before
            // the final artwork is ready.
            println!(
                "cargo:warning=app icon not found at {ico}; \
                 the .exe will have no icon in Explorer / taskbar"
            );
        }
    }
}
