//! Top-level Guaia commands and their default key bindings.
//!
//! These are the *application-level* commands (open, save, quit, …).
//! Editor-internal commands (cursor movement, undo/redo, copy/paste,
//! find/replace, …) come from `gpui_component::input` and are not
//! re-declared here — see `SPEC.md §6`.

use gpui::{KeyBinding, actions};

actions!(
    guaia,
    [
        /// Replace the current buffer with an empty, untitled buffer.
        NewFile,
        /// Show a native file picker and load the chosen file.
        OpenFile,
        /// Save the current buffer. Falls back to `SaveFileAs` if untitled.
        SaveFile,
        /// Always show a save-as picker, even if the buffer has a path.
        SaveFileAs,
        /// Exit the application.
        Quit,
        /// Toggle soft word-wrap in the editor.
        ToggleWordWrap,
        /// Toggle the line-number gutter.
        ToggleLineNumbers,
        /// Switch between the light and dark theme.
        ToggleTheme,
        /// Increase the editor font size by one step.
        ZoomIn,
        /// Decrease the editor font size by one step.
        ZoomOut,
        /// Reset the editor font size to the default.
        ZoomReset,
        /// Show (or hide) the keyboard-shortcuts help overlay.
        ShowHelp,
    ]
);

/// Default Guaia-level key bindings.
///
/// These are registered with `None` context so they fire regardless of which
/// element currently holds focus.
pub fn key_bindings() -> Vec<KeyBinding> {
    vec![
        // File operations
        KeyBinding::new("ctrl-n", NewFile, None),
        KeyBinding::new("ctrl-o", OpenFile, None),
        KeyBinding::new("ctrl-s", SaveFile, None),
        KeyBinding::new("ctrl-shift-s", SaveFileAs, None),
        KeyBinding::new("ctrl-q", Quit, None),
        // View toggles
        KeyBinding::new("alt-z", ToggleWordWrap, None),
        KeyBinding::new("alt-l", ToggleLineNumbers, None),
        KeyBinding::new("ctrl-shift-t", ToggleTheme, None),
        // Zoom
        KeyBinding::new("ctrl-=", ZoomIn, None),
        KeyBinding::new("ctrl--", ZoomOut, None),
        KeyBinding::new("ctrl-0", ZoomReset, None),
        // Help overlay
        KeyBinding::new("f1", ShowHelp, None),
    ]
}
