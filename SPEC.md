# Guaia — Specification (v0.1)

> A tiny, opinionated, **capped** Notepad replacement for Windows, written in
> Rust on top of [gpui](https://crates.io/crates/gpui) and
> [gpui-component](https://crates.io/crates/gpui-component).
>
> Inspired by Zed's polish. Sized like Notepad's ambition.

---

## 1. Mission

Guaia exists to **replace `notepad.exe`** for the kind of person who:

- opens a text file 30 times a day,
- never wants a project explorer, settings UI, AI panel, or "welcome" screen,
- and just wants the editor to *open instantly*, *edit text*, and *save*.

If a feature does not directly serve "open → edit → save a single text file",
it does not belong in Guaia.

## 2. Capped scope (the "no bloat" rule)

Guaia is **deliberately capped**. The following are **out of scope forever**:

- Multiple tabs / multiple buffers in the same window
- Project tree / file explorer / sidebar
- Settings UI (any settings live in code or a single config file, no GUI)
- Plugins / extensions
- LSP / diagnostics / autocompletion
- Syntax-aware editing (formatting, refactor, etc.)
- Git integration
- AI / inline completion
- Multiple cursors
- Terminal panel
- Themes marketplace (one dark, one light, that's it)

The following **are in scope** but cleanly bounded:

- Open / save plain text files (UTF-8, UTF-8-BOM, UTF-16-LE, UTF-16-BE)
- Newline preservation (LF / CRLF), with a sane platform default for new files
- Single-document window: one window = one buffer
- Cursor + selection, undo / redo, copy / cut / paste, find / replace
- Line numbers (toggle), word wrap (toggle), monospace font
- Status bar (encoding, line ending, line:column, dirty marker)
- Title bar shows file name and dirty indicator

If you want more, you want a different editor. That's fine — Zed exists.

## 3. Non-goals

- **Not** a code editor. No syntax highlighting in v1. (May add a single,
  built-in highlighter for a few formats later, gated behind a small whitelist.)
- **Not** a workspace tool. There is no concept of "project root."
- **Not** cross-platform first. macOS and Linux must keep working because
  gpui is cross-platform, but Windows is the design target.

## 4. Architecture

```
+-----------------------------------------------------+
|  main.rs                                            |
|    - install tracing, gpui_component::init,         |
|      key bindings, action handlers                  |
|    - open one window with `Guaia` view           |
+-----------------------------------------------------+
                        |
                        v
+-----------------------------------------------------+
|  app::Guaia (gpui View)                          |
|    - owns Entity<InputState>  (text + cursor)       |
|    - owns Buffer  (path, encoding, eol, dirty)      |
|    - subscribes to InputEvent::Change               |
|    - renders title bar / editor / status bar        |
+-----------------------------------------------------+
       |                        |                |
       v                        v                v
  buffer.rs                  io.rs           commands.rs
  (file metadata)        (read / write       (actions +
                          encoding & EOL)     keybindings)
```

### Module responsibilities

| Module        | Responsibility                                                      |
|---------------|---------------------------------------------------------------------|
| `main.rs`     | Process entry; init tracing, gpui-component, keymap; open window.   |
| `app.rs`      | The `Guaia` view. Wires actions into `Buffer` + `InputState`.    |
| `buffer.rs`   | Pure metadata: `path`, `encoding`, `line_ending`, `dirty`.          |
| `io.rs`       | Encoding & line-ending detection; bytes ⇄ String round-trips.       |
| `commands.rs` | `actions!` declarations and `key_bindings()` factory.               |

Text storage and cursor/selection state live entirely inside
`gpui_component::input::InputState`. We do **not** maintain a parallel `Rope`.

### Why not write our own text view?

- gpui-component's `Input` already provides multi-line editing, undo/redo,
  copy/cut/paste, IME, find/replace, line numbers, scrollbar, focus, blink
  cursor, and platform-correct keymaps.
- Re-implementing that is months of work and explicitly *not* what "minimal
  features and a lot of fun" calls for.
- The capped scope above means we only consume a small slice of `Input`'s
  surface area, so the dependency pays its rent.

## 5. File I/O policy

### Encoding (read)

Detection in this order, by sniffing the first 3 bytes:

1. `EF BB BF`  → **UTF-8 with BOM**
2. `FF FE`     → **UTF-16 LE**
3. `FE FF`     → **UTF-16 BE**
4. otherwise   → **UTF-8** (no BOM)

If UTF-8 decoding fails on a BOM-less file, the open is rejected with an
error message in the status bar / notification. We do not silently lossy-decode.

### Encoding (write)

The buffer remembers the encoding it was loaded with and writes back in the
**same encoding**. New buffers default to **UTF-8 (no BOM)**. There is no
"Save with encoding" UI in v1.

### Line endings (read)

After decoding, we count `"\r\n"` and lone `"\n"` occurrences:

- `crlf > lf`  → **CRLF**
- `lf > crlf`  → **LF**
- equal/none   → platform default (CRLF on Windows, LF elsewhere)

The buffer's text is stored with **`\n`** internally. The original line
ending is remembered on `Buffer`.

### Line endings (write)

Before writing, the buffer's `\n` newlines are converted to the buffer's
remembered line ending. New buffers default to platform line ending.

### Atomicity

v1 writes via `std::fs::write`, which is *not* atomic on crash.
Atomicity (write-tmp + rename) is a planned hardening item, not a v1
feature.

## 6. Commands & key bindings

Declared in `commands.rs` via the `actions!` macro and registered in `main`:

| Action       | Binding (default)   | Behavior                                          |
|--------------|---------------------|---------------------------------------------------|
| `NewFile`    | `Ctrl+N`            | Replace buffer with empty content. Loses unsaved. |
| `OpenFile`   | `Ctrl+O`            | Native file picker → load file.                   |
| `SaveFile`   | `Ctrl+S`            | Save to current path, or prompt if untitled.      |
| `SaveFileAs` | `Ctrl+Shift+S`      | Always prompt for path.                           |
| `Quit`       | `Ctrl+Q`            | Exit the app. Loses unsaved.                      |

In v1 there is **no "you have unsaved changes" prompt** on Quit / NewFile /
OpenFile. This is a known gap, called out as a v1.1 item below.

Editor-internal bindings (cursor movement, selection, copy/paste, undo/redo,
find/replace, etc.) are provided by `gpui_component::input` and are not
re-declared here. We rely on its platform-aware defaults.

## 7. UI

```
+-------------------------------------------------+
| [title bar]  guaia_spec.md ●  — Guaia            |   38 px
+-------------------------------------------------+
|                                                 |
|  multi-line `Input` (CodeEditor-like, but no    |
|  syntax highlighting): the entire body fills    |
|  the window with line numbers on the left.      |
|                                                 |
+-------------------------------------------------+
| UTF-8  ·  CRLF  ·  Ln 12, Col 4  ·  ●           |   26 px
+-------------------------------------------------+
```

- The title shows `<file name> [●] — Guaia`. `●` is shown when dirty.
- Untitled buffers render the file name as `Untitled`.
- The status bar uses `gpui_component::ActiveTheme` for color tokens; we do
  not maintain our own theme struct.

## 8. Error handling

- All I/O errors propagate as `anyhow::Error` to the action handler, which
  pushes a one-line message into a `tracing::warn!` log and onto the status
  bar (status-bar error display is a v1.1 item; v1 just logs).
- In-memory operations (cursor moves, edits) never panic. Any out-of-range
  index from outside `InputState` is treated as "no-op" rather than
  propagated.

## 9. Performance budget

| Metric                                  | Target          | Hard ceiling     |
|-----------------------------------------|-----------------|------------------|
| Cold start to interactive window        | < 250 ms        | 600 ms           |
| Open a 1 MiB UTF-8 file                 | < 100 ms        | 400 ms           |
| Idle steady-state CPU                   | ~0%             | < 2%             |
| Release binary size (Windows, no debug) | < 25 MiB        | 40 MiB           |

These are *aspirations*, not contracts. They exist so that future PRs that
move the needle the wrong way are made consciously.

## 10. Versioning & roadmap

- **v0.1 (this spec):** core editor wired up, file open/save with encoding
  and line-ending preservation, dirty tracking, status bar, title bar.
- **v0.2:** unsaved-changes confirmation dialog before NewFile / OpenFile /
  Quit; status-bar error toasts; light/dark theme toggle.
- **v0.3:** atomic writes (tmp+rename); recent-files menu (max 8 entries,
  flat list, no UI for clearing); Drag-and-drop a file onto the window.
- **v1.0:** stable keymap; "Reload from disk" detection; word-wrap toggle in
  status bar; printable build pipeline (signed `.exe`, file association
  with `.txt`, optional MSIX).

Anything beyond v1.0 must be argued against the cap rule in §2.

## 11. Build & run

```sh
cargo run --release
```

The binary is named `guaia`. On Windows, release builds use the
`windows` subsystem so no console window appears alongside the editor.

## 12. License

`MIT OR Apache-2.0`, matching the gpui ecosystem.
