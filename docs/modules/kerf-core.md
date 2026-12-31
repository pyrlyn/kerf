---
title: kerf-core
tags:
  - kerf
  - module
---

# kerf-core

Kerf's core without UI ([crates/kerf-core](../../crates/kerf-core)). It is the trusted boundary
that turns untrusted bytes into one owned buffer with a capped undo stack and queues that never
grow past their cap. It depends on no other workspace crate and exports no rope type.

## Entry points

| Item | File | What it is |
| --- | --- | --- |
| `TextBuffer` | [src/buffer.rs](../../crates/kerf-core/src/buffer.rs) | Rope-backed text with replace-edits (`apply`), `undo` and `redo`. The undo stack holds at most 1,000 entries. |
| `Editor` | [src/editor.rs](../../crates/kerf-core/src/editor.rs) | One buffer with a cursor and a selection anchor: `insert`, `backspace`, `move_left`, `move_right`, `select_left`, `select_right`, `select`, `undo`, `redo`, and `frame` for drawing. Steps are whole characters, not grapheme clusters. |
| `EditEvent` | [src/event.rs](../../crates/kerf-core/src/event.rs) | What every applied edit emits: byte ranges and positions, with no rope type, so [[kerf-semantic]] never depends on buffer internals. |
| `BoundedQueue`, `QueueFull` | [src/queue.rs](../../crates/kerf-core/src/queue.rs) | A FIFO queue with a hard cap that hands a rejected item back in `QueueFull` instead of growing or blocking. |
| `EventLoop` | [src/event_loop.rs](../../crates/kerf-core/src/event_loop.rs) | A single-threaded loop over a bounded inbox and outbox; the default capacity is 256. |
| `Render`, `Frame` | [src/render.rs](../../crates/kerf-core/src/render.rs) | The rendering contract: the core says what is shown (buffer, cursor, line, column, anchor) and a shell crate draws it. [[kerf-slint]] implements it. |
| `read_text` | [src/file.rs](../../crates/kerf-core/src/file.rs) | Reads a UTF-8 text file under a size cap. |
| `TrustStore`, `SpawnPermit` | [src/trust/](../../crates/kerf-core/src/trust) | Workspace Trust, below. |

## Workspace Trust

An untrusted folder starts no language server, debug adapter or task. The rules are in
[[architecture#6. Workspace Trust]].

- `TrustStore::authorize(cwd, kind)` is the one check. It returns a `SpawnPermit` that nothing
  else can construct, so code that spawns a process takes the permit as an argument and cannot
  skip the check. A refusal is a typed `TrustError`. `SpawnKind` is `LanguageServer`,
  `DebugAdapter` or `Task`.
- A trusted root covers every folder below it. Paths are canonicalized before they are compared,
  so a symlink or `..` inside a repository cannot reach a trusted prefix.
- `grant` adds a root, `revoke` removes roots and returns them so the caller can stop their
  processes. At most 1,024 roots are stored.
- `TrustStore::load` and `save` keep the roots in `trust.toml` under `kerf` in the OS config
  directory (`TrustStore::default_path`), never inside a repository. The file is read under a
  4 MiB cap and has a committed JSON Schema,
  [schema/trust.schema.json](../../crates/kerf-core/schema/trust.schema.json), checked by a test.

Trust is a precondition, not a grant: a plugin's `lsp:` or `dap:` grant line is checked
separately.

## Used by

[[kerf-semantic]], [[kerf-slint]], [[kerf-terminal]], [[kerf-workspace]], [[kerf-inspect]],
[[kerf-complete]], [[kerf-remote]] and [[kerf-ffi]].
