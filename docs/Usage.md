---
title: Use Kerf
aliases:
  - Usage
tags:
  - kerf
  - guide
---

# Use Kerf

Kerf has no release and no installer. Everything here runs from a checkout after the build in
[[Build]].

## The macOS app

From `macos/`, after `cargo build --locked -p kerf-ffi`:

| Command | What it does |
| --- | --- |
| `swift run Kerf <file>` | Opens the file in an editor window. Without a file the window is "Untitled". |
| `swift run Kerf --ui-kit` | Shows the UI Kit gallery: the `KerfUI` controls and tokens. |

Menus: **Kerf > Quit Kerf**, **File > Open…**, **Edit > Undo, Redo, Select All**. The editor takes
text through the system input methods and shows the system caret. See [[macos-host]].

## The Linux app

`kerf-gtk [FILE…]` is the binary of [[kerf-gtk]]. Each file on the command line opens in its own
window; without a file it opens an "Untitled" window. On other systems the binary prints that it
is the Linux host and exits with a failure.

| Shortcut | Action |
| --- | --- |
| Ctrl+O | Open a file |
| Ctrl+Z / Shift+Ctrl+Z | Undo / Redo |
| Ctrl+A | Select all |
| Ctrl+W | Close the window |
| Ctrl+Q | Quit |

## The remote host

`kerf-host [ROOT]` is the binary of [[kerf-remote]]. It serves one UI connection over its
standard input and output for the workspace root `ROOT` (the current directory when omitted), so
`ssh host kerf-host ROOT` is the whole remote transport. The protocol is JSON-RPC 2.0 with one
JSON object per line; a connection starts with `initialize`, then uses `buffer/open`,
`buffer/read`, `buffer/edit`, `buffer/undo`, `buffer/redo`, `buffer/close` and `index/lookup`.
No host in this repository connects to it yet.

## Library entry points

Kerf's crates are libraries a host puts together. The main entry points:

| Task | Entry point | Note |
| --- | --- | --- |
| Edit text | `kerf_core::Editor`, `kerf_core::TextBuffer` | [[kerf-core]] |
| Parse and index a file | `kerf_semantic::Semantic` | [[kerf-semantic]] |
| Talk to a language server | `kerf_lsp::Client::start` | [[kerf-lsp]] |
| Load and call plugins | `kerf_plugin::Plugins` | [[kerf-plugin]] |
| Check a plugin against the lockfile | `kerf_plugin_lock::Lockfile::verify` | [[kerf-plugin-lock]] |
| Run an inspection and apply a fix | `kerf_inspect::run`, `Report::apply_fix` | [[kerf-inspect]] |
| Ask for an inline completion | `kerf_complete::Completer` | [[kerf-complete]] |
| Install a pinned binary | `kerf_binaries::Installer` | [[kerf-binaries]] |
| Call the core from C, Swift or another language | `crates/kerf-ffi/include/kerf.h` | [[kerf-ffi]] |

Loading plugins and activating the ones a language needs, from the crate documentation of
[[kerf-plugin]] ([crates/kerf-plugin/src/lib.rs](../crates/kerf-plugin/src/lib.rs)):

```rust
use kerf_plugin::{Config, Lane, Plugins, Trigger};

let mut plugins = Plugins::discover(Config {
    home: "/home/me/.kerf".into(),
    project_root: Some("/work/repo".into()),
    session_id: "session-1".into(),
});
for (id, outcome) in plugins.fire(&Trigger::Language("rust".into())) {
    if let Err(e) = outcome {
        eprintln!("{id}: {e}");
    }
}
let answer: Option<serde_json::Value> = plugins
    .call("rust-tools", Lane::Control, "cox_command", &serde_json::json!({}))
    .unwrap_or_default();
```

The integration tests under each crate's `tests/` folder are the worked examples: for the C ABI,
[crates/kerf-ffi/tests/c_abi.rs](../crates/kerf-ffi/tests/c_abi.rs) opens a file, types, undoes
and reads a rendered frame through the `extern "C"` functions only.

## Files Kerf reads and writes

| File | Where | Owner | What it holds |
| --- | --- | --- | --- |
| `trust.toml` | `kerf/` in the OS config directory (`~/Library/Application Support` on macOS, `%APPDATA%` on Windows, `$XDG_CONFIG_HOME` or `~/.config` on Linux) | [[kerf-core]] | Trusted folder roots. |
| `recent.toml` | Next to `trust.toml` | [[kerf-workspace]] | Recent folders, local and remote. |
| `kerf-plugins.lock` | The project, committed | [[kerf-plugin-lock]] | Plugin ids, versions and package digests. |
| `plugin.toml` | Each plugin package | [[kerf-plugin]] | The plugin manifest, in cox's format. |

Plugin packages are looked for in `<home>/plugins/` (user plugins) and
`<project>/.kerf/plugins/` (project plugins), where `<home>` is the directory the host passes as
Kerf's home. Project plugins do not load by default. The manifest format, the permission lines
and an example `plugin.toml` are in [[architecture#4. IDE permission set and manifest tables (T4.1 and T4.2)]].

Both config files are kept outside every repository on purpose: a repository is untrusted input
and must not be able to trust itself or plant entries on the Welcome screen.

## Inline completion endpoint

[[kerf-complete]] sends requests to a fill-in-the-middle endpoint given as a full URL, for
example `http://127.0.0.1:8080/v1/infill` (the form of runa's endpoint). An API key and a model id
are optional. Nothing in the hosts configures or calls it yet.
