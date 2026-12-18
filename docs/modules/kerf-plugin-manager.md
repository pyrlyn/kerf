---
title: kerf-plugin-manager
tags:
  - kerf
  - module
---

# kerf-plugin-manager

The logic behind the plugins settings screen and the plugin permission prompt
([crates/kerf-plugin-manager](../../crates/kerf-plugin-manager)), written once for every native
host. It has no views: a host draws `Row`s and sends back `Decision`s. The rules are
[[architecture#3.2 Grants]].

## Entry points

`Manager` in [src/manager.rs](../../crates/kerf-plugin-manager/src/manager.rs):

| Method | What it does |
| --- | --- |
| `open(home, project_root, grants)` | Discovers plugins the way [[kerf-plugin]] does, without running plugin code, and reads the project's `kerf-plugins.lock`. |
| `rescan` | Repeats discovery. |
| `row(index)` | One plugin's `State` and its grant lines, which are the permission prompt. |
| `decide(index, digest, decision)` | Grants every line for the digest the prompt showed. |
| `revoke(index)` | Removes the grant. |
| `accept_lock(index)` | Accepts a package that does not match the lockfile after review. |
| `record_call(id, export, ok)` | Counts a call's outcome for the session. |
| `gate()` | Hands the same answers to the plugin runtime as a `kerf_plugin::Gate`. |

## Plugin states

| `State` | Meaning |
| --- | --- |
| `Enabled` | Granted for these bytes; it loads. |
| `ExportsDisabled` | Granted and loading, but the listed exports failed three times in a row and stay off for the session. |
| `NeedsApproval` | No grant for these bytes, or the plugin asks for more than was granted; lists the added and removed lines. |
| `ProjectNotEnabled` | A project plugin the user has not enabled for this repository. |
| `LockMismatch` | The package does not match `kerf-plugins.lock`; kept off until the user reviews it. |
| `Invalid` | The manifest was refused; nothing can enable it. |

## Grants

[src/grant.rs](../../crates/kerf-plugin-manager/src/grant.rs): a `Grant` is what the user
allowed, bound to the package digest it was decided against, so changed bytes or a wider request
ask again. `grant_lines(manifest)` derives the lines from the manifest, and `check` compares them
with a stored grant.

## Caps

`MAX_GRANTS` 1,024, `MAX_GRANT_LINES` 256, `MAX_TRACKED_CALLS` 1,024.

## Depends on and used by

Depends on [[kerf-plugin]], [[kerf-plugin-lock]] and `wasm-plugin-host`. Exposed to hosts through
the `kerf_plugins_*` functions of [[kerf-ffi]].
