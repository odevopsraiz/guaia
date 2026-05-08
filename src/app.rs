//! The single Guaia view: title management, action handlers, and the
//! tiny status bar.
//!
//! Text storage and cursor handling are delegated to
//! `gpui_component::input::InputState` (see `SPEC.md §4`).
//!
//! # Why async dialogs?
//!
//! `rfd::FileDialog` (sync) spins a Win32 nested message loop while the
//! native picker is open.  gpui processes those messages and tries to
//! re-borrow its `App` `RefCell`, which is already borrowed by the action
//! handler — resulting in a `RefCell already borrowed` panic.
//!
//! `rfd::AsyncFileDialog` instead spawns a dedicated OS thread for the
//! dialog and returns a future that resolves when that thread finishes.
//! We await it inside `cx.spawn_in`, which releases the `App` borrow
//! while waiting, so there is no re-entrant borrow.
//!
//! # Why `suppress_next_change` instead of `loading`?
//!
//! gpui batches `InputEvent::Change` emissions into its effect queue and
//! flushes them **after** the current entity-update closure returns.  A
//! `loading = true … loading = false` guard placed around `input.set_value`
//! is therefore always reset by the time the event fires.
//! `suppress_next_change` is set before `set_value` and cleared *inside
//! the subscriber*, so the deferred event is still suppressed.

use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Render, Styled, Subscription, Window, anchored, deferred, div,
    hsla, point, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme, Theme, ThemeMode, TitleBar, Size, Sizable,
    input::{Input, InputEvent, InputState},
};

use crate::buffer::Buffer;
use crate::commands::{
    NewFile, OpenFile, Quit, SaveFile, SaveFileAs, ShowHelp, ToggleLineNumbers, ToggleTheme,
    ToggleWordWrap, ZoomIn, ZoomOut, ZoomReset,
};
use crate::io;

const TITLE_SUFFIX: &str = "— Guaia";
const DIRTY_DOT: &str = " ●";
/// Font family name as embedded in the FiraCode TTF name table.
const EDITOR_FONT: &str = "Fira Code";
/// Default editor font size in logical pixels.
const DEFAULT_FONT_SIZE: f32 = 14.0;
/// Smallest font size reachable via zoom.
const MIN_FONT_SIZE: f32 = 8.0;
/// Largest font size reachable via zoom.
const MAX_FONT_SIZE: f32 = 32.0;
/// Step size for each zoom-in / zoom-out action.
const ZOOM_STEP: f32 = 1.0;

pub struct Guaia {
    input: Entity<InputState>,
    buffer: Buffer,
    /// When true the *next* `InputEvent::Change` is ignored (it was emitted
    /// by `set_value`, not by the user).  Cleared inside the subscriber so
    /// that it is still set when the deferred event fires.
    suppress_next_change: bool,
    // -- View state ----------------------------------------------------------
    word_wrap: bool,
    line_numbers: bool,
    font_size: f32,
    show_help: bool,
    _subscriptions: Vec<Subscription>,
}

impl Guaia {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                // CodeEditor mode enables line numbers and indent guides by
                // default; pass an empty language tag since we have no
                // syntax highlighter in v1.
                .code_editor("")
                .placeholder("Type, paste, or press Ctrl+O to open a file…")
        });

        let change_subscription = cx.subscribe_in(&input, window, Self::on_input_event);

        let this = Self {
            input,
            buffer: Buffer::untitled(),
            suppress_next_change: false,
            word_wrap: true,
            line_numbers: true,
            font_size: DEFAULT_FONT_SIZE,
            show_help: false,
            _subscriptions: vec![change_subscription],
        };
        this.refresh_window_title(window);
        this
    }

    /// Focus the editor. Useful after programmatic content replacement.
    #[allow(dead_code)]
    pub fn focus_editor(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| {
            input.focus(window, cx);
        });
    }

    // -- Subscriptions -------------------------------------------------------

    fn on_input_event(
        &mut self,
        _state: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(event, InputEvent::Change) {
            return;
        }
        // Suppress the synthetic Change that fires when we load/clear the
        // buffer programmatically; clear the flag here (not in replace_text)
        // so it is still live when the deferred event arrives.
        if self.suppress_next_change {
            self.suppress_next_change = false;
            return;
        }
        if !self.buffer.is_dirty() {
            self.buffer.mark_dirty();
            self.refresh_window_title(window);
        }
        // Always notify so the status bar's cursor position stays current.
        cx.notify();
    }

    // -- Action handlers -----------------------------------------------------

    fn handle_new_file(&mut self, _: &NewFile, window: &mut Window, cx: &mut Context<Self>) {
        self.replace_text(String::new(), window, cx);
        self.buffer = Buffer::untitled();
        self.refresh_window_title(window);
        cx.notify();
    }

    /// Open a file using the native picker.
    ///
    /// Uses `rfd::AsyncFileDialog` so the Win32 dialog runs on its own
    /// thread and we release the `App` borrow while waiting.
    fn handle_open_file(&mut self, _: &OpenFile, window: &mut Window, cx: &mut Context<Self>) {
        let dialog = rfd::AsyncFileDialog::new()
            .set_title("Open file")
            .add_filter(
                "Text files",
                &[
                    "txt", "md", "log", "rs", "toml", "json", "yaml", "yml", "ini", "cfg",
                ],
            )
            .add_filter("All files", &["*"]);

        // `cx.spawn_in` releases the current App borrow before the async
        // block executes.  Inside we use `cx.update(|window, cx| { ... })`
        // to re-enter a fresh App borrow, with access to Window.
        cx.spawn_in(window, async move |view, cx| {
            let Some(handle) = dialog.pick_file().await else {
                return;
            };
            let path = handle.path().to_path_buf();

            // File I/O on the main thread is acceptable for a
            // Notepad-replacement: even a 1 MiB file reads in < 50 ms.
            let loaded = io::read_text_file(&path);

            cx.update(|window, cx| {
                view.update(cx, |this, cx| match loaded {
                    Ok(ref loaded) => {
                        this.replace_text(loaded.text.clone(), window, cx);
                        this.buffer = Buffer::from_loaded(path.clone(), loaded);
                        this.refresh_window_title(window);
                        cx.notify();
                    }
                    Err(ref err) => {
                        tracing::warn!(error = ?err, "failed to open file");
                    }
                })
                .ok()
            })
            .ok();
        })
        .detach();
    }

    /// Save to the current path, or fall through to save-as if untitled.
    fn handle_save_file(&mut self, _: &SaveFile, window: &mut Window, cx: &mut Context<Self>) {
        if self.buffer.path().is_none() {
            // No path yet — delegate to the async save-as flow.
            self.spawn_save_as(window, cx);
            return;
        }
        self.write_to_disk(window, cx);
    }

    /// Always prompt for a new path then save.
    fn handle_save_file_as(&mut self, _: &SaveFileAs, window: &mut Window, cx: &mut Context<Self>) {
        self.spawn_save_as(window, cx);
    }

    fn handle_quit(&mut self, _: &Quit, _window: &mut Window, cx: &mut Context<Self>) {
        cx.quit();
    }

    fn handle_toggle_word_wrap(
        &mut self,
        _: &ToggleWordWrap,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.word_wrap = !self.word_wrap;
        let new_wrap = self.word_wrap;
        self.input.update(cx, |input, cx| {
            input.set_soft_wrap(new_wrap, window, cx);
        });
        cx.notify();
    }

    fn handle_toggle_line_numbers(
        &mut self,
        _: &ToggleLineNumbers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.line_numbers = !self.line_numbers;
        let new_ln = self.line_numbers;
        self.input.update(cx, |input, cx| {
            input.set_line_number(new_ln, window, cx);
        });
        cx.notify();
    }

    fn handle_toggle_theme(
        &mut self,
        _: &ToggleTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let new_mode = if cx.theme().is_dark() {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        Theme::change(new_mode, Some(window), cx);
        cx.notify();
    }

    fn handle_zoom_in(&mut self, _: &ZoomIn, _window: &mut Window, cx: &mut Context<Self>) {
        self.font_size = (self.font_size + ZOOM_STEP).min(MAX_FONT_SIZE);
        cx.notify();
    }

    fn handle_zoom_out(&mut self, _: &ZoomOut, _window: &mut Window, cx: &mut Context<Self>) {
        self.font_size = (self.font_size - ZOOM_STEP).max(MIN_FONT_SIZE);
        cx.notify();
    }

    fn handle_zoom_reset(&mut self, _: &ZoomReset, _window: &mut Window, cx: &mut Context<Self>) {
        self.font_size = DEFAULT_FONT_SIZE;
        cx.notify();
    }

    fn handle_show_help(&mut self, _: &ShowHelp, _window: &mut Window, cx: &mut Context<Self>) {
        self.show_help = !self.show_help;
        cx.notify();
    }

    // -- Internals -----------------------------------------------------------

    /// Show a save-as dialog asynchronously and, if confirmed, save.
    ///
    /// Split out so both `handle_save_file` (untitled path) and
    /// `handle_save_file_as` can share it without double-borrowing.
    fn spawn_save_as(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let suggested = io::display_file_name(self.buffer.path());
        let dialog = rfd::AsyncFileDialog::new()
            .set_title("Save as")
            .set_file_name(suggested);

        cx.spawn_in(window, async move |view, cx| {
            let Some(handle) = dialog.save_file().await else {
                return;
            };
            let path = handle.path().to_path_buf();

            cx.update(|window, cx| {
                view.update(cx, |this, cx| {
                    this.buffer.set_path(path.clone());
                    this.write_to_disk(window, cx);
                })
                .ok()
            })
            .ok();
        })
        .detach();
    }

    /// Replace the editor's text with `text` and set `suppress_next_change`
    /// so the deferred synthetic `InputEvent::Change` does not mark the
    /// buffer dirty.
    fn replace_text(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        // Set the flag BEFORE queuing the Change — the event fires after
        // this closure returns (effect flush), by which time we must still
        // have the flag set.
        self.suppress_next_change = true;
        self.input.update(cx, |input, cx| {
            input.set_value(text, window, cx);
        });
    }

    fn write_to_disk(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.buffer.path().cloned() else {
            return;
        };
        let text = self.input.read(cx).value().to_string();
        match io::write_text_file(
            &path,
            &text,
            self.buffer.encoding(),
            self.buffer.line_ending(),
        ) {
            Ok(()) => {
                self.buffer.mark_clean();
                self.refresh_window_title(window);
                cx.notify();
            }
            Err(err) => {
                tracing::warn!(error = ?err, "failed to save file");
            }
        }
    }

    fn refresh_window_title(&self, window: &mut Window) {
        let name = io::display_file_name(self.buffer.path());
        let dirty = if self.buffer.is_dirty() {
            DIRTY_DOT
        } else {
            ""
        };
        window.set_window_title(&format!("{name}{dirty} {TITLE_SUFFIX}"));
    }

    // -- Rendering -----------------------------------------------------------

    fn render_title_bar(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let name = io::display_file_name(self.buffer.path());
        let dirty = if self.buffer.is_dirty() {
            DIRTY_DOT
        } else {
            ""
        };
        let label = format!("{name}{dirty}");

        TitleBar::new()
            // Left: empty flex spacer (mirrors the right side so the label is centered)
            .child(div().flex_1())
            // Center: file name + dirty dot
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .text_size(px(13.))
                    .text_color(theme.foreground)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(label),
            )
            // Right: empty flex spacer
            .child(div().flex_1())
    }

    fn render_help_overlay(&self, window: &mut Window, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let vs = window.viewport_size();
        let version = env!("CARGO_PKG_VERSION");

        let state_line = format!(
            "v{version}  ·  Fira Code {size:.0}px  ·  {mode}  ·  wrap {wrap}  ·  ln {ln}",
            size = self.font_size,
            mode = if theme.is_dark() { "dark" } else { "light" },
            wrap = if self.word_wrap { "on" } else { "off" },
            ln = if self.line_numbers { "on" } else { "off" },
        );

        // ── helpers ────────────────────────────────────────────────────────
        let section_label = |label: &'static str| {
            div()
                .mt(px(16.))
                .mb(px(4.))
                .text_size(px(10.))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.muted_foreground)
                .child(label)
        };

        let row = |key: &'static str, desc: &'static str| {
            div()
                .flex()
                .items_baseline()
                .py(px(2.))
                .child(
                    div()
                        .w(px(148.))
                        .flex_shrink_0()
                        .font_family(EDITOR_FONT)
                        .text_size(px(12.))
                        .text_color(theme.foreground)
                        .child(key),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(theme.muted_foreground)
                        .child(desc),
                )
        };

        // ── card content ───────────────────────────────────────────────────
        let card = div()
            .id("help-card")
            // Stop clicks from bubbling up to the backdrop dismissal handler.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .occlude()
            .bg(theme.background)
            .border_1()
            .border_color(theme.border)
            .rounded(px(12.))
            .p(px(24.))
            .w(px(460.))
            // ── title ──
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.foreground)
                    .mb(px(4.))
                    .child("Keyboard Shortcuts"),
            )
            // ── file section ──
            .child(section_label("FILE"))
            .child(row("Ctrl+N", "New file"))
            .child(row("Ctrl+O", "Open…"))
            .child(row("Ctrl+S", "Save"))
            .child(row("Ctrl+Shift+S", "Save As…"))
            .child(row("Ctrl+Q", "Quit"))
            // ── view section ──
            .child(section_label("VIEW"))
            .child(row("Alt+Z", "Toggle word wrap"))
            .child(row("Alt+L", "Toggle line numbers"))
            .child(row("Ctrl+Shift+T", "Toggle theme  (or click \"Light\" / \"Dark\" in status bar)"))
            .child(row("Ctrl+=  /  Ctrl+−", "Zoom in / out"))
            .child(row("Ctrl+0", "Reset zoom"))
            // ── edit section ──
            .child(section_label("EDIT  (built-in)"))
            .child(row("Ctrl+Z  /  Ctrl+Y", "Undo / Redo"))
            .child(row("Ctrl+X / C / V", "Cut / Copy / Paste"))
            .child(row("Ctrl+F", "Find / Replace"))
            .child(row("Ctrl+A", "Select all"))
            // ── navigation section ──
            .child(section_label("NAVIGATION  (built-in)"))
            .child(row("Ctrl+Left / Right", "Move by word"))
            .child(row("Ctrl+Shift+Left/Right", "Select by word"))
            .child(row("Home  /  End", "Start / end of line"))
            .child(row("Shift+Home / End", "Select to line start/end"))
            .child(row("Ctrl+Home / End", "Jump to document start/end"))
            .child(row("Ctrl+Shift+Home/End", "Select to document start/end"))
            .child(row("PgUp  /  PgDn", "Scroll by page"))
            // ── state footer ──
            .child(
                div()
                    .mt(px(16.))
                    .pt(px(12.))
                    .border_t_1()
                    .border_color(theme.border)
                    .text_size(px(11.))
                    .text_color(theme.muted_foreground)
                    .font_family(EDITOR_FONT)
                    .child(state_line),
            )
            .child(
                div()
                    .mt(px(8.))
                    .text_size(px(11.))
                    .text_color(theme.muted_foreground)
                    .child("Click outside or press F1 to close"),
            );

        // ── full-viewport backdrop ─────────────────────────────────────────
        deferred(
            anchored()
                .position(point(px(0.), px(0.)))
                .snap_to_window()
                .child(
                    div()
                        .id("help-backdrop")
                        .occlude()
                        .w(vs.width)
                        .h(vs.height)
                        // Semi-transparent black works on both light and dark themes.
                        .bg(hsla(0., 0., 0., 0.45))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.show_help = false;
                                cx.notify();
                            }),
                        )
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(card),
                ),
        )
    }

    fn render_status_bar(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let pos = self.input.read(cx).cursor_position();
        let line = pos.line + 1;
        let col = pos.character + 1;
        let dirty_marker = if self.buffer.is_dirty() { "●" } else { " " };
        let wrap_marker = if self.word_wrap { "  ·  wrap" } else { "" };
        let size_marker = if (self.font_size - DEFAULT_FONT_SIZE).abs() > f32::EPSILON {
            format!("  ·  {:.0}px", self.font_size)
        } else {
            String::new()
        };
        let label = format!(
            "{enc}  ·  {eol}  ·  Ln {line}, Col {col}{size_marker}{wrap_marker}  ·  {dirty_marker}",
            enc = self.buffer.encoding(),
            eol = self.buffer.line_ending(),
        );

        // Clickable theme pill on the right side of the status bar.
        let theme_label = if theme.is_dark() { "Dark" } else { "Light" };
        let theme_pill = div()
            .id("theme-toggle")
            .cursor_pointer()
            .px(px(6.))
            .rounded(px(4.))
            .hover(|s| s.bg(gpui::rgba(0x8080800d)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.handle_toggle_theme(&ToggleTheme, window, cx);
                }),
            )
            .child(theme_label);

        div()
            .h(px(26.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .px(px(12.))
            .border_t_1()
            .border_color(theme.border)
            .text_size(px(12.))
            .text_color(theme.muted_foreground)
            .child(div().child(label))
            .child(theme_pill)
    }
}

impl Render for Guaia {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        div()
            .key_context("Guaia")
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .on_action(cx.listener(Self::handle_new_file))
            .on_action(cx.listener(Self::handle_open_file))
            .on_action(cx.listener(Self::handle_save_file))
            .on_action(cx.listener(Self::handle_save_file_as))
            .on_action(cx.listener(Self::handle_quit))
            .on_action(cx.listener(Self::handle_toggle_word_wrap))
            .on_action(cx.listener(Self::handle_toggle_line_numbers))
            .on_action(cx.listener(Self::handle_toggle_theme))
            .on_action(cx.listener(Self::handle_zoom_in))
            .on_action(cx.listener(Self::handle_zoom_out))
            .on_action(cx.listener(Self::handle_zoom_reset))
            .on_action(cx.listener(Self::handle_show_help))
            .child(self.render_title_bar(cx))
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    // Font family is set here so it propagates to the entire
                    // editor subtree via the gpui text-style stack.
                    // Font SIZE is routed through Input::with_size so it
                    // doesn't get overridden by Input::render's
                    // `.input_text_size(self.size)` call (which hardcodes
                    // text-sm for the default Size::Medium).
                    .font_family(EDITOR_FONT)
                    .child(
                        Input::new(&self.input)
                            .appearance(false)
                            .h_full()
                            .with_size(Size::Size(px(self.font_size))),
                    ),
            )
            .child(self.render_status_bar(cx))
            .when(self.show_help, |this| {
                this.child(self.render_help_overlay(window, cx))
            })
    }
}

impl Focusable for Guaia {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}
