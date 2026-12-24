---
title: kerf-workspace
tags:
  - kerf
  - module
---

# kerf-workspace

The logic behind the Welcome screen, the Workspace Trust sheet and the restricted-mode banner,
without any UI ([crates/kerf-workspace](../../crates/kerf-workspace)). Trust itself is
`TrustStore` in [[kerf-core#Workspace Trust]]; this crate decides what to show and when to save.
Opening a folder never trusts it and never starts anything
([[architecture#6. Workspace Trust]]).

## Entry points

`Workspaces` in [src/lib.rs](../../crates/kerf-workspace/src/lib.rs):

| Method | What it does |
| --- | --- |
| `load(Config)` | Reads the trust file and the recent folders file. |
| `open(path)` | Opens a folder as `Trusted` or `Restricted` and builds its `Prompt`. |
| `trust(path)` | Trusts the folder and saves. |
| `stay_restricted(path)` | Dismisses the sheet; the folder shows the restricted-mode banner. |
| `revoke(path)` | Removes trust and answers what must stop: the removed roots and, per open folder, its processes and project plugins. |
| `close`, `forget`, `remember_remote` | Close an open folder, drop a recent entry, remember a folder on a remote host. |
| `recent`, `folders`, `notices`, `snapshot` | What the screens show. A recent folder has a chip: `Trusted`, `Restricted` or `Remote`. |

Other modules:

- [src/prompt.rs](../../crates/kerf-workspace/src/prompt.rs): `Prompt::build` lists what would
  start once the folder is trusted: language servers, debug adapters, tasks and project plugins,
  with each command and its arguments exactly as declared. It reads manifests and runs no plugin
  code.
- [src/recent.rs](../../crates/kerf-workspace/src/recent.rs): the only code that reads or writes
  `recent.toml`, which sits next to the trust file in the user's config directory. Its JSON
  Schema is [schema/recent.schema.json](../../crates/kerf-workspace/schema/recent.schema.json).

`Config::default_dir()` is the directory of the trust file; `Config::in_dir(dir, plugin_home)`
puts `trust.toml` and `recent.toml` there.

## Caps

| Cap | Value |
| --- | --- |
| `MAX_OPEN_FOLDERS` | 16 |
| `MAX_PROMPT_ITEMS` | 512; the prompt reports how many more were omitted |
| `MAX_RECENT` | 32 recent folders |
| `MAX_RECENT_FILE_BYTES` | 256 KiB |
| `MAX_HOST_BYTES` | 253 bytes for a remote host name |

## Depends on and used by

Depends on [[kerf-core]], [[kerf-plugin]] and `wasm-plugin-host` (for plugin discovery). Exposed
to hosts through the `kerf_workspace_*` functions of [[kerf-ffi]], which return the state as one
JSON snapshot.
