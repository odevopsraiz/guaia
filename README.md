<div align="center">

<img src="assets/guaia-banner.png" alt="Guaia" width="480"/>

# Guaia

**A minimal Notepad replacement for Windows, built with Rust and [gpui](https://crates.io/crates/gpui).**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![Rust](https://img.shields.io/badge/rust-2024_edition-orange.svg)](https://www.rust-lang.org)

</div>

---

## The name

*Guaiamu* (*Cardisoma guanhumi*) is a large land crab found in the mangroves and estuaries of the Atlantic coast of South America — from the Caribbean down to southern Brazil. Deep blue carapace, one oversized claw, and an unhurried way of doing exactly one thing at a time.

The name is a tribute to this animal, particularly important to two cities: **Joinville**, on the coast of Santa Catarina, and **Recife** — *manguetown* — where the crab is woven into the local culture and cuisine. Since 2018 the guaiamu is protected under Brazilian law (*portaria* 161/Ibama), making it a fitting mascot for something small, useful, and worth preserving.

Guaia is short for Guaiamum, the Portuguese spelling.

---

## What it is

One window. One file. Open → edit → save.

Guaia replaces `notepad.exe` for people who open text files dozens of times a day and want nothing more than a fast, clean editor that gets out of the way. No project explorer. No tabs. No settings UI. No AI. If a feature doesn't directly serve editing a single file, it isn't here.

Built on [gpui](https://crates.io/crates/gpui) — Zed's UI framework — with the polish that implies: custom title bar, smooth scrolling, proper IME, a real undo stack, and a find/replace panel.

---

## Features

- **Full UTF-8, UTF-8-BOM, UTF-16 LE/BE** read and write — encoding is detected on open and preserved on save
- **LF / CRLF** detection and round-trip preservation
- **Line numbers** and **word wrap** (both togglable)
- **Fira Code** embedded — no font installation required
- **Light / dark theme** toggle
- **Font zoom** (Ctrl+= / Ctrl+−, reset with Ctrl+0)
- **Find & Replace** panel (Ctrl+F, built-in)
- **Status bar** showing encoding, line ending, cursor position, and dirty state
- **~7 MiB** release binary (fully self-contained, no runtime dependencies)

---

## Keyboard shortcuts

### File

| Keys | Action |
|---|---|
| `Ctrl+N` | New file |
| `Ctrl+O` | Open… |
| `Ctrl+S` | Save |
| `Ctrl+Shift+S` | Save As… |
| `Ctrl+Q` | Quit |

### View

| Keys | Action |
|---|---|
| `Alt+Z` | Toggle word wrap |
| `Alt+L` | Toggle line numbers |
| `Ctrl+Shift+T` | Toggle light / dark theme |
| `Ctrl+=` / `Ctrl+−` | Zoom in / out |
| `Ctrl+0` | Reset zoom |
| `F1` | Keyboard shortcut reference |

### Edit

| Keys | Action |
|---|---|
| `Ctrl+Z` / `Ctrl+Y` | Undo / Redo |
| `Ctrl+X` / `C` / `V` | Cut / Copy / Paste |
| `Ctrl+A` | Select all |
| `Ctrl+F` | Find / Replace |

### Navigation

| Keys | Action |
|---|---|
| `Ctrl+Left` / `Right` | Move by word |
| `Ctrl+Shift+Left` / `Right` | Select by word |
| `Home` / `End` | Start / end of line |
| `Shift+Home` / `End` | Select to line start / end |
| `Ctrl+Home` / `End` | Jump to document start / end |
| `Ctrl+Shift+Home` / `End` | Select to document start / end |
| `PgUp` / `PgDn` | Scroll by page |

---

## Build

Requires [Rust](https://rustup.rs) (stable, 2024 edition or later) and a Windows host.

```sh
# Dev build — opens a window immediately
cargo run

# Release build — ~7 MiB stripped binary at target/release/guaia.exe
cargo build --release
```

**App icon:** drop a multi-resolution `.ico` file (16 / 32 / 48 / 256 px) at
`assets/icons/app.ico`. The build script embeds it automatically into the PE
resource section so it shows up in Explorer and the taskbar. The build
succeeds without it (a cargo warning is emitted).

---

## Artwork

<!-- Once you have the banner/icon ready, replace the comment block at the
     top of this file and drop the files into assets/. -->

Artwork by [your name / link here]. Place the banner at
`assets/guaia-banner.png` and the app icon at `assets/icons/app.ico`.

---

## Project layout

```
src/
  main.rs       entry point: font registration, gpui init, window open
  app.rs        Guaia view — all UI state, action handlers, rendering
  commands.rs   actions!() declarations + key_bindings()
  assets.rs     AssetSource impl (serves SVG icons by path)
  buffer.rs     file metadata: path, encoding, line-ending, dirty flag
  io.rs         UTF-8/16 detection, LF/CRLF read-write
build.rs        embeds assets/icons/app.ico into the Windows PE binary
vendor/
  gpui-component/   patched local copy of gpui-component 0.5.1
```

The four small patches applied to the vendored dependency are documented in
[`AGENTS.md`](AGENTS.md).

---

## Scope

Guaia is deliberately capped. The following are out of scope and will not be
added: multiple tabs, project explorer, settings UI, plugins, LSP, syntax
highlighting, git integration, AI, multiple cursors, or a terminal panel.
See [`SPEC.md §2`](SPEC.md) for the full contract.

---

## License

Licensed under either of

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option.
