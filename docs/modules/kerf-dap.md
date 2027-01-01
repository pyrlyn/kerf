---
title: kerf-dap
tags:
  - kerf
  - module
---

# kerf-dap

Kerf's debugger model ([crates/kerf-dap](../../crates/kerf-dap)): one Debug Adapter Protocol
session as a state machine. It has no process, thread or clock of its own: the owner passes the
adapter's messages in and sends what the session hands out. It is host-side code, not a plugin. The
design is [[architecture#5. LSP and DAP process supervision]].

## Entry points

In [src/lib.rs](../../crates/kerf-dap/src/lib.rs):

- `Session::new` with `Start::Launch` or `Start::Attach`, then `receive` for each message of the
  adapter and `outgoing` until it is empty. `closed` ends the session when the adapter is gone.
- For the screen: `set_breakpoints`, `resume`, `step`, `pause`, `stop`, `select_thread`,
  `select_frame`, `expand`.
- What the screen shows: `state`, `breakpoints`, `threads`, `frames`, `scopes`, `children`,
  `output`, `exit_code`, `take_notice`. The types are in
  [src/model.rs](../../crates/kerf-dap/src/model.rs).

At a stop the session fetches the threads, the call stack, and the first cheap scope of the innermost
frame that has a source. Everything that belongs to a stop is forgotten when the program moves on,
and an answer that comes later is dropped.

## Caps

The adapter is untrusted. Defaults of `Limits`:

| Cap | Default |
| --- | --- |
| Requests without an answer, half of them for the screen | 64 |
| Messages waiting to be sent | 256 |
| Threads | 1,024 |
| Frames of a call stack | 200 |
| Variables kept at one stop | 10,000 |
| Breakpoints in one file | 1,000 |
| Bytes of one name, value or message | 1 KiB |
| Program output kept | 64 KiB |

`receive` fails when the adapter floods the session or breaks the protocol; the owner then stops it.
Requests of the adapter, such as `runInTerminal`, are refused, because they would start a process past
the trust and grant checks. A frame's path comes from the adapter: check it before opening the file.

## Depends on and used by

No workspace dependency outside tests, which frame messages with [[kerf-lsp]]. No other crate depends
on it yet: starting adapters, message framing, time limits and process counts belong to
`kerf-process`, which [[architecture#2.2 Crate map]] names but which does not exist yet.
