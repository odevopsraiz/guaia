# Guaia — Agent Context

> Quick-start file for a new agent thread. Read this before touching any code.
> Keep it up to date as the project evolves.

---

## What this is

A **minimal Windows notepad replacement** written in Rust on top of
[gpui](https://crates.io/crates/gpui) (Zed's UI framework) and
[gpui-component](https://crates.io/crates/gpui-component).
One window, one buffer, open → edit → save. See `SPEC.md` for the full
design contract (scope is deliberately capped — read §2 before adding anything).

---

## Repo layout

```
src/
  main.rs       — entry point: font registration, gpui init, window open
  app.rs        — Guaia view (all UI state, action handlers, rendering)
  commands.rs   — actions!() declarations + key_bindings()
  assets.rs     — AssetSource impl (serves SVG icons by path)
  buffer.rs     — file metadata only (path, encoding, line-ending, dirty)
  io.rs         — UTF-8/16 detection, LF/CRLF read-write
build.rs        — embeds assets/icons/app.ico into the Windows PE binary
assets/
  fonts/FiraCode-Regular.ttf   — embedded at compile time via include_bytes!
  icons/app.ico                — Windows taskbar/Explorer icon (user-supplied)
  icons/window-{close,maximize,minimize,restore}.svg
vendor/gpui-component/         — local patch of gpui-component 0.5.1
  (only five files differ from upstream — see "Vendor patches" below)
```

---

## Key technical decisions

### Fonts
- **FiraCode Regular only** — embedded in `main.rs` as a `&'static [u8]`
  constant, registered with `cx.text_system().add_fonts()` before
  `gpui_component::init(cx)`.
- Family name in the TTF name table: **`"Fira Code"`** — this is what
  `.font_family("Fira Code")` resolves to.
- Bold was deliberately omitted (~312 KB, never used by a plain-text editor).
- Fonts are **not** served via `AssetSource` — the `load()` method is only
  for icon/image lookups. Adding fonts there caused a silent double-embed.

### Editor mode
- `InputState` uses `.code_editor("")` — this is `CodeEditor` mode with an
  empty language string. It enables **line numbers** and indent guides.
- Empty language → highlighter is intentionally skipped (see vendor patch §3).
  Without the patch, gpui-component's `tree-sitter-languages` feature is
  absent, so its `Language` enum has only one variant (`Json`) and the
  registry silently falls back to JSON highlighting — that is what was
  making **numbers turn blue**.

### View state on `Guaia`
| Field | Default | Toggled by |
|---|---|---|
| `word_wrap: bool` | `true` | `Alt+Z` → `set_soft_wrap()` on InputState |
| `line_numbers: bool` | `true` | `Alt+L` → `set_line_number()` on InputState |
| `font_size: f32` | `14.0` | `Ctrl+=/-/0` → re-renders editor div |
| `show_help: bool` | `false` | `F1` → renders help overlay via `deferred()` |

Theme is global — `Theme::change(ThemeMode::Dark/Light, Some(window), cx)`
toggles it; no field needed on `Guaiamum`.

### Status bar
Format: `{enc}  ·  {eol}  ·  Ln {n}, Col {n}  [·  {size}px]  [·  wrap]  ·  {●/ }`
- `{size}px` only shown when font size ≠ 14.
- `wrap` only shown when word wrap is on.

### F1 help overlay
Rendered via `deferred()` + `anchored()` at viewport origin, full-size
semi-transparent backdrop (`hsla(0,0,0,0.45)`), centred card.
- Backdrop `on_mouse_down` → closes overlay.
- Card `on_mouse_down` → `cx.stop_propagation()` (prevents card clicks
  from bubbling to backdrop).
- `FluentBuilder` must be imported (`use gpui::prelude::FluentBuilder as _`)
  for `.when()` to work on `Div`.

---

## Vendor patches

Four files in `vendor/gpui-component/src/` differ from upstream 0.5.1.
The patch is activated via `[patch.crates-io]` in `Cargo.toml`.

### 1. `src/input/popovers/context_menu.rs`
**Problem:** In `CodeEditor` mode the right-click menu always showed
"Go to Definition" and "Show Code Actions" as disabled items, even with
no LSP providers registered.  
**Fix:** Changed `when(is_code_editor, …)` guards to `when(has_goto_definition, …)`
and `when(has_code_action, …)` — items only appear when a provider exists.

### 2. `src/input/element.rs`
**Problem:** Line-number gutter was painted with `editor_background()` —
identical to the text-area background — so there was no visual separation.  
**Fix:**
- Background colour: `editor_background()` → `cx.theme().muted`
  (`#f5f5f5` light / `#262626` dark — the theme's recessed-surface token).
- Gutter width: `line_number_width - LINE_NUMBER_RIGHT_MARGIN` →
  `line_number_width` (the right margin becomes inner padding of the
  muted band, giving a flush edge).

### 3. `src/input/mode.rs`
**Problem:** `update_highlighter` built a `SyntaxHighlighter` even for
an empty language string. Without `tree-sitter-languages` feature, the
registry has only JSON and falls back to it, colouring numbers blue etc.  
**Fix:** `if language.is_empty() { return; }` before `SyntaxHighlighter::new`.

### 4. `src/input/state.rs`
**Problem:** On Windows, there was no way to jump to the very start or end of
the document with the keyboard. The macOS equivalents (`cmd-↑/↓`) were bound
but the corresponding Windows bindings were absent.  
**Fix:** Added four non-macOS bindings in `init()`:
- `ctrl-home` → `MoveToStart`
- `ctrl-end` → `MoveToEnd`
- `ctrl-shift-home` → `SelectToStart`
- `ctrl-shift-end` → `SelectToEnd`

### 5. `src/styled.rs`
**Problem:** `input_text_size` for the `Size::Size(pixels)` variant applied a
`× 0.875` scaling factor. This caused `Ctrl+=/-/0` zoom to have no visible
effect — `Input::render`'s own `.input_text_size(Size::Medium)` call (which
expands to `text_sm`) overrode the `text_size` set on the parent `div`.  
**Fix:** `Size::Size(size) => self.text_size(size * 0.875)` →
`self.text_size(size)`. The 0.875 factor is a form-input convention; an
explicit pixel value should be used as-is. The zoom path in `app.rs` was also
updated to route font size through
`Input::with_size(Size::Size(px(self.font_size)))` so `input_text_size` sees
the custom variant rather than the hardcoded `Size::Medium` default.

---

```sh
cargo run                  # dev build
cargo build --release      # optimised (~7 MiB stripped binary)
```

Release profile: `lto = "fat"`, `opt-level = "z"`, `panic = "abort"`,
`strip = "symbols"`, `codegen-units = 1`.

App icon: drop a multi-resolution `.ico` (16/32/48/256 px) at
`assets/icons/app.ico` — `build.rs` embeds it automatically via
`winresource`. Build succeeds without it (cargo warning only).

---

## All key bindings

| Action | Binding |
|---|---|
| New file | `Ctrl+N` |
| Open | `Ctrl+O` |
| Save | `Ctrl+S` |
| Save As | `Ctrl+Shift+S` |
| Quit | `Ctrl+Q` |
| Toggle word wrap | `Alt+Z` |
| Toggle line numbers | `Alt+L` |
| Toggle theme | `Ctrl+Shift+T` |
| Zoom in / out | `Ctrl+=` / `Ctrl+-` |
| Reset zoom | `Ctrl+0` |
| Help overlay | `F1` |
| Undo / Redo | `Ctrl+Z` / `Ctrl+Y` (built-in) |
| Find / Replace | `Ctrl+F` (built-in) |
| Move by word | `Ctrl+Left` / `Ctrl+Right` (built-in) |
| Select by word | `Ctrl+Shift+Left` / `Ctrl+Shift+Right` (built-in) |
| Start / End of line | `Home` / `End` (built-in) |
| Select to line start/end | `Shift+Home` / `Shift+End` (built-in) |
| Start / End of document | `Ctrl+Home` / `Ctrl+End` (vendor patch 4) |
| Select to doc start/end | `Ctrl+Shift+Home` / `Ctrl+Shift+End` (vendor patch 4) |

---

## Git log (newest first)

```
(pending)  fix: zoom broken — font size overridden by Input::input_text_size
(pending)  docs: README, licenses, .gitignore; F1 navigation; SPEC rename
(pending)  feat: rename Guaiamum → Guaia; add Ctrl+Home/End navigation
ae110fb  fix: plain text was syntax-highlighted as JSON (blue numbers etc.)
11a0701  feat: F1 help overlay — keyboard shortcuts + live state
1efe1e2  fix: give line-number gutter a muted background for visual separation
29de8eb  feat: view toggles, zoom, and Windows icon embedding
3adaf9f  perf: cut release binary from 14.3 MiB to 7.0 MiB (-51%)
9344f7e  (tag: v0.1.0) feat: initial release
```

---

## What is NOT done yet (discussed, not implemented)

- Unsaved-changes confirmation on Quit / New / Open (SPEC §10 v0.2)
- Status-bar error toasts for I/O failures (currently only `tracing::warn!`)
- Light/dark theme toggle in the status bar (currently keyboard-only)
- Atomic writes (tmp + rename)
- Drag-and-drop file onto window
