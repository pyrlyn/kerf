---
title: kerf-scm
tags:
  - kerf
  - module
---

# kerf-scm

The model behind the Source control screen ([crates/kerf-scm](../../crates/kerf-scm)): the
branch, the "Staged" and "Changes" groups, one file's diff hunks, stage, unstage and commit.
There is no push, checkout or reset of the working tree
([[architecture#8. Decisions on the open points]], decision 6).

Git runs in-process through libgit2 (`git2` with the vendored library and no network features).
libgit2 never runs the repository's hooks or config-driven commands, so opening an untrusted
repository here starts nothing.

## Entry points

`Scm` in [src/lib.rs](../../crates/kerf-scm/src/lib.rs):

| Method | What it does |
| --- | --- |
| `open(path)` | Opens the repository. |
| `status()` | The branch (or the abbreviated commit id when HEAD is detached) and the two groups, sorted by path. `Staged` is HEAD against the index; `Changes` is the index against the working tree, untracked files included. |
| `diff(group, path)` | One file's hunks as a `FileDiff` ([src/diff.rs](../../crates/kerf-scm/src/diff.rs)). |
| `stage(path)`, `unstage(path)` | Move a file between the groups. |
| `commit(message)` | Commits the index and returns the new commit id. |

A file's `Change` is `Added`, `Modified`, `Deleted`, `Untracked` or `Conflicted`, shown as the
letters `A`, `M`, `D`, `?` and `U`.

## Caps

| Cap | Value |
| --- | --- |
| `MAX_FILES` | 10,000 files in a status |
| `MAX_DIFF_LINES` | 20,000 diff rows |
| `MAX_LINE_BYTES` | 4,096 bytes per line |
| `MAX_DIFF_FILE_BYTES` | 8 MiB, the largest file worth diffing |
| `MAX_MESSAGE_BYTES` | 64 KiB commit message |

## Depends on and used by

No workspace dependency. Exposed to hosts through the `kerf_scm_*` functions of [[kerf-ffi]].
