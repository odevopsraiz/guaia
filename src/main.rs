//! Application entry point.
//!
//! Responsibilities:
//! 1. Initialise tracing.
//! 2. Initialise gpui-component (registers theme, actions, key bindings for
//!    the built-in input widget).
//! 3. Register the Guaia-level key bindings.
//! 4. Open the single editor window.

// On Windows release builds, suppress the console window.
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod app;
mod assets;
mod buffer;
mod commands;
mod io;

use gpui::{App, AppContext, Application, Bounds, WindowBounds, WindowOptions, px, size};
use gpui_component::{Root, TitleBar};

/// FiraCode Regular — the only weight needed for a plain-text editor.
/// Bold is omitted: there is no bold formatting in plain text, so shipping
/// it would add ~312 KB for zero benefit.
const FIRA_CODE_REGULAR: &[u8] = include_bytes!("../assets/fonts/FiraCode-Regular.ttf");

fn main() {
    tracing_subscriber::fmt::init();

    Application::new()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            // Register FiraCode so it is available under the family name
            // "Fira Code" throughout the entire gpui text system.
            cx.text_system()
                .add_fonts(vec![std::borrow::Cow::Borrowed(FIRA_CODE_REGULAR)])
                .expect("failed to register FiraCode Regular");

            // Initialise the component library (theme, action registry, keymaps
            // for the Input widget, etc.).
            gpui_component::init(cx);

            // Register the top-level Guaia key bindings.
            cx.bind_keys(commands::key_bindings());

            let bounds = Bounds::centered(None, size(px(960.), px(680.)), cx);

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitleBar::title_bar_options()),
                    ..Default::default()
                },
                |window, cx| {
                    cx.new(|cx: &mut gpui::Context<Root>| {
                        let view = cx.new(|cx| app::Guaia::new(window, cx));
                        Root::new(view, window, cx)
                    })
                },
            )
            .expect("failed to open Guaia window");
        });
}
