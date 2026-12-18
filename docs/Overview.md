---
title: Kerf overview
aliases:
  - Overview
tags:
  - kerf
  - overview
---

# Kerf overview

Kerf is an IDE with a small Rust core and sandboxed WASM plugins. The core owns the text buffer,
the event loop, rendering of the editor surface and a semantic layer (tree-sitter plus a symbol
index). Everything else is meant to be a plugin with permissions declared in its manifest, or a
separate process the core starts: language servers, debug adapters, builds. Plugins never spawn
processes themselves. The reasons for this shape are in [[research]]; the contracts are in
[[architecture]].

It is for people who want an IDE whose extensions cannot take the editor down or run code the
user did not approve. Kerf is under development: there is no released application, and the
workspace version is `0.0.0`.

## What exists today

The repository is one Cargo workspace of seventeen crates under `crates/` plus a Swift package in
`macos/`. See [[Modules]] for the full map.

- **Editing core.** A rope-backed buffer with undo and redo, an editor with a cursor and a
  selection, bounded queues and a single-threaded event loop ([[kerf-core]]).
- **Semantic layer.** Incremental tree-sitter parsing and a per-file index of definitions and
  references for Rust and Python, with a merge point for language-server answers
  ([[kerf-semantic]], [[kerf-lsp]]).
- **Plugins.** A host for cox-format plugins on the shared `wasm-plugin-host` engine with lazy
  activation and crash-to-disable ([[kerf-plugin]]), a committed lockfile ([[kerf-plugin-lock]]),
  and the model behind the plugins screen and the permission prompt ([[kerf-plugin-manager]]).
- **Workspace Trust.** A trust store every process spawn must pass, kept in a user-level file
  ([[kerf-core#Workspace Trust]]), and the model of the trust prompt ([[kerf-workspace]]).
- **Screen models without UI.** Navigator and Open Quickly ([[kerf-navigator]]), terminals
  ([[kerf-terminal]]), source control ([[kerf-scm]]), all reachable through the C ABI.
- **Editor surface and hosts.** A Slint component drawn on the CPU ([[kerf-slint]]), a C ABI
  ([[kerf-ffi]]), a macOS AppKit app ([[macos-host]]) and a Linux GTK 4 app ([[kerf-gtk]]). Both
  apps open a file in an editor window with typing, selection, undo and redo.
- **Libraries not yet wired into a host.** Inspections ([[kerf-inspect]]), inline completion
  ([[kerf-complete]]), remote development ([[kerf-remote]]) and pinned binary installs
  ([[kerf-binaries]]) are tested crates that no host or other crate depends on yet;
  [[kerf-remote]] ships its own `kerf-host` binary.

> [!note]
> The two apps are editors for one file per window. The screen models in the C ABI (workspace,
> navigator, terminal, plugins, source control) are not called by the macOS or the Linux host
> yet; drawing them on macOS is task T19 in [plan/](../plan/README.md).

## What is planned

Only what the plan files say:

- **macOS IDE views** (T19, open): the IDE screens in AppKit, fed by the screen models. Its first
  subtask, the `KerfUI` kit of tokens and controls, is done; the other ten are not started.
- **Mobile plugin backend** (T15, in progress): plugins on wasmtime's Pulley interpreter for iOS
  and Android. The `interpreter` feature exists in [[kerf-plugin]]; the task card records one
  step left, moving the `wasm-plugin-host` pin to the merged commit.
- **Process supervision and debugging.** [[architecture#2.2 Crate map]] names `kerf-process`
  (spawn, supervise, cap and stop LSP, DAP and task processes) and `kerf-dap` (the debug-adapter
  client) as approved crates that their first task creates. Neither exists yet.
- **Roadmap** ([roadmap.md](../roadmap.md)): a Windows host on WinUI 3 over the same C ABI, and a
  light theme in a Kotlin Multiplatform UI that waits for Kerf's move to Kotlin Multiplatform.

## Related pyrlyn projects

What Kerf depends on, as the build files pin it:

| Project | What Kerf takes | Where |
| --- | --- | --- |
| cox | `cox-plugin-api`: the plugin manifest and ABI types, taken as is | git pin in [Cargo.toml](../Cargo.toml), used by [[kerf-plugin]] |
| pyrlyn/crates | `wasm-plugin-host`: the extism engine (worker per plugin, lanes, deadlines, memory cap, package layout) | git pin in [Cargo.toml](../Cargo.toml), used by [[kerf-plugin]], [[kerf-plugin-manager]], [[kerf-workspace]] |
| pyrlyn/slint-bindings | `slint-bindings-core`: host-driven Slint embedding | git pin in [Cargo.toml](../Cargo.toml), used by [[kerf-slint]] |
| ketch | The `ketch` command line that installs release assets by checksum | pinned in [mise.toml](../mise.toml), driven by [[kerf-binaries]] |
| runa | The fill-in-the-middle HTTP endpoint `/v1/infill` | called by [[kerf-complete]]; not a build dependency |
| pyrlyn/tools | `ptools`, behind the `mise run sweep` tasks | pinned in [mise.toml](../mise.toml) |

## Licence

`GPL-3.0-or-later OR LicenseRef-kerf-Royalty-Free`, plus a commercial licence described in
[PRICING.md](../PRICING.md).
