---
title: kerf-lsp
tags:
  - kerf
  - module
---

# kerf-lsp

Kerf's language-server client ([crates/kerf-lsp](../../crates/kerf-lsp)): JSON-RPC over the
server's standard input and output with `Content-Length` framing. It is host-side code, not a
plugin. The design is [[architecture#5. LSP and DAP process supervision]].

## Entry points

In [src/lib.rs](../../crates/kerf-lsp/src/lib.rs):

- `Spawn`: the trait that starts the server process. The client never calls `Command::spawn`
  itself, so the Workspace Trust check and the sandbox wrap sit in the implementation.
- `Client::start`, then `request`, `notify` and `shutdown`. `dropped_notifications` and
  `stderr_tail` report what the caps discarded and the last stderr bytes.
- `Limits`: the caps for one server.
- `read_message`, `write_message` in [src/framing.rs](../../crates/kerf-lsp/src/framing.rs): the
  base protocol. Every read is bounded before the bytes arrive.

## Caps

The server is untrusted. Defaults of `Limits`:

| Cap | Default |
| --- | --- |
| Largest message body | 4 MiB |
| Messages waiting to be read | 256 |
| Body bytes waiting to be read | 4 MiB |
| stderr bytes kept | 8 KiB |
| Wait for one answer | 10 s |
| Wait for `shutdown` and exit before the process is killed | 2 s |

A server that breaks the protocol is killed.

## Test server

`kerf-fake-lsp <script.json> [mode]`
([src/bin/kerf-fake-lsp.rs](../../crates/kerf-lsp/src/bin/kerf-fake-lsp.rs)) is a scripted
language server for tests. Its modes misbehave on purpose: `silent` never answers, `oversize`
claims a huge message, `noisy` floods stderr, `flood` sends 1,000 notifications first.
[tests/scripted.rs](../../crates/kerf-lsp/tests/scripted.rs) runs the client against it and merges
the answers into [[kerf-semantic]].

## Depends on and used by

No workspace dependency outside tests. No other crate depends on it yet: process counts and the
restart budget belong to `kerf-process`, which [[architecture#2.2 Crate map]] names but which
does not exist yet.
