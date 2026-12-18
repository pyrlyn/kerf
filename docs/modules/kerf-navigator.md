---
title: kerf-navigator
tags:
  - kerf
  - module
---

# kerf-navigator

The logic behind the project navigator and Open Quickly, with no UI
([crates/kerf-navigator](../../crates/kerf-navigator)). Hosts draw `Row`s and `Hit`s and send
actions back.

## Entry points

`Navigator` in [src/tree.rs](../../crates/kerf-navigator/src/tree.rs): a file tree read one folder
at a time, on expand. Listings honour `.gitignore`, `.ignore` and git excludes through the
`ignore` crate.

| Method | What it does |
| --- | --- |
| `open(root)` | Opens a project root. |
| `rows` | The visible rows. |
| `expand`, `collapse`, `select` | Tree actions by `NodeId`. |
| `set_filter(text)` | A project-wide name filter. |
| `files`, `refresh_files` | The project's file list, used by Open Quickly. |
| `relative_path(id)` | A node's path relative to the root. |

`OpenQuickly` in [src/quick.rs](../../crates/kerf-navigator/src/quick.rs): `query(text, files,
semantic)` ranks project files and the definitions [[kerf-semantic]] holds by fuzzy match
(`nucleo-matcher`), ignoring case. Each `Hit` has a kind (`Symbol` or `File`; symbols rank before
files on a tie), a score and the matched byte ranges a host highlights. `move_selection` moves the
keyboard selection. A blank query has no hits.

## Caps

A project's folders are repository content, so untrusted.

| Cap | Value |
| --- | --- |
| `MAX_CHILDREN` | 10,000 entries per folder listing |
| `MAX_NODES` | 200,000 loaded nodes |
| `MAX_FILES` | 200,000 files in the file list |
| `MAX_HITS` | 200 hits per query |

## Depends on and used by

Depends on [[kerf-semantic]]. Exposed to hosts through the `kerf_navigator_*` functions of
[[kerf-ffi]].
