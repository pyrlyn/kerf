---
title: Kerf modules
aliases:
  - Modules
tags:
  - kerf
  - module
---

# Kerf modules

One Cargo workspace ([Cargo.toml](../Cargo.toml), `members = ["crates/*"]`) and one Swift
package ([macos/Package.swift](../macos/Package.swift)). Every crate takes its version, edition
and shared dependency versions from the workspace. [[architecture#2.2 Crate map]] gives the
contract view of the same crates, including two that are approved but not created yet
(`kerf-process`, `kerf-dap`).

## Dependency graph

Arrows point from a module to the workspace crates it depends on, as the `Cargo.toml` files
declare them (dev-dependencies left out).

```mermaid
graph TD
  macos["macos/ (Swift host)"] --> ffi[kerf-ffi]
  gtk["kerf-gtk (Linux host)"] --> ffi
  ffi --> core[kerf-core]
  ffi --> semantic[kerf-semantic]
  ffi --> slint[kerf-slint]
  ffi --> navigator[kerf-navigator]
  ffi --> terminal[kerf-terminal]
  ffi --> scm[kerf-scm]
  ffi --> workspace[kerf-workspace]
  ffi --> manager[kerf-plugin-manager]
  slint --> core
  semantic --> core
  navigator --> semantic
  terminal --> core
  workspace --> core
  workspace --> plugin[kerf-plugin]
  manager --> plugin
  manager --> lock[kerf-plugin-lock]
  remote["kerf-remote (kerf-host)"] --> core
  remote --> semantic
  inspect[kerf-inspect] --> core
  inspect --> semantic
  complete[kerf-complete] --> core
  lsp[kerf-lsp]
  dap[kerf-dap]
  binaries[kerf-binaries]
```

`kerf-lsp`, `kerf-dap`, `kerf-binaries`, `kerf-scm`, `kerf-plugin` and `kerf-plugin-lock` depend on no
other workspace crate.

## Index

| Module | Kind | Purpose |
| --- | --- | --- |
| [[kerf-core]] | library | Text buffer with undo and redo, editor, edit events, bounded queues, event loop, the `Render` trait, Workspace Trust. |
| [[kerf-semantic]] | library | Incremental tree-sitter parse per file and a symbol index; merges language-server answers. |
| [[kerf-lsp]] | library, test binary `kerf-fake-lsp` | Language-server client: JSON-RPC over stdio with caps on everything the server sends. |
| [[kerf-dap]] | library | Debugger model: a Debug Adapter Protocol session with breakpoints, threads, call stack, variables and stepping, every list capped. |
| [[kerf-inspect]] | library | The `kerf_inspect` plugin contract, a runner that checks replies, quick fixes as one undoable edit. |
| [[kerf-complete]] | library | Fill-in-the-middle client for inline completion with a timeout, size caps and cancellation. |
| [[kerf-plugin]] | library | WASM plugin host: manifest reading, activation triggers, lifecycle, crash-to-disable. |
| [[kerf-plugin-lock]] | library | The committed plugin lockfile `kerf-plugins.lock` and its digest check. |
| [[kerf-plugin-manager]] | library | Model of the plugins screen and the permission prompt: states, grant lines, decisions. |
| [[kerf-binaries]] | library | Language-server and debug-adapter binaries pinned by release asset and SHA-256, installed through ketch. |
| [[kerf-workspace]] | library | Recent folders, opening a folder, the Workspace Trust prompt, restricted mode, revoking trust. |
| [[kerf-navigator]] | library | Lazy, capped, ignore-aware file tree and Open Quickly ranking. |
| [[kerf-terminal]] | library | A PTY per terminal tab behind the trust check, with a VT screen model. |
| [[kerf-scm]] | library | Git status, diff hunks, stage, unstage and commit through libgit2. |
| [[kerf-slint]] | library | The editor surface as a Slint component drawn on the CPU. |
| [[kerf-ffi]] | static, dynamic and Rust library | The C ABI (`include/kerf.h`) the native hosts call. |
| [[kerf-gtk]] | library and binary `kerf-gtk` | The Linux host on GTK 4. |
| [[kerf-remote]] | library and binary `kerf-host` | The UI to host protocol and the headless host for remote development. |
| [[macos-host]] | Swift package | The macOS host: `CKerf`, `KerfKit`, `KerfUI` and the `Kerf` app. |

## Rules every crate follows

From [AGENTS.md](../AGENTS.md) and the `[lints]` tables of the crates:

- Everything a plugin, a language server, a debug adapter or a repository writes is untrusted
  input, and every queue and buffer it can grow has a hard cap. The module notes list the caps.
- `unsafe_code` is forbidden in every crate except [[kerf-ffi]] and [[kerf-gtk]], which allow it
  with `undocumented_unsafe_blocks` denied, and [[kerf-slint]], which denies it.
- Clippy denies `unwrap_used`, `expect_used` and `panic` in library code; `missing_docs` warns.
