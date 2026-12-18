---
title: kerf-ffi
tags:
  - kerf
  - module
---

# kerf-ffi

Kerf's C ABI for the native hosts ([crates/kerf-ffi](../../crates/kerf-ffi)). A host owns the
window and its controls; through these functions it opens a file into an editor, forwards typing
and commands, has a view draw the editor, and drives the screen models. The crate builds as a
static library, a dynamic library and a Rust library.

The header is [include/kerf.h](../../crates/kerf-ffi/include/kerf.h). cbindgen generates it from
the Rust declarations ([cbindgen.toml](../../crates/kerf-ffi/cbindgen.toml)); do not edit it. The
test [tests/header.rs](../../crates/kerf-ffi/tests/header.rs) fails when the committed header is
stale, and `KERF_BLESS=1 cargo test -p kerf-ffi --test header` rewrites it.

## Rules of the boundary

- Everything from the host is checked: null pointers, lengths, UTF-8 and command numbers.
- Every function returns a `KerfStatus` and runs inside `catch_unwind`, so a panic never unwinds
  into the host's frames. Out-parameters are written only on `KERF_STATUS_OK`.
- Handles are opaque and not thread-safe; a host calls them from its UI thread. A view call from
  another thread than the one that made the view returns `KERF_STATUS_WRONG_THREAD`.
- Text is copied out into a buffer the host owns. When the buffer is too small, nothing is copied,
  the needed length is still reported and the status is `KERF_STATUS_TOO_LARGE`.
- Lists stay on the Rust side: a host reads rows by index into the last snapshot it asked for.

`KerfStatus` values: `Ok`, `NullPointer`, `InvalidUtf8`, `TooLarge`, `Io`, `Nothing`, `Render`,
`Panic`, `Unsupported`, `OutOfRange`, `WrongThread`, `Untrusted`, `NotFound`.

## Areas

| Functions | File | Over | What a host does with them |
| --- | --- | --- | --- |
| `kerf_editor_*` | [src/lib.rs](../../crates/kerf-ffi/src/lib.rs) | [[kerf-core]] | Create or open an editor, insert UTF-8 text, run a command (backspace, left, right, undo, redo, select left, select right), read the cursor and the selection, set the selection, copy the text out. |
| `kerf_view_*` | [src/view.rs](../../crates/kerf-ffi/src/view.rs) | [[kerf-slint]] | Create a view with a size, scale and `KerfTheme`, resize it, render an editor into it, read the caret rectangle, copy the RGBA frame out. |
| `kerf_workspace_*` | [src/workspace.rs](../../crates/kerf-ffi/src/workspace.rs) | [[kerf-workspace]] | Open, trust, stay restricted, revoke, close and forget folders; state comes back as one JSON snapshot. |
| `kerf_navigator_*` | [src/navigator.rs](../../crates/kerf-ffi/src/navigator.rs) | [[kerf-navigator]], [[kerf-semantic]] | Read tree rows, expand, collapse and select, set the filter, index a file, run an Open Quickly query and read its hits and match ranges. |
| `kerf_terminals_*`, `kerf_terminal_*` | [src/terminal.rs](../../crates/kerf-ffi/src/terminal.rs) | [[kerf-terminal]] | Open a tab, write, resize, scroll and close it, read its info and cells. |
| `kerf_plugins_*` | [src/plugins.rs](../../crates/kerf-ffi/src/plugins.rs) | [[kerf-plugin-manager]] | List plugin rows, read grant lines and digests, allow or refuse, revoke, accept a lockfile mismatch. |
| `kerf_scm_*` | [src/scm.rs](../../crates/kerf-ffi/src/scm.rs) | [[kerf-scm]] | Refresh the status, read the branch and file rows, load a diff and read its rows, stage, unstage, commit. |

Caps of the editor calls: a file opened through the ABI is at most 64 MiB
(`KERF_MAX_FILE_BYTES`) and one insert at most 16 MiB (`KERF_MAX_INSERT_BYTES`).

## Tests

The tests under [tests/](../../crates/kerf-ffi/tests) call only the `extern "C"` functions:
`c_abi.rs` (editor and view), `workspace.rs`, `navigator.rs`, `terminal.rs`, `plugins_abi.rs` and
`scm_abi.rs`.

## Used by

[[macos-host]] links the static library; [[kerf-gtk]] depends on the crate and calls only its C
functions. At this commit both hosts use the editor and view calls only.
