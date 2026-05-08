# Guaia — Manual Test Plan v0.1

> Run this top-to-bottom before tagging a release.  
> Each test has an expected result. Mark **PASS / FAIL / SKIP** and add notes.
>
> SKIP is only acceptable for hardware-dependent items (e.g. second monitor).  
> A single FAIL blocks the release.

---

## 0. Build

| # | Step | Expected |
|---|---|---|
| 0.1 | `cargo build --release` | Exits 0, produces `target/release/guaia.exe` |
| 0.2 | Launch `guaia.exe` | Window opens, no console window behind it |
| 0.3 | Check binary size | ≤ 25 MiB |

---

## 1. Startup & window chrome

| # | Step | Expected |
|---|---|---|
| 1.1 | Launch | Title bar shows `Untitled — Guaia` |
| 1.2 | Launch | Status bar shows `UTF-8  ·  LF  ·  Ln 1, Col 1  ·   ` (space, no dot) |
| 1.3 | Launch | Editor is focused (cursor visible, blinking) |
| 1.4 | Hover title bar buttons | Minimize, maximize/restore, close buttons highlight on hover |
| 1.5 | Click minimize | Window minimizes |
| 1.6 | Click maximize | Window fills screen; button changes to restore icon |
| 1.7 | Click restore | Window returns to previous size |
| 1.8 | Click close | App exits |

---

## 2. Basic editing

| # | Step | Expected |
|---|---|---|
| 2.1 | Type `Hello, Guaia!` | Text appears at cursor; status bar shows `Ln 1, Col 14` |
| 2.2 | Press `Enter` | New line inserted; status bar shows `Ln 2, Col 1` |
| 2.3 | Type three more lines of text | Line numbers increment (1, 2, 3, 4) |
| 2.4 | Press `Backspace` | Deletes character left of cursor |
| 2.5 | Press `Delete` | Deletes character right of cursor |
| 2.6 | Press `Tab` | Inserts indent at cursor |
| 2.7 | `Ctrl+A` then `Ctrl+C` | Selects all; clipboard contains the text |
| 2.8 | `Ctrl+A` then `Ctrl+X` | Cuts all text; editor is empty |
| 2.9 | `Ctrl+V` | Pastes back; text restored |
| 2.10 | `Ctrl+Z` repeatedly | Undo steps back through edits |
| 2.11 | `Ctrl+Y` | Redo re-applies undone changes |

---

## 3. Dirty state & title

| # | Step | Expected |
|---|---|---|
| 3.1 | Type any character into a fresh buffer | Title shows `Untitled ● — Guaia`; status bar shows `●` |
| 3.2 | `Ctrl+Z` back to empty | Dirty dot may remain (InputState tracks changes independently of file state — acceptable for v0.1) |
| 3.3 | Save the file (step 4.3) | Dirty dot disappears from title and status bar |
| 3.4 | Edit again after save | Dirty dot reappears |

---

## 4. File operations

### 4a. New file

| # | Step | Expected |
|---|---|---|
| 4a.1 | Type some text, then press `Ctrl+N` | Buffer clears; title resets to `Untitled — Guaia`; status bar resets to `UTF-8  ·  LF  ·  Ln 1, Col 1` |

### 4b. Open file

Prepare four test files before running:

- `test-utf8.txt` — UTF-8, LF line endings, contains `Hello UTF-8`
- `test-utf8bom.txt` — UTF-8 with BOM, CRLF, contains `Hello BOM`
- `test-utf16le.txt` — UTF-16 LE with BOM, contains `Hello UTF-16 LE`
- `test-utf16be.txt` — UTF-16 BE with BOM, contains `Hello UTF-16 BE`

| # | Step | Expected |
|---|---|---|
| 4b.1 | `Ctrl+O`, select `test-utf8.txt` | File loads; status bar shows `UTF-8  ·  LF`; content visible |
| 4b.2 | `Ctrl+O`, select `test-utf8bom.txt` | Status bar shows `UTF-8 BOM  ·  CRLF` |
| 4b.3 | `Ctrl+O`, select `test-utf16le.txt` | Status bar shows `UTF-16 LE  ·  …` |
| 4b.4 | `Ctrl+O`, select `test-utf16be.txt` | Status bar shows `UTF-16 BE  ·  …` |
| 4b.5 | Title after any open | Shows `<filename> — Guaia` (no dirty dot) |

### 4c. Save

| # | Step | Expected |
|---|---|---|
| 4c.1 | Open `test-utf8.txt`, edit one word, `Ctrl+S` | File saved; dirty dot gone; no dialog shown |
| 4c.2 | Open `test-utf8.txt` in Notepad and verify | Change is present and encoding/line endings preserved |
| 4c.3 | `Ctrl+N` (untitled buffer), type text, `Ctrl+S` | Save-As dialog appears; after choosing path, file written |
| 4c.4 | `Ctrl+Shift+S` on a file that already has a path | Save-As dialog appears regardless |
| 4c.5 | Open `test-utf16le.txt`, edit, `Ctrl+S` | Saved back as UTF-16 LE (verify in hex editor or Notepad++) |

---

## 5. Zoom

| # | Step | Expected |
|---|---|---|
| 5.1 | `Ctrl+=` once | Font size increases visibly; status bar shows `·  15px  ·` |
| 5.2 | `Ctrl+=` repeatedly to max | Font grows to 32px; further presses have no effect |
| 5.3 | `Ctrl+-` once from max | Font decreases; status bar updates |
| 5.4 | `Ctrl+-` repeatedly to min | Font shrinks to 8px; further presses have no effect |
| 5.5 | `Ctrl+0` | Font resets to 14px; `·  14px  ·` segment disappears from status bar |
| 5.6 | Zoom to 20px, type text | Text AND line numbers are at the larger size |
| 5.7 | Zoom out to 8px | Text is small but readable; no layout breakage |

---

## 6. Line numbers

| # | Step | Expected |
|---|---|---|
| 6.1 | Default state | Line number gutter visible with muted background (distinct from editor area) |
| 6.2 | `Alt+L` | Gutter disappears; editor text fills full width |
| 6.3 | `Alt+L` again | Gutter reappears |
| 6.4 | Toggle with long file open | No jump / scroll-position reset |

---

## 7. Word wrap

| # | Step | Expected |
|---|---|---|
| 7.1 | Default state | Status bar shows `·  wrap  ·`; long lines wrap within window width |
| 7.2 | `Alt+Z` | `wrap` segment disappears from status bar; long lines extend horizontally; horizontal scrollbar appears |
| 7.3 | `Alt+Z` again | Wrap re-enabled; scrollbar disappears |
| 7.4 | Wrap off: scroll right | Horizontal scrollbar works |

---

## 8. Theme

| # | Step | Expected |
|---|---|---|
| 8.1 | `Ctrl+Shift+T` | Theme flips (light ↔ dark); entire UI updates including gutter, status bar, title bar, F1 overlay background |
| 8.2 | `Ctrl+Shift+T` again | Returns to original theme |
| 8.3 | Click the `Light` / `Dark` label at the right of the status bar | Theme toggles — same effect as Ctrl+Shift+T |
| 8.4 | Hover over the theme label | Background highlight visible |
| 8.5 | Open F1 overlay in both themes | Overlay is legible in both |

---

## 9. Navigation

### 9a. Cursor movement

| # | Step | Expected |
|---|---|---|
| 9a.1 | Arrow keys | Cursor moves one character / line at a time |
| 9a.2 | `Ctrl+Left` / `Right` | Cursor jumps by word boundary |
| 9a.3 | `Home` | Cursor moves to start of current line |
| 9a.4 | `End` | Cursor moves to end of current line |
| 9a.5 | `Ctrl+Home` | Cursor jumps to very first character (`Ln 1, Col 1`) |
| 9a.6 | `Ctrl+End` | Cursor jumps to very last character |
| 9a.7 | `PgUp` / `PgDn` | View scrolls by one page; cursor follows |

### 9b. Selection

| # | Step | Expected |
|---|---|---|
| 9b.1 | `Shift+Right` × 5 | Selects 5 characters; selection highlighted |
| 9b.2 | `Ctrl+Shift+Right` | Extends selection to end of next word |
| 9b.3 | `Shift+End` | Extends selection to end of line |
| 9b.4 | `Shift+Home` | Shrinks / extends selection to start of line |
| 9b.5 | `Ctrl+Shift+Home` | Selection extends to document start |
| 9b.6 | `Ctrl+Shift+End` | Selection extends to document end |
| 9b.7 | Click + drag | Selects text under drag |
| 9b.8 | Double-click a word | Selects that word |

---

## 10. Find & Replace

| # | Step | Expected |
|---|---|---|
| 10.1 | `Ctrl+F` | Search panel opens at top of editor |
| 10.2 | Type a word that exists | Matches highlighted |
| 10.3 | Press `Enter` / `F3` | Advances to next match |
| 10.4 | Open replace field, enter replacement, confirm | Text replaced |
| 10.5 | `Escape` | Search panel closes |

---

## 11. F1 help overlay

| # | Step | Expected |
|---|---|---|
| 11.1 | `F1` | Semi-transparent overlay appears; centred card with four sections: FILE, VIEW, EDIT, NAVIGATION |
| 11.2 | Read state line at bottom | Shows current version, font size, theme, wrap state, line-number state |
| 11.3 | Click outside the card | Overlay closes |
| 11.4 | `F1` again to open, then `F1` again | Overlay closes |
| 11.5 | Open overlay in light theme, then dark theme | Card is legible in both |
| 11.6 | Open overlay after zooming | State line shows the current font size |
| 11.7 | Zoom, toggle wrap, toggle line numbers while overlay is **closed**, then open overlay | State line reflects all current state correctly |

---

## 12. Status bar accuracy

| # | Step | Expected |
|---|---|---|
| 12.1 | Open UTF-16 LE file | `UTF-16 LE` shown |
| 12.2 | Move cursor to `Ln 3, Col 7` | Status bar shows `Ln 3, Col 7` |
| 12.3 | Zoom to 20px | Status bar shows `·  20px  ·` |
| 12.4 | Zoom back to 14px | `20px` segment gone |
| 12.5 | Wrap off | `wrap` gone |
| 12.6 | Wrap on | `wrap` shown |
| 12.7 | Edit | `●` appears |
| 12.8 | Save | `●` replaced by ` ` (space) |

---

## 13. Quit

| # | Step | Expected |
|---|---|---|
| 13.1 | `Ctrl+Q` | App exits cleanly |
| 13.2 | Click the ✕ button on the title bar | App exits cleanly |

---

## Known gaps (v0.1 — not blocking)

- **No unsaved-changes prompt** on Ctrl+N, Ctrl+O, or Ctrl+Q. Unsaved work is silently discarded. (SPEC §10 v0.2)
- **Status-bar error toasts** not implemented — I/O errors only appear in the debug log.
- **Drag-and-drop** file onto window not supported.
- **Atomic save** (write-tmp + rename) not implemented.

---

*Generated for Guaia v0.1 — update this file if behaviour changes.*
