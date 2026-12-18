---
title: kerf-terminal
tags:
  - kerf
  - module
---

# kerf-terminal

Integrated terminals the core owns ([crates/kerf-terminal](../../crates/kerf-terminal)): one PTY
per tab through `portable-pty` (ConPTY on Windows), a VT screen model from `vt100` that a host
draws from, input, resize and close. It has no UI.

## Entry points

`Terminals` in [src/lib.rs](../../crates/kerf-terminal/src/lib.rs):

| Method | What it does |
| --- | --- |
| `open(&TrustStore, Spec)` | The only way a tab starts. It passes Workspace Trust first and hands the `SpawnPermit` to the spawn, so an untrusted folder never gets a shell. |
| `write(id, bytes)` | Queues input for the process. |
| `resize`, `scroll`, `close` | Tab actions. |
| `info(id)` | Title, process state and a `revision` a host watches to know when to redraw. |
| `snapshot(id)` | The screen as cells with colours and attributes. |
| `tabs` | The open tab ids. |

A `Spec` holds the working folder, the program and arguments (empty starts the user's login
shell), the first screen size and the `Origin`: `User`, or `Plugin(id)` for a tab a plugin opened
through `ide.terminal`. Checking the plugin's grant is the caller's job.

[src/session.rs](../../crates/kerf-terminal/src/session.rs) holds one tab: the PTY, its process
and the threads that move bytes between them and the screen model.

## Caps

Whatever the shell prints is untrusted.

| Cap | Value |
| --- | --- |
| `MAX_OUTPUT_BYTES` | 4 MiB of screen history per tab |
| `MAX_COLS`, `MAX_ROWS` | 256 by 256 cells |
| `MAX_TABS` | 32 |
| `MAX_WRITE_BYTES`, `MAX_PENDING_WRITES` | 64 KiB per write, 64 writes waiting |
| `MAX_TITLE_BYTES`, `MAX_PLUGIN_ID_BYTES` | 256 and 128 bytes |

## Depends on and used by

Depends on [[kerf-core]] for Workspace Trust. Exposed to hosts through the `kerf_terminals_*` and
`kerf_terminal_*` functions of [[kerf-ffi]].
