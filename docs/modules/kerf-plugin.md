---
title: kerf-plugin
tags:
  - kerf
  - module
---

# kerf-plugin

Kerf's WASM plugin host ([crates/kerf-plugin](../../crates/kerf-plugin)). Plugins are cox
plugins as is: a `plugin.toml` that `cox_plugin_api::PluginManifest` describes, and a core WASM
module called with JSON through extism (`cox:host/v1`). The engine (a worker thread per plugin,
bounded lanes, deadlines, the memory cap, the package layout) is the shared `wasm-plugin-host`
crate; this crate is the Kerf wiring around it. The contract is
[[architecture#3. Plugin lifecycle (cox ABI as-is)]].

## Entry points

`Plugins` in [src/host.rs](../../crates/kerf-plugin/src/host.rs):

| Method | What it does |
| --- | --- |
| `discover(Config)` | Reads every manifest under `<home>/plugins/` and `<project>/.kerf/plugins/`. Runs no plugin code. |
| `fire(&Trigger)` | Activates the plugins a trigger names. |
| `activate(id)` | Loads one plugin and runs its `cox_init` export once. |
| `call(id, lane, export, input)` | Calls an export with JSON; activates the plugin on first use. |
| `with_gate(Gate)` | Replaces the check that decides whether a plugin may load. |
| `status`, `manifest`, `triggers`, `init_out`, `notices` | Read a plugin's state and the notice list. |
| `disable(id, reason)` | Turns a plugin off for the session. |

Other modules:

- [src/manifest.rs](../../crates/kerf-plugin/src/manifest.rs): the one module that reads
  `plugin.toml`. The shape and its structural checks are cox's; a manifest is at most 256 KiB and
  a WASM module at most 64 MiB.
- [src/trigger.rs](../../crates/kerf-plugin/src/trigger.rs): `Trigger::Language(id)` from
  `[[language_servers]] languages` and `Trigger::Debug(id)` from `[[debug_adapters]] languages`.
  Capabilities with no static trigger (tools, hooks, events, commands) activate on first call.

## Lifecycle

```mermaid
stateDiagram-v2
  [*] --> Dormant: discover (manifest read)
  Dormant --> Active: trigger or first call, gate allows, cox_init answers
  Dormant --> Disabled: invalid, or load or cox_init fails
  Active --> Disabled: 3 failed calls in a row
```

A `Gate` is asked at every activation attempt, so a refusal leaves the plugin dormant and a later
attempt can succeed. `default_gate` lets user plugins load and keeps project plugins out: a
project plugin is repository content, and cloning a repository must never run its code.
[[kerf-plugin-manager]] supplies a gate that also checks grants and the lockfile.

A failure is a notice and an absence, never an error that stops the IDE.

## Caps

| Cap | Value |
| --- | --- |
| `MAX_PLUGINS` | 256 |
| `MAX_STRIKES` | 3 failed calls in a row |
| `MAX_NOTICES`, `MAX_NOTICE_BYTES` | 64 notices of 1,024 bytes |

## Features

`interpreter` turns on `wasm-plugin-host/pulley`, which runs plugins on wasmtime's Pulley
interpreter. It is on by default for iOS and Android targets ([[research#8. Mobile plugin backend (T15)]]).

## Depends on and used by

Depends on `cox-plugin-api` and `wasm-plugin-host` (git pins in the root `Cargo.toml`). Used by
[[kerf-plugin-manager]] and [[kerf-workspace]].
