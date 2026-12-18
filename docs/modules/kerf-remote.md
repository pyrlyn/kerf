---
title: kerf-remote
tags:
  - kerf
  - module
---

# kerf-remote

Remote development ([crates/kerf-remote](../../crates/kerf-remote)): the UI stays local, and a
headless host next to the code owns the buffers ([[kerf-core]]) and the semantic layer
([[kerf-semantic]]). They talk JSON-RPC 2.0, one JSON object per line, over any byte stream: the
host's standard input and output under `ssh`, a socket, or memory in tests. The comparison with
other editors is in [[research#6. Remote development (T13)]].

## Entry points

| Item | File | What it is |
| --- | --- | --- |
| `kerf-host [ROOT]` | [src/main.rs](../../crates/kerf-remote/src/main.rs) | Serves one UI over stdio for the workspace root (the current directory by default). |
| `Host` | [src/host.rs](../../crates/kerf-remote/src/host.rs) | Buffers and the semantic layer of one workspace root, driven by decoded requests. |
| `Connection` | [src/connection.rs](../../crates/kerf-remote/src/connection.rs) | One UI connection without I/O: `receive` bytes, `step`, `take_output`. `serve(input, output)` is the blocking loop over a byte stream. |
| `protocol` | [src/protocol.rs](../../crates/kerf-remote/src/protocol.rs) | Method names, parameter and result types, error codes, `Version`, `Limits`. |
| `RemoteError` | [src/error.rs](../../crates/kerf-remote/src/error.rs) | Every refusal, each with its own wire code. |

## Protocol

The protocol version is 1.0 (`PROTOCOL_MAJOR`, `PROTOCOL_MINOR`). A connection starts with
`initialize`, which carries the version; an unknown major is refused and the connection ends.
Unknown JSON fields are ignored both ways, so a field added in a minor version does not break the
other side.

| Method | Purpose |
| --- | --- |
| `initialize` | Handshake with the protocol version. |
| `buffer/open`, `buffer/read`, `buffer/close` | Open, read and close a buffer by path. |
| `buffer/edit`, `buffer/undo`, `buffer/redo` | Change a buffer. |
| `index/lookup` | Look symbols up in the semantic index. |

Besides the standard JSON-RPC codes the host answers `-32010` (unsupported version), `-32011`
(handshake), `-32012` (reply too large) and `-32020` (buffer error).

## Caps

Bytes from the other side are untrusted. Defaults of `Limits`:

| Cap | Default |
| --- | --- |
| Longest line in either direction | 4 MiB |
| Requests queued | 64; more are answered busy |
| Open buffers | 256 |
| Largest buffer | 8 MiB (`kerf_semantic::MAX_FILE_BYTES`) |
| Symbols in one lookup answer | 10,000; the answer says when it was truncated |

## Depends on and used by

Depends on [[kerf-core]], [[kerf-semantic]], `tokio-util` (line framing with a maximum length,
used without a runtime) and `jsonrpsee-types` (JSON-RPC envelopes). No UI in this repository
connects to it yet.
